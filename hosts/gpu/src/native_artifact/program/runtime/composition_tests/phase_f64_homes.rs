//! Floating state remains typed internally, while every boundary keeps raw bits.
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use mech_core::snapshot::F64Bits;

const SOURCE: &str = r#"#FloatPhase(seed<[f64]:7,1>, gain<f64>, scale<f64>, bound<u64>, rounds<u64>) => <[f64]:7,1>
  | :Start(data<[f64]:7,1>)
  | :Step(data<[f64]:7,1>, coefficient<f64>, pass<u64>)
  | :Done(data<[f64]:7,1>).
#FloatPhase(seed,gain,scale,bound,rounds) -> :Start(seed)
  :Start(data) -> {
    ~first := data
    first[1u64] = data[1u64] + gain
  } -> :Step(first,gain,0u64)
  :Step(data,coefficient,pass)
    | pass < rounds -> {
        next := [((i <= bound)? | true => data[i] + coefficient * data[8u64 - i] | false => data[i]) | i <- 1u64..=7u64]'
        next-coefficient := coefficient * scale
      } -> :Step(next,next-coefficient,pass + 1u64)
    | * -> :Done(data)
  :Done(data) => data.
data := input<[f64]:7,1>
answer := #FloatPhase(data,gain<f64>,scale<f64>,bound<u64>,rounds<u64>)
(answer,data)
"#;
fn emitted(value: &serde_json::Value) -> usize {
    match value {
        serde_json::Value::Object(v) => v
            .iter()
            .map(|(k, v)| {
                if k == "phase_f64_homes" {
                    v.as_array().unwrap().len()
                } else {
                    emitted(v)
                }
            })
            .sum(),
        serde_json::Value::Array(v) => v.iter().map(emitted).sum(),
        _ => 0,
    }
}
fn compilers(artifact: &ProgramArtifact) -> (JitProgramArtifact, JitProgramArtifact) {
    let catalog = mech_stdlib::source_catalog();
    let native = JitProgramArtifact::compile(artifact, &catalog).unwrap();
    let old =
        JitProgramArtifact::compile_for_test(artifact, &catalog, OptimizationPass::PhaseF64Homes)
            .unwrap();
    let object = crate::native_artifact::emit_program_object(artifact, &catalog).unwrap();
    let ablated = crate::native_artifact::program::compiler::emit_program_object_for_test(
        artifact,
        &catalog,
        OptimizationPass::PhaseF64Homes,
    )
    .unwrap();
    assert!(
        emitted(&object.metadata()) > 0,
        "expected F64 phase homes in checked Object"
    );
    assert_eq!(emitted(&ablated.metadata()), 0);
    (native, old)
}
#[test]
fn phase_f64_homes_source_frames_and_real_objects_bind_to_actual_phase_only() {
    for artifact in artifacts(SOURCE) {
        let (native, _) = compilers(&artifact);
        let object =
            crate::native_artifact::emit_program_object(&artifact, &mech_stdlib::source_catalog())
                .unwrap();
        assert!(emitted(&object.metadata()) > 0);
        let metadata = native.descriptor().metadata();
        for region in &metadata.closed_tails.regions {
            let Some(proof) = &region.numeric else {
                continue;
            };
            if proof.phase.is_none() || region.numeric_tree.is_some() {
                continue;
            }
            for frame in &proof.frames {
                let prefix = proof.tagged.as_ref().and_then(|v| v.prefix.as_ref());
                let bindings = if let Some(prefix) = prefix.filter(|p| p.tag(frame.value).is_some())
                {
                    prefix
                        .variants
                        .iter()
                        .filter(|p| p.value == frame.value)
                        .flat_map(|p| p.scalars.iter().cloned())
                        .collect::<Vec<_>>()
                } else {
                    crate::native_artifact::program::prepare::readonly_numeric::scalar_bindings(
                        &metadata.buffer_frames,
                        frame.value,
                        &frame.scalar_paths,
                    )
                    .unwrap()
                };
                for binding in bindings {
                    assert!(binding.word < proof.words);
                }
            }
        }
    }
    let source = include_str!("../../../../../tests/fixtures/polybench/durbin.mec");
    for artifact in artifacts(source) {
        let _ = compilers(&artifact);
    }
    let source = include_str!("../../../../../tests/fixtures/polybench/seidel-2d.mec");
    for artifact in artifacts(source) {
        let object =
            crate::native_artifact::emit_program_object(&artifact, &mech_stdlib::source_catalog())
                .unwrap();
        assert_eq!(emitted(&object.metadata()), 0);
    }
}
#[test]
fn phase_f64_homes_carried_coefficients_simultaneous_reads_aliases_and_boundaries_match_words() {
    for artifact in artifacts(SOURCE) {
        let (native, old) = compilers(&artifact);
        for bound in [0, 1, 3, 7, 8, u64::MAX] {
            for rounds in [0, 1, 2, 5] {
                let memory = mech_core::ManagedMemoryBudget::new(128 * 1024 * 1024);
                let data = Data::Matrix(
                    [1.0, -0.0, 2.0, 3.0, -5.0, 7.0, 1.0e-300]
                        .into_iter()
                        .map(|x| Data::F64(F64Bits::from_f64(x)))
                        .collect(),
                );
                let args = super::numeric_maps::typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        ("input", data, &[7, 1]),
                        ("gain", Data::F64(F64Bits::from_f64(0.125)), &[]),
                        ("scale", Data::F64(F64Bits::from_f64(-0.5)), &[]),
                        ("bound", Data::U64(bound), &[]),
                        ("rounds", Data::U64(rounds), &[]),
                    ],
                );
                numeric_masked_maps::check_success(
                    &artifact,
                    &native,
                    &old,
                    &args,
                    &memory,
                    &format!("{bound}/{rounds}"),
                );
                drop(args);
                assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
            }
        }
    }
}
#[test]
fn phase_f64_homes_all_ieee_words_errors_resources_cleanup_and_retry_match_words() {
    for artifact in artifacts(SOURCE) {
        let (native, old) = compilers(&artifact);
        for bits in [
            0,
            1,
            1u64 << 63,
            0x0010_0000_0000_0000,
            0x7ff0_0000_0000_0000,
            0xfff0_0000_0000_0000,
            0x7ff0_0000_0000_0001,
            0x7ff8_1234_5678_9abc,
        ] {
            let memory = mech_core::ManagedMemoryBudget::new(128 * 1024 * 1024);
            let data = Data::Matrix(
                [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]
                    .into_iter()
                    .map(|x| Data::F64(F64Bits::from_f64(x)))
                    .collect(),
            );
            let args = super::numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("input", data, &[7, 1]),
                    ("gain", Data::F64(F64Bits::from_bits(bits)), &[]),
                    ("scale", Data::F64(F64Bits::from_f64(0.5)), &[]),
                    ("bound", Data::U64(3), &[]),
                    ("rounds", Data::U64(3), &[]),
                ],
            );
            let baseline = (memory.used_bytes(), memory.retained_nodes());
            for work in [0, 1, 1000, 1_000_000_000_000_000] {
                let mut limits = NativeProgramLimitMode::NoLimits.execution();
                limits.execution.max_work = work;
                let mut a = vec![None; artifact.outputs().len()];
                let mut b = a.clone();
                let (ra, _) = observe::run(&native, &args, &mut a, limits, &memory);
                let (rb, _) = observe::run(&old, &args, &mut b, limits, &memory);
                assert_eq!(format!("{ra:?}"), format!("{rb:?}"), "{bits:x}/{work}");
                if ra.is_ok() {
                    assert_eq!(
                        numeric_masked_maps::output_data(&a),
                        numeric_masked_maps::output_data(&b)
                    );
                } else {
                    assert!(a.iter().all(Option::is_none) && b.iter().all(Option::is_none));
                }
                let (restored, _) = observe::run_restored(&native, &args, &mut a, limits, &memory);
                let (restored_old, _) = observe::run_restored(&old, &args, &mut b, limits, &memory);
                assert_eq!(
                    format!("{restored:?}"),
                    format!("{restored_old:?}"),
                    "restored {bits:x}/{work}"
                );
                if restored.is_ok() {
                    assert_eq!(
                        numeric_masked_maps::output_data(&a),
                        numeric_masked_maps::output_data(&b)
                    );
                } else {
                    assert!(a.iter().all(Option::is_none) && b.iter().all(Option::is_none));
                }
                drop((a, b));
                assert_eq!((memory.used_bytes(), memory.retained_nodes()), baseline);
            }
            drop(args);
            assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
        }
    }
}
