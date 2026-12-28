//! Generator F64 SSA homes retain source semantics and raw-word boundaries.
use super::*;
use crate::native_artifact::{
    codegen::options::OptimizationPass,
    program::compact::layout::{Layout, Type},
};
use mech_core::snapshot::F64Bits;
fn source() -> String {
    super::numeric_generators::source("4u64").replace("]'\n(answer,image)", "]\n(answer,image)")
}
fn reverse() -> String {
    source()
        .replace("]',1u64,0.0)", "]',3u64,0.0)")
        .replace("at < end", "at > 0u64")
        .replace("at + 1u64", "at - 1u64")
}
fn finishes(c: &observe::Counts) -> u64 {
    c.helpers
        .iter()
        .filter(|((_, op), _)| *op == GlobalHelper::NumericGeneratorFinish.raw())
        .map(|(_, n)| n)
        .sum()
}
#[test]
fn numeric_generator_f64_homes_layout_tracks_products_tags_and_excludes_descriptors_and_unselected_values()
 {
    use mech_core::{DimensionExpr, FloatWidth, IntegerWidth, SchemaBody as S};
    use std::sync::Arc;
    let fp = S::FloatingPoint(FloatWidth::W64);
    let word = S::UnsignedInteger(IntegerWidth::W64);
    let matrix = S::Matrix {
        element: Box::new(fp.clone()),
        dimensions: vec![DimensionExpr::Constant(2), DimensionExpr::Constant(3)].into(),
    };
    let nested = Type::derive(&S::Tuple(
        vec![fp.clone(), S::Tuple(vec![word, fp.clone()].into()), matrix].into(),
    ))
    .unwrap();
    let ignored = Type::derive(&fp).unwrap();
    let layout = Layout {
        types: vec![Arc::clone(&nested), ignored],
        base: vec![5, usize::MAX],
        words: 5 + nested.words,
    };
    assert_eq!(layout.f64_slots(), std::collections::BTreeSet::from([5, 7]));
    for artifact in artifacts(&source()) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let m = jit.descriptor().metadata();
        let selected = &m.numeric_generators.regions[0];
        let ids = selected
            .region
            .local_values
            .iter()
            .chain(&selected.region.captures)
            .copied()
            .chain(m.plan.constants().iter().map(|c| c.value().get()))
            .chain(selected.banks.inputs.iter().map(|i| i.value))
            .collect::<std::collections::BTreeSet<_>>();
        let layout = Layout::derive_scoped(&m.plan, |id| ids.contains(&id)).unwrap();
        let lanes = layout.f64_slots();
        assert!(!lanes.is_empty());
        let tail = &m.closed_tails.regions[selected.region.children[0].region].tail;
        let base = layout.slot(tail.carrier().get());
        let size = layout.ty(tail.carrier().get()).words;
        assert_eq!(
            lanes.range(base..base + size).copied().collect::<Vec<_>>(),
            vec![base + 8],
            "Walk(matrix6,at1,prior1) and disjoint Done(matrix6) payload"
        );
        for array in &selected.banks.inputs {
            let base = layout.slot(array.value);
            assert!(!(base..base + 6).any(|s| lanes.contains(&s)));
        }
    }
}
#[test]
fn numeric_generator_f64_homes_cover_actual_carriers_without_changing_source_owners_or_scalar_kinds()
 {
    for artifact in artifacts(include_str!(
        "../../../../../tests/fixtures/polybench/deriche.mec"
    )) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let m = jit.descriptor().metadata();
        assert_eq!(m.numeric_generators.regions.len(), 2);
        for r in &m.numeric_generators.regions {
            let ids = r
                .region
                .local_values
                .iter()
                .chain(&r.region.captures)
                .copied()
                .chain(m.plan.constants().iter().map(|c| c.value().get()))
                .chain(r.banks.inputs.iter().map(|i| i.value))
                .collect::<std::collections::BTreeSet<_>>();
            let layout = Layout::derive_scoped(&m.plan, |id| ids.contains(&id)).unwrap();
            let lanes = layout.f64_slots();
            for child in &r.region.children {
                let tail = &m.closed_tails.regions[child.region].tail;
                let base = layout.slot(tail.carrier().get());
                let count = layout.ty(tail.carrier().get()).words;
                let fields = lanes.range(base..base + count).copied().collect::<Vec<_>>();
                assert!(fields.len() >= 3);
                assert!(!lanes.contains(&base));
                assert!(
                    (base + 1..base + 8).all(|n| !lanes.contains(&n)),
                    "array six words and induction word remain I64"
                );
            }
        }
    }
}
#[test]
fn numeric_generator_f64_homes_preserve_bits_first_errors_caps_and_restored_retry() {
    for (late, reverse_order, stride) in [
        (false, false, 1),
        (false, true, 1),
        (false, false, 2),
        (true, false, 1),
    ] {
        let base = if reverse_order { reverse() } else { source() };
        let base = if stride == 2 {
            base.replace("at + 1u64", "at + 2u64")
        } else {
            base
        };
        let text = if late {
            base.replace("source[at]", "source[at + 1u64]")
        } else {
            base.replace(
                ":Walk(next,at + 1u64,value)",
                ":Walk(next,at + 1u64,source[at])",
            )
        };
        for artifact in artifacts(&text) {
            let catalog = mech_stdlib::source_catalog();
            let fast = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let old = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::GeneratorF64Homes,
            )
            .unwrap();
            let m = fast.descriptor().metadata();
            assert_eq!(m.numeric_generators.regions.len(), 1);
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            for special in [
                1.25f64.to_bits(),
                1,
                (-0.0f64).to_bits(),
                f64::MAX.to_bits(),
                f64::INFINITY.to_bits(),
                0x7ff8_1234_5678_9abc,
                0x7ff0_1234_5678_9abc,
            ] {
                let cells = [
                    1.0f64.to_bits(),
                    2.0f64.to_bits(),
                    special,
                    4.0f64.to_bits(),
                    5.0f64.to_bits(),
                    6.0f64.to_bits(),
                ];
                let args = numeric_maps::typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        ("input", super::ordered_map_dots::matrix(&cells), &[2, 3]),
                        ("a", Data::F64(F64Bits::from_f64(2.0)), &[]),
                    ],
                );
                let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
                for restored in [false, true] {
                    let mut output = vec![None; artifact.outputs().len()];
                    let mut previous = output.clone();
                    for denial in [0, 1, 2, 3, 0] {
                        let mut limits = mode.execution();
                        match denial {
                            1 => limits.library.max_compute_work = Some(1),
                            2 => limits.library.max_cloned_bytes = Some(0),
                            3 => limits.execution.max_native_stack_bytes = 1,
                            _ => {}
                        }
                        if denial == 3 {
                            for (jit, current) in [(&fast, &mut output), (&old, &mut previous)] {
                                let retained = super::ordered_map_dots::output(current);
                                let (result, counts) = if restored {
                                    observe::run_restored(jit, &args, current, limits, &memory)
                                } else {
                                    observe::run(jit, &args, current, limits, &memory)
                                };
                                let Err(crate::native_artifact::NativeProgramExecutionError::Base(
                                    crate::native_artifact::NativeExecutionError::StackLimit {
                                        required,
                                        limit,
                                    },
                                )) = result
                                else {
                                    panic!("exact physical stack refusal")
                                };
                                assert_eq!(required, jit.descriptor().stack_bytes());
                                assert_eq!(limit, 1);
                                assert!(counts.helpers.is_empty() && counts.admits.is_empty());
                                assert_eq!(super::ordered_map_dots::output(current), retained);
                            }
                            continue;
                        }
                        let (ok, counts) = super::ordered_map_dots::compare(
                            &fast,
                            &old,
                            &args,
                            &memory,
                            limits,
                            restored,
                            &mut output,
                            &mut previous,
                        );
                        if !late && denial == 0 && special == 1.25f64.to_bits() {
                            assert!(ok);
                            assert_eq!(finishes(&counts), 1, "actual enclosing generator executed");
                        }
                    }
                    output.fill(None);
                    previous.fill(None);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        retained,
                        "private banks, aliases and rejected/retried outputs fully retire"
                    );
                }
                drop(args);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
            }
        }
    }
}

fn configuration(
    value: Option<&str>,
) -> crate::native_artifact::codegen::compilation_inputs::CompilationInputs {
    use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
    CompilationInputs::capture(
        value.map(|value| ("MECH_NATIVE_GENERATOR_F64_HOMES".into(), value.into())),
    )
}

#[test]
fn numeric_generator_f64_homes_captured_choice_is_compile_only_and_rejects_invalid_settings() {
    use crate::native_artifact::codegen::options::{GeneratorF64Homes, OptimizationOptions};
    let options = OptimizationOptions::default();
    for (setting, expected) in [
        (None, GeneratorF64Homes::Typed),
        (Some("0"), GeneratorF64Homes::Baseline),
        (Some("1"), GeneratorF64Homes::Typed),
    ] {
        let captured = configuration(setting);
        let resolved = options.with_inputs(&captured).unwrap();
        assert_eq!(resolved.generator_f64_homes(), expected);
        assert_eq!(
            resolved.enabled(OptimizationPass::GeneratorF64Homes),
            expected == GeneratorF64Homes::Typed
        );
    }
    // Independent immutable snapshots: resolving another compilation changes neither.
    let baseline = configuration(Some("0"));
    let typed = configuration(None);
    assert_eq!(
        options
            .with_inputs(&baseline)
            .unwrap()
            .generator_f64_homes(),
        GeneratorF64Homes::Baseline
    );
    assert_eq!(
        options.with_inputs(&typed).unwrap().generator_f64_homes(),
        GeneratorF64Homes::Typed
    );
    assert_eq!(
        options
            .with_inputs(&baseline)
            .unwrap()
            .generator_f64_homes(),
        GeneratorF64Homes::Baseline
    );
    let catalog = mech_stdlib::source_catalog();
    let artifact = artifacts(&source()).into_iter().next().unwrap();
    for bad in ["", "2", "typed", " 1", "0\n"] {
        let inputs = configuration(Some(bad));
        assert!(
            JitProgramArtifact::compile_with_inputs(
                &artifact,
                &catalog,
                Default::default(),
                &options,
                &inputs
            )
            .is_err()
        );
        assert!(
            crate::native_artifact::program::compiler::emit_program_object_with_inputs(
                &artifact,
                &catalog,
                Default::default(),
                &options,
                &inputs,
            )
            .is_err()
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let inputs =
            crate::native_artifact::codegen::compilation_inputs::CompilationInputs::capture([(
                "MECH_NATIVE_GENERATOR_F64_HOMES".into(),
                std::ffi::OsString::from_vec(vec![255]),
            )]);
        assert!(options.with_inputs(&inputs).is_err());
    }
    let ablated = OptimizationOptions::without(OptimizationPass::GeneratorF64Homes)
        .with_inputs(&typed)
        .unwrap();
    assert_eq!(ablated.generator_f64_homes(), GeneratorF64Homes::Baseline);
}

#[test]
fn numeric_generator_f64_homes_default_and_explicit_typed_objects_have_identical_authority() {
    use crate::native_artifact::{
        codegen::options::OptimizationOptions, program::compiler::emit_program_object_with_inputs,
    };
    let catalog = mech_stdlib::source_catalog();
    let options = OptimizationOptions::default();
    for artifact in artifacts(&source()) {
        let objects: Vec<_> = [None, Some("1"), Some("0")]
            .into_iter()
            .map(|setting| {
                emit_program_object_with_inputs(
                    &artifact,
                    &catalog,
                    Default::default(),
                    &options,
                    &configuration(setting),
                )
                .unwrap()
            })
            .collect();
        let [default, explicit, baseline] = objects.as_slice() else {
            unreachable!()
        };
        assert_eq!(
            default.bytes(),
            explicit.bytes(),
            "diagnostic setting does not alter Object code or bindings"
        );
        assert_eq!(default.identity().bytes(), explicit.identity().bytes());
        assert_eq!(
            default.image_binding().bytes(),
            explicit.image_binding().bytes()
        );
        assert_eq!(default.native_metadata(), explicit.native_metadata());
        assert_eq!(
            default.native_metadata_binding().bytes(),
            explicit.native_metadata_binding().bytes()
        );
        let metadata: Vec<_> = objects.iter().map(|o| o.metadata()).collect();
        for (at, name) in [(0, "typed"), (1, "typed"), (2, "baseline")] {
            assert_eq!(
                metadata[at]["compilation_configuration"]["generator_f64_homes"],
                name
            );
        }
        assert_ne!(
            metadata[0]["compilation_configuration"]["captured_inputs"]["sha256"],
            metadata[1]["compilation_configuration"]["captured_inputs"]["sha256"]
        );
        // Each artifact must bind its actual physical footprint. The compile-only
        // choice itself must not enter the semantic source/obligation payload.
        let semantic_image =
            |object: &crate::native_artifact::program::compiler::NativeProgramObject| {
                let mut image: serde_json::Value = serde_json::from_slice(
                    &object.descriptor().encode_build_owned_image().unwrap(),
                )
                .unwrap();
                let fields = image["descriptor"].as_object_mut().unwrap();
                for key in ["stack", "code", "identity"] {
                    fields.remove(key);
                }
                image
            };
        assert_eq!(semantic_image(default), semantic_image(baseline));
        assert_eq!(
            metadata[0]["numeric_generator_candidates"],
            metadata[2]["numeric_generator_candidates"]
        );
    }
}

#[test]
fn numeric_generator_f64_homes_captured_jit_modes_preserve_reports_and_clean_retries() {
    use crate::native_artifact::codegen::options::OptimizationOptions;
    for artifact in artifacts(&source()) {
        let catalog = mech_stdlib::source_catalog();
        let options = OptimizationOptions::default();
        let jit = |setting| {
            JitProgramArtifact::compile_with_inputs(
                &artifact,
                &catalog,
                Default::default(),
                &options,
                &configuration(setting),
            )
            .unwrap()
        };
        let typed = jit(None);
        let explicit = jit(Some("1"));
        let baseline = jit(Some("0"));
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let cells: Vec<_> = (1..=6).map(|n| (n as f64).to_bits()).collect();
        let args = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[
                ("input", super::ordered_map_dots::matrix(&cells), &[2, 3]),
                ("a", Data::F64(F64Bits::from_f64(2.0)), &[]),
            ],
        );
        let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
        for other in [&baseline, &explicit] {
            for restored in [false, true] {
                let mut output = vec![None; artifact.outputs().len()];
                let mut previous = output.clone();
                for denied in [false, true, false] {
                    let mut limits = mode.execution();
                    if denied {
                        limits.library.max_compute_work = Some(1);
                    }
                    let (ok, counts) = super::ordered_map_dots::compare(
                        &typed,
                        other,
                        &args,
                        &memory,
                        limits,
                        restored,
                        &mut output,
                        &mut previous,
                    );
                    assert_eq!(ok, !denied);
                    if ok {
                        assert_eq!(finishes(&counts), 1);
                    }
                }
                drop(output);
                drop(previous);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    retained
                );
            }
        }
        drop(args);
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}
