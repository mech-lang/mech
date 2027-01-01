use super::{call_cache_tests::artifacts, *};
use crate::native_artifact::{JitProgramArtifact, NativeProgramLimitMode};

#[test]
fn prepared_setup_geometry_keeps_transport_and_collection_admission() {
    for source in ["seed<u64> + 1u64\n", "[i | i <- 0u64..count<u64>]\n"] {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
            for descriptor in [jit.descriptor(), &restored] {
                let metadata = descriptor.metadata();
                let geometry = metadata.setup_geometry.expect("prepared setup geometry");
                assert_eq!(geometry, SetupGeometry::derive(metadata).unwrap());
                assert_eq!(
                    geometry.collection_bytes,
                    collections::State::derive_metadata_bytes(metadata).unwrap()
                );
                let mut limits = super::super::tests::limits();
                limits.execution.max_transport_bytes = geometry.bytes - 1;
                let memory = NativeProgramLimitMode::NoLimits.memory_budget();
                let result = Prepared::new(descriptor, limits, &memory);
                assert!(matches!(
                    result,
                    Err(NativeProgramExecutionError::Base(NativeExecutionError::TransportLimit {
                        required, limit,
                    })) if required == geometry.bytes && limit == geometry.bytes - 1
                ));
                assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
            }
        }
    }
}
