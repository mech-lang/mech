//! Real source/decoded/restored selected publication keeps exact old words.
use super::numeric_masked_maps::{MATRIX_SOURCE, VECTOR_SOURCE, check_success};
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;

fn sites(value: &serde_json::Value) -> usize {
    match value {
        serde_json::Value::Object(fields) => fields
            .iter()
            .map(|(key, v)| {
                if key == "bulk_selected_publications" {
                    v.as_array().unwrap().len()
                } else {
                    sites(v)
                }
            })
            .sum(),
        serde_json::Value::Array(values) => values.iter().map(sites).sum(),
        _ => 0,
    }
}
#[test]
fn bulk_map_publication_actual_objects_select_contiguous_rows_and_keep_strided_columns() {
    for (selector, selected) in [
        ("i == bound", true),
        ("i <= bound", true),
        ("j == bound", false),
        ("j > bound", false),
    ] {
        for artifact in artifacts(&MATRIX_SOURCE.replace("$SELECT", selector)) {
            let catalog = mech_stdlib::source_catalog();
            let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
            let old = crate::native_artifact::program::compiler::emit_program_object_for_test(
                &artifact,
                &catalog,
                OptimizationPass::BulkSelectedPublication,
            )
            .unwrap();
            assert_eq!(sites(&object.metadata()) > 0, selected, "{selector}");
            assert_eq!(sites(&old.metadata()), 0);
        }
    }
}
#[test]
fn bulk_map_publication_vector_intervals_all_comparisons_bounds_old_reads_and_restore_match() {
    for (shape, dimensions, transpose) in [("4,1", [4, 1], "'"), ("1,4", [1, 4], "")] {
        for comparison in ["==", "!=", "<", "<=", ">", ">="] {
            let source = VECTOR_SOURCE
                .replace("$SHAPE", shape)
                .replace("$TRANSPOSE", transpose)
                .replace("$SELECT", &format!("i {comparison} bound"))
                .replace("$YES", "data[5u64 - i] + 1u64")
                .replace("$NO", "data[i]");
            for artifact in artifacts(&source) {
                let catalog = mech_stdlib::source_catalog();
                let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
                let old = JitProgramArtifact::compile_for_test(
                    &artifact,
                    &catalog,
                    OptimizationPass::BulkSelectedPublication,
                )
                .unwrap();
                let object =
                    crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
                assert!(sites(&object.metadata()) > 0);
                for bound in [0, 1, 2, 4, 5, u64::MAX] {
                    let memory = NativeProgramLimitMode::NoLimits.memory_budget();
                    let args = super::numeric_maps::typed_arguments(
                        &artifact,
                        &memory,
                        &[
                            (
                                "input",
                                Data::Matrix([3, 7, 11, 19].map(Data::U64).into()),
                                &dimensions,
                            ),
                            ("bound", Data::U64(bound), &[]),
                            ("rounds", Data::U64(3), &[]),
                        ],
                    );
                    check_success(
                        &artifact,
                        &native,
                        &old,
                        &args,
                        &memory,
                        &format!("{shape} {comparison} {bound}"),
                    );
                    drop(args);
                    assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
                }
            }
        }
    }
}
#[test]
fn bulk_map_publication_float_nan_zero_subnormal_and_infinity_keep_exact_source_bits() {
    let source = VECTOR_SOURCE
        .replace("<[u64]", "<[f64]")
        .replace("$SHAPE", "4,1")
        .replace("$TRANSPOSE", "'")
        .replace("$SELECT", "i <= bound")
        .replace("$YES", "data[5u64 - i] + 1.0")
        .replace("$NO", "data[i]");
    for artifact in artifacts(&source) {
        let catalog = mech_stdlib::source_catalog();
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let old = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::BulkSelectedPublication,
        )
        .unwrap();
        for bound in [0, 1, 3, 4, u64::MAX] {
            let memory = NativeProgramLimitMode::NoLimits.memory_budget();
            let values = [
                0x7ff8_1234_5678_9abcu64,
                0x8000_0000_0000_0000,
                1,
                0x7ff0_0000_0000_0000,
            ]
            .map(|bits| Data::F64(mech_core::snapshot::F64Bits::from_bits(bits)));
            let args = super::numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("input", Data::Matrix(values.into()), &[4, 1]),
                    ("bound", Data::U64(bound), &[]),
                    ("rounds", Data::U64(2), &[]),
                ],
            );
            check_success(
                &artifact,
                &native,
                &old,
                &args,
                &memory,
                &format!("F64 bound{bound}"),
            );
            drop(args);
            assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
        }
    }
}
