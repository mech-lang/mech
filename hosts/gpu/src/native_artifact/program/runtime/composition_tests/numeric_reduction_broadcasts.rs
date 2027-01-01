use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use mech_core::snapshot::F64Bits;

const ROW: &str =
    "+> stats\nx := a<[f64]>\ncoefficient := stats/sum/row(x) / s<f64>\nb<[f64]> - coefficient\n";
const COLUMN: &str = "+> stats\nx := a<[f64]>\ncoefficient := s<f64> - stats/sum/column(x)\ncoefficient / b<[f64]>\n";
const DIRECT: &str = "+> stats\nx := a<[f64]>\nx - stats/sum/row(x)\n";
const NUMBERS: [f64; 8] = [1e16, 1.0, -1e16, -0.0, 0.25, -0.5, f64::from_bits(1), 2.5];

fn arguments(
    artifact: &ProgramArtifact,
    memory: &ManagedMemoryBudget,
    shape: [u64; 2],
    other: [u64; 2],
    input: &[f64],
    scale: f64,
) -> Vec<Value> {
    let matrix = |shape: [u64; 2], words: &[f64]| {
        Data::Matrix(
            (0..shape[0] * shape[1])
                .map(|i| Data::F64(F64Bits::from_f64(words[i as usize % words.len()])))
                .collect(),
        )
    };
    numeric_maps::typed_arguments(
        artifact,
        memory,
        &[
            ("a", matrix(shape, input), &shape),
            ("b", matrix(other, &[1.0, -2.0, 3.0, 0.5]), &other),
            ("s", Data::F64(F64Bits::from_f64(scale)), &[]),
        ],
    )
}

#[test]
fn numeric_reduction_broadcasts_closed_sources_axes_and_consumed_intermediates() {
    for (source, axis, size) in [(ROW, 0, 3), (COLUMN, 1, 3), (DIRECT, 0, 2)] {
        for artifact in artifacts(source) {
            let catalog = mech_stdlib::source_catalog();
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let baseline = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::ReductionBroadcasts,
            )
            .unwrap();
            let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
            let metadata = object.metadata();
            let records = metadata["compiled_reduction_broadcasts"]
                .as_array()
                .unwrap();
            assert_eq!(records.len(), 1);
            assert_eq!(records[0]["axis"], axis);
            assert_eq!(records[0]["operators"].as_array().unwrap().len(), size);
            let entry = records[0]["entry"].as_u64().unwrap();
            let m = native.descriptor().metadata();
            let proof = m.numeric_binary.epilogue(entry as usize).unwrap();
            let mut private = Vec::new();
            for (index, node) in proof.nodes.iter().enumerate() {
                let (_, raw, checked) = proof.finite(index).unwrap();
                assert_eq!(node.output, raw);
                private.push(raw.get());
                if index + 1 < size {
                    private.push(checked.get());
                } else {
                    assert_eq!(checked, proof.output);
                }
            }
            private.sort_unstable();
            assert_eq!(records[0]["elided_values"], serde_json::json!(private));
            let sites = records[0]["sites"].as_array().unwrap();
            for shape in [
                [3, 5],
                [4, 6],
                [1, 5],
                [3, 1],
                [1, 1],
                [0, 5],
                [3, 0],
                [0, 0],
            ] {
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let args = arguments(&artifact, &memory, shape, shape, &NUMBERS, 3.0);
                let before = contents(&args);
                let aliases = args.clone();
                let used = (memory.used_bytes(), memory.retained_nodes());
                let mut expected = vec![None];
                let reference = baseline
                    .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                    .unwrap();
                for restored in [false, true] {
                    let mut output = vec![None];
                    let (actual, counters) = if restored {
                        observe::run_restored(
                            &native,
                            &args,
                            &mut output,
                            mode.execution(),
                            &memory,
                        )
                    } else {
                        observe::run(&native, &args, &mut output, mode.execution(), &memory)
                    };
                    let report = actual.unwrap();
                    assert_eq!(
                        output[0].as_ref().unwrap().canonical_data_draft().unwrap(),
                        expected[0]
                            .as_ref()
                            .unwrap()
                            .canonical_data_draft()
                            .unwrap(),
                        "{source} {shape:?}"
                    );
                    if shape.contains(&0) {
                        assert!(counters.product_epilogues.is_empty());
                        assert_eq!(report, reference);
                    } else {
                        assert_eq!(
                            counters.product_epilogues,
                            vec![(entry as usize, size, (shape[0] * shape[1]) as usize, false)]
                        );
                        assert!(counters.product_cancellations.is_empty());
                        for site in &sites[1..] {
                            assert!(
                                !counters
                                    .admission_callbacks
                                    .contains_key(&site.as_u64().unwrap())
                            );
                        }
                        let mut comparable = reference.clone();
                        assert_eq!(report.visits + sites.len() as u64 - 1, reference.visits);
                        assert!(
                            report.work >= reference.work
                                && report.comparison_work >= reference.comparison_work
                        );
                        comparable.visits = report.visits;
                        comparable.work = report.work;
                        comparable.comparison_work = report.comparison_work;
                        assert_eq!(report, comparable);
                    }
                    assert_eq!(contents(&aliases), before);
                }
                drop(expected);
                assert_eq!((memory.used_bytes(), memory.retained_nodes()), used);
            }
        }
    }
}

#[test]
fn numeric_reduction_broadcasts_distinct_source_and_consumer_extents() {
    for (source, other) in [
        (ROW, [7, 5]),
        (ROW, [1, 5]),
        (COLUMN, [3, 4]),
        (COLUMN, [3, 1]),
    ] {
        for artifact in artifacts(source) {
            let catalog = mech_stdlib::source_catalog();
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let baseline = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::ReductionBroadcasts,
            )
            .unwrap();
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let args = arguments(&artifact, &memory, [3, 5], other, &NUMBERS, 3.0);
            let mut expected = vec![None];
            baseline
                .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                .unwrap();
            let mut output = vec![None];
            let (r, counts) =
                observe::run_restored(&native, &args, &mut output, mode.execution(), &memory);
            r.unwrap();
            assert_eq!(counts.product_epilogues.len(), 1);
            assert!(counts.product_cancellations.is_empty());
            assert_eq!(
                output[0].as_ref().unwrap().canonical_data_draft().unwrap(),
                expected[0]
                    .as_ref()
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap()
            );
        }
    }
}
#[test]
fn numeric_reduction_broadcasts_replay_and_retained_input_authority() {
    for artifact in artifacts(ROW) {
        let catalog = mech_stdlib::source_catalog();
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let baseline = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::ReductionBroadcasts,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let good = arguments(&artifact, &memory, [3, 5], [3, 5], &NUMBERS, 3.0);
        let mut prior = vec![None];
        native
            .evaluate_into(&good, &mut prior, mode.execution(), &memory)
            .unwrap();
        let mut overflow = [1.0; 15];
        overflow[4] = f64::MAX;
        overflow[9] = f64::MAX;
        for (other, input, scale, should_cancel) in [
            ([3, 5], overflow.as_slice(), 3.0, true),
            ([3, 5], NUMBERS.as_slice(), 0.0, true),
            (
                [3, 5],
                &[f64::from_bits(0x7ff8_0000_0000_0041)][..],
                3.0,
                false,
            ),
            ([1, 5], NUMBERS.as_slice(), 3.0, false),
            ([2, 7], NUMBERS.as_slice(), 3.0, false),
        ] {
            let args = arguments(&artifact, &memory, [3, 5], other, input, scale);
            let aliases = args.clone();
            let snapshot = contents(&aliases);
            for limit in 0..4 {
                let mut policy = mode.execution();
                match limit {
                    1 => policy.execution.max_work = 1,
                    2 => policy.library.max_output_elements = Some(2),
                    3 => policy.library.max_temporary_bytes = Some(1),
                    _ => {}
                }
                let usage = (memory.used_bytes(), memory.retained_nodes());
                let mut actual = prior.clone();
                let mut expected = prior.clone();
                let (result, counts) =
                    observe::run_restored(&native, &args, &mut actual, policy, &memory);
                let reference = baseline.evaluate_into(&args, &mut expected, policy, &memory);
                match (result, reference) {
                    (Ok(_), Ok(_)) => assert_eq!(
                        actual[0].as_ref().unwrap().canonical_data_draft().unwrap(),
                        expected[0]
                            .as_ref()
                            .unwrap()
                            .canonical_data_draft()
                            .unwrap()
                    ),
                    (Err(a), Err(e)) => {
                        assert_eq!(format!("{a:?}"), format!("{e:?}"));
                        assert!(
                            actual[0]
                                .as_ref()
                                .unwrap()
                                .shares_frozen_storage(prior[0].as_ref().unwrap())
                        );
                    }
                    (a, e) => panic!("candidate {a:?}, reference {e:?}"),
                }
                if limit == 0 {
                    assert_eq!(
                        !counts.product_cancellations.is_empty(),
                        should_cancel,
                        "{other:?} {input:?}"
                    );
                }
                assert_eq!(contents(&aliases), snapshot);
                drop((actual, expected));
                assert_eq!(usage, (memory.used_bytes(), memory.retained_nodes()));
            }
        }
        let (retry, counts) =
            observe::run_restored(&native, &good, &mut prior, mode.execution(), &memory);
        assert!(
            retry.is_ok()
                && counts.product_cancellations.is_empty()
                && counts.product_epilogues.len() == 1
        );
    }
}

#[test]
fn numeric_reduction_broadcasts_decline_escaping_and_matrix_normalization() {
    for source in [
        "+> stats\nx := a<[f64]>\nr := stats/sum/row(x)\n(r,x - r)\n",
        "+> stats\nx := a<[f64]>\nr := stats/sum/row(x) / s<f64>\n(r,x - r)\n",
        "+> stats\nx := a<[f64]>\nr := stats/sum/row(x)\n(r, x - (r / s<f64>))\n",
    ] {
        for artifact in artifacts(source) {
            let object = crate::native_artifact::emit_program_object(
                &artifact,
                &mech_stdlib::source_catalog(),
            )
            .unwrap();
            assert_eq!(
                object.metadata()["compiled_reduction_broadcasts"],
                serde_json::json!([]),
                "{source}"
            );
        }
    }
    // The inner operation may be a broadcast in its own right. It must never
    // turn a matrix-valued operand into the optional scalar normalization.
    let source = "+> stats\nx := a<[f64]>\nr := stats/sum/row(x) / b<[f64]>\nx - r\n";
    for artifact in artifacts(source) {
        let object =
            crate::native_artifact::emit_program_object(&artifact, &mech_stdlib::source_catalog())
                .unwrap();
        for region in object.metadata()["compiled_reduction_broadcasts"]
            .as_array()
            .unwrap()
        {
            assert_eq!(region["operators"].as_array().unwrap().len(), 2);
        }
    }
}
