//! Verify both private producers, their original ordered dots and atomic replay.
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
const TREE: &str = "p := a<[f64]> ** b<[f64]>\nq := c<[f64]> ** d<[f64]>\np ** q\n";
type Axes = [[u64; 2]; 4];
fn inputs(
    artifact: &ProgramArtifact,
    memory: &ManagedMemoryBudget,
    shapes: Axes,
    banks: [&[u64]; 4],
) -> Vec<Value> {
    let args = ["a", "b", "c", "d"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| (name, bits_matrix(banks[i], shapes[i]), shapes[i].as_slice()))
        .collect::<Vec<_>>();
    numeric_maps::typed_arguments(artifact, memory, &args)
}
#[test]
fn numeric_product_tiles_prove_source_uses_and_reject_escaping_or_shared_producers() {
    let fixture = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/polybench/3mm.mec"
    ))
    .unwrap();
    for (source, expected) in [
        (fixture.as_str(), true),
        (TREE, true),
        (
            "q := c<[f64]> ** d<[f64]>\np := a<[f64]> ** b<[f64]>\np ** q\n",
            true,
        ),
        ("a := x<[f64]>\n(a ** a) ** (a ** a)\n", true),
        (
            "p := a<[f64]> ** b<[f64]>\nq := c<[f64]> ** d<[f64]>\n(p,p ** q)\n",
            false,
        ),
        ("p := a<[f64]> ** b<[f64]>\np ** p\n", false),
        (
            "p := a<[f64]> ** b<[f64]>\nq := p ** c<[f64]>\np ** q\n",
            false,
        ),
    ] {
        for artifact in artifacts(source) {
            let native =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let m = native.descriptor().metadata();
            let selected = (0..m.plan.blocks().len())
                .filter_map(|s| m.numeric_binary.epilogue(s))
                .filter(|r| r.product_tree_roots().is_some())
                .collect::<Vec<_>>();
            assert_eq!(selected.len(), usize::from(expected), "{source}");
            if let Some(recipe) = selected.first() {
                assert_eq!(recipe.product_index(), Some(2));
                assert!(!recipe.transposed_left());
                assert!(recipe.elided_values.contains(&recipe.nodes[0].output.get()));
                assert!(recipe.elided_values.contains(&recipe.nodes[1].output.get()));
                let mut changed = (*recipe).clone();
                changed.nodes[2].inputs[0] = changed.nodes[2].inputs[1];
                assert!(changed.product_tree_roots().is_none());
            }
        }
    }
}
fn dot_product(lhs: &[f64], rhs: &[f64], rows: usize, inner: usize, columns: usize) -> Vec<f64> {
    let mut out = vec![0.0; rows * columns];
    for i in 0..rows {
        for j in 0..columns {
            for k in 0..inner {
                let term = std::hint::black_box(lhs[i * inner + k] * rhs[k * columns + j]);
                out[i * columns + j] = std::hint::black_box(out[i * columns + j] + term);
            }
        }
    }
    out
}
#[test]
fn numeric_product_tiles_ordered_rectangles_empty_axes_aliases_and_restored_images() {
    let catalog = mech_stdlib::source_catalog();
    // Repeated leaves may all borrow the same immutable owner. Reuse that
    // owner's bits four times and check the restored native call and its input.
    for artifact in artifacts("a := x<[f64]>\n(a ** a) ** (a ** a)\n") {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let a = [1.5_f64, -2.0, 4.0, -0.5];
        let bits = a.map(f64::to_bits);
        let args = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[("x", bits_matrix(&bits, [2, 2]), &[2, 2])],
        );
        let preserved = contents(&args);
        let p = dot_product(&a, &a, 2, 2, 2);
        let expected: Vec<_> = dot_product(&p, &p, 2, 2, 2)
            .into_iter()
            .map(f64::to_bits)
            .collect();
        let mut output = vec![None; artifact.outputs().len()];
        let (result, seen) =
            observe::run_restored(&native, &args, &mut output, mode.execution(), &memory);
        result.unwrap();
        assert_eq!(seen.product_tree_storage.len(), 1);
        assert_eq!(output_data(&output), [bits_matrix(&expected, [2, 2])]);
        assert_eq!(contents(&args), preserved);
    }
    let patterns = [
        vec![
            1e16f64.to_bits(),
            1.0f64.to_bits(),
            (-1e16f64).to_bits(),
            (-0.0f64).to_bits(),
            1,
        ],
        vec![1.0f64.to_bits(), (-1.0f64).to_bits(), 0.5f64.to_bits()],
        vec![1, 1.5f64.to_bits(), (-2.0f64).to_bits(), 0],
        vec![(-0.0f64).to_bits(), (-3.0f64).to_bits(), 2.0f64.to_bits()],
    ];
    for artifact in artifacts(TREE) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::ProductEpilogues,
        )
        .unwrap();
        for [rows, left_inner, shared, right_inner, columns] in [
            [1, 1, 1, 1, 1],
            [3, 5, 1, 7, 2],
            [4, 2, 3, 3, 1],
            [5, 3, 7, 5, 3],
            [8, 4, 6, 2, 4],
            [11, 3, 5, 2, 7],
            [13, 3, 5, 2, 2],
            [0, 3, 4, 5, 2],
            [3, 0, 4, 5, 2],
            [3, 2, 0, 5, 2],
            [3, 2, 4, 0, 2],
            [3, 2, 4, 5, 0],
        ] {
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let shapes = [
                [rows, left_inner],
                [left_inner, shared],
                [shared, right_inner],
                [right_inner, columns],
            ];
            let args = inputs(
                &artifact,
                &memory,
                shapes,
                patterns.each_ref().map(|v| v.as_slice()),
            );
            let preserved = contents(&args);
            let baseline = (memory.used_bytes(), memory.retained_nodes());
            let flat: Vec<Vec<f64>> = shapes
                .iter()
                .zip(&patterns)
                .map(|([a, b], p)| {
                    (0..a * b)
                        .map(|i| f64::from_bits(p[i as usize % p.len()]))
                        .collect()
                })
                .collect();
            let first = dot_product(
                &flat[0],
                &flat[1],
                rows as usize,
                left_inner as usize,
                shared as usize,
            );
            let second = dot_product(
                &flat[2],
                &flat[3],
                shared as usize,
                right_inner as usize,
                columns as usize,
            );
            let expect = dot_product(
                &first,
                &second,
                rows as usize,
                shared as usize,
                columns as usize,
            );
            let expected = Data::Matrix(
                expect
                    .into_iter()
                    .map(|x| Data::F64(mech_core::snapshot::F64Bits::from_f64(x)))
                    .collect(),
            );
            let mut reference = vec![None; artifact.outputs().len()];
            let original = ordinary
                .evaluate_into(&args, &mut reference, mode.execution(), &memory)
                .unwrap();
            assert_eq!(output_data(&reference), [expected.clone()]);
            drop(reference);
            for restored in [false, true] {
                let mut output = vec![None; artifact.outputs().len()];
                let (result, seen) = if restored {
                    observe::run_restored(&native, &args, &mut output, mode.execution(), &memory)
                } else {
                    observe::run(&native, &args, &mut output, mode.execution(), &memory)
                };
                let report = result.unwrap();
                assert_eq!(output_data(&output), [expected.clone()], "{shapes:?}");
                let positive = shapes.iter().flatten().all(|&n| n > 0);
                if positive {
                    let &(site, tile, right) = seen.product_tree_storage.first().unwrap();
                    assert_eq!(seen.product_tree_storage.len(), 1);
                    let working_rows = if rows.saturating_sub(4) <= columns { rows } else { 4 };
                    assert_eq!(
                        (tile, right),
                        ((working_rows * shared) as usize, (shared * columns) as usize)
                    );
                    assert_eq!(
                        seen.product_epilogues,
                        vec![(site, 3, (rows * columns) as usize, false)]
                    );
                    assert!(seen.product_cancellations.is_empty());
                    assert!(
                        report.visits < original.visits
                            && report.work >= original.work
                            && report.comparison_work >= original.comparison_work
                    );
                } else {
                    assert!(seen.product_tree_storage.is_empty());
                }
                drop(output);
                assert_eq!(contents(&args), preserved);
                assert_eq!((memory.used_bytes(), memory.retained_nodes()), baseline);
            }
        }
    }
}
#[test]
fn numeric_product_tiles_invalid_roots_precede_storage_and_preserve_owners() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(TREE) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let normal = [1.25f64.to_bits()];
        let shapes = [[5, 2], [2, 4], [4, 3], [3, 5]];
        for source in 0..4 {
            let mut banks = shapes.map(|[r, c]| vec![normal[0]; (r * c) as usize]);
            *banks[source].last_mut().unwrap() = 0x7ff8_0000_0000_0040 + source as u64;
            let args = inputs(
                &artifact,
                &memory,
                shapes,
                banks.each_ref().map(|v| v.as_slice()),
            );
            let good = inputs(&artifact, &memory, shapes, [&normal; 4]);
            for compiler in [&native, &ordinary] {
                super::checked_inputs::reject_and_retry(&artifact, compiler, &good, &args, &memory);
            }
        }
        let inf = [f64::INFINITY.to_bits()];
        let args = inputs(
            &artifact,
            &memory,
            shapes,
            [&normal, &normal, &inf, &normal],
        );
        let good = inputs(&artifact, &memory, shapes, [&normal; 4]);
        for compiler in [&native, &ordinary] {
            super::checked_inputs::reject_and_retry(&artifact, compiler, &good, &args, &memory);
        }
        drop(args);
        drop(good);
        assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
    }
}

#[test]
fn numeric_product_tiles_exception_replay_funding_failures_and_retry() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(TREE) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let normal = [1.25f64.to_bits()];
        let shapes = [[5, 2], [2, 4], [4, 3], [3, 5]];
        for shapes in [
            [[5, 3], [2, 4], [4, 3], [2, 5]],
            [[5, 2], [2, 4], [3, 2], [2, 5]],
        ] {
            let args = inputs(&artifact, &memory, shapes, [&normal; 4]);
            let mut old = vec![None; artifact.outputs().len()];
            let mut new = old.clone();
            let a = ordinary
                .evaluate_into(&args, &mut old, mode.execution(), &memory)
                .unwrap_err();
            let (b, seen) =
                observe::run_restored(&native, &args, &mut new, mode.execution(), &memory);
            assert_eq!(format!("{a:?}"), format!("{:?}", b.unwrap_err()));
            assert!(seen.product_tree_storage.is_empty() && new.iter().all(Option::is_none));
        }
        let args = inputs(&artifact, &memory, shapes, [&normal; 4]);
        let mut original = vec![None; artifact.outputs().len()];
        let mut prior = original.clone();
        ordinary
            .evaluate_into(&args, &mut original, mode.execution(), &memory)
            .unwrap();
        native
            .evaluate_into(&args, &mut prior, mode.execution(), &memory)
            .unwrap();
        assert_eq!(output_data(&prior), output_data(&original));
        drop(original);
        let baseline = (memory.used_bytes(), memory.retained_nodes());
        for cap in [
            memory.with_limits(baseline.0, memory.limit_nodes()),
            memory.with_limits(memory.limit_bytes(), baseline.1),
        ] {
            let mut reused = prior.clone();
            let (result, _) =
                observe::run_restored(&native, &args, &mut reused, mode.execution(), &cap);
            assert!(result.is_err());
            assert!(reused.iter().zip(&prior).all(|(a, b)| {
                a.as_ref()
                    .unwrap()
                    .shares_frozen_storage(b.as_ref().unwrap())
            }));
            drop(reused);
            assert_eq!((memory.used_bytes(), memory.retained_nodes()), baseline);
        }
        let mut retried = prior.clone();
        let (r, seen) =
            observe::run_restored(&native, &args, &mut retried, mode.execution(), &memory);
        r.unwrap();
        assert_eq!(output_data(&retried), output_data(&prior));
        assert_eq!(seen.product_tree_storage.len(), 1);
        drop((retried, prior, args));
        assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
    }
}

#[test]
fn numeric_product_tiles_uses_the_smaller_bank_when_one_more_byte_is_unavailable() {
    let catalog = mech_stdlib::source_catalog();
    let shapes = [[8, 3], [3, 2], [2, 5], [5, 6]];
    for artifact in artifacts(TREE) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let value = [1.25_f64.to_bits()];
        let args = inputs(&artifact, &memory, shapes, [&value, &value, &value, &value]);
        let caller = contents(&args);
        let original = (memory.used_bytes(), memory.retained_nodes());
        // Locate this platform's full-bank threshold through the ordinary
        // restored entry. The two calls on either side differ by one byte.
        let run = |cap| {
            let mut limits = mode.execution();
            limits.library.max_temporary_bytes = Some(cap);
            let mut output = vec![None; artifact.outputs().len()];
            let (result, seen) = observe::run_restored(&native, &args, &mut output, limits, &memory);
            let data = result.ok().map(|_| output_data(&output));
            let cells = seen.product_tree_storage.first().map(|&(_, left, right)| (left, right));
            drop(output);
            assert_eq!(contents(&args), caller);
            assert_eq!((memory.used_bytes(), memory.retained_nodes()), original);
            (cells, data)
        };
        let (mut low, mut high) = (0u64, u64::MAX);
        let (large, expected) = run(high);
        assert_eq!(large, Some((16, 12)));
        assert!(expected.is_some());
        while low + 1 < high {
            let middle = low + (high - low) / 2;
            if run(middle).0 == large {
                high = middle;
            } else {
                low = middle;
            }
        }
        assert_eq!(run(high), (large, expected.clone()));
        assert_eq!(run(low), (Some((8, 12)), expected));
    }
}
