//! The thin entry uses the platform's scalar math ABI in source and restored images.
use super::*;
use crate::native_artifact::compact_runtime::NativeStatus;
use crate::native_artifact::program::prepare::PreparedNativeProgram;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{FuncOrDataId, Module, default_libcall_names};

#[test]
fn compact_scalar_math_preserves_platform_results() {
    let catalog = mech_stdlib::source_catalog();
    let calls: [(&str, fn(f64) -> f64); 3] =
        [("sin", f64::sin), ("cos", f64::cos), ("exp", f64::exp)];
    for (name, expected) in calls {
        let source = format!("+> math\nmath/{name}(value<f64>)\n");
        for artifact in artifacts(&source) {
            let plan =
                mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog)
                    .unwrap();
            let prepared = PreparedNativeProgram::prepare(&artifact, &catalog, plan).unwrap();
            let builder = JITBuilder::with_flags(
                &[("opt_level", "speed"), ("is_pic", "true")],
                default_libcall_names(),
            )
            .unwrap();
            let mut module = JITModule::new(builder);
            let metadata = crate::native_artifact::program::compact::define(
                &mut module,
                &prepared,
                false,
                crate::native_artifact::codegen::compilation_policy::PhaseBodySharing::Disabled,
                &crate::native_artifact::program::compact::profile_inputs::SelectedProfiles::new(),
                None,
            )
            .unwrap();
            let (_, object_metadata) =
                crate::native_artifact::emit_compact_closed_object_for_diagnostic(
                    &artifact, &catalog,
                )
                .unwrap();
            assert_eq!(metadata["input_words"], 1);
            assert_eq!(metadata["output_words"], 1);
            assert_eq!(metadata["concrete_heap_context"], false);
            assert_eq!(object_metadata["output_types"], metadata["output_types"]);
            let Some(FuncOrDataId::Func(id)) =
                module.get_name(metadata["symbol"].as_str().unwrap())
            else {
                panic!("missing compact scalar math entry");
            };
            module.finalize_definitions().unwrap();
            // SAFETY: the module remains live and the verified heapless entry
            // takes one initialized F64 word and writes one disjoint F64 word.
            let run: unsafe extern "C" fn(*const u64, *mut u64) -> NativeStatus =
                unsafe { core::mem::transmute(module.get_finalized_function(id)) };
            for value in [
                0.0,
                -0.0,
                0.375,
                -1.5,
                709.0,
                710.0,
                -1000.0,
                f64::MAX,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NAN,
            ] {
                let input = value.to_bits();
                let mut output = u64::MAX;
                let status = unsafe { run(&input, &mut output) };
                assert_eq!(status.status, 0, "{name}({value:?})");
                let reference = expected(value);
                if reference.is_nan() {
                    assert!(f64::from_bits(output).is_nan());
                } else {
                    assert_eq!(output, reference.to_bits(), "{name}({value:?})");
                }
            }
        }
    }
}
