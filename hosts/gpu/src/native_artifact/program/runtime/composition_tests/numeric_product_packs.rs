//! Closed numeric output source proofs and real checked native loans.
use super::*;
fn recipes(
    jit: &JitProgramArtifact,
) -> Vec<crate::native_artifact::program::prepare::numeric_product_packs::Candidate> {
    let m = jit.descriptor().metadata();
    (0..m.plan.blocks().len())
        .filter_map(|site| m.numeric_binary.pack(site).cloned())
        .collect()
}
#[test]
fn numeric_output_regions_source_facts_cover_singletons_epilogues_views_records_and_scalar_capacity()
 {
    for (source, fields, scalars) in [
        ("(a<[f64]> ** b<[f64]>, c<[f64]> ** d<[f64]>)\n", 2, 0),
        (
            "(bias<[f64]> + a<[f64]> ** x<[f64]>, other<[f64]> + a<[f64]>' ** y<[f64]>)\n",
            2,
            0,
        ),
        ("(a<[f64]>' ** x<[f64]>, a<[f64]> ** y<[f64]>)\n", 2, 0),
        (
            "p := a<[f64]> ** b<[f64]>\nq := c<[f64]> ** d<[f64]>\n(q, p)\n",
            2,
            0,
        ),
        (
            "(a<[f64]> ** b<[f64]>, c<[f64]> ** d<[f64]>, e<[f64]> ** f<[f64]>)\n",
            3,
            0,
        ),
        (
            "(a<[f64]> ** b<[f64]>, c<[f64]> ** d<[f64]>, e<[f64]> ** f<[f64]>, g<[f64]> ** h<[f64]>)\n",
            4,
            0,
        ),
        (
            "(alpha<f64> * (a<[f64]> ** b<[f64]>) + beta<f64> * c<[f64]>, gamma<f64> * (a<[f64]> ** b<[f64]>) + delta<f64> * c<[f64]>)\n",
            2,
            4,
        ),
        (
            "{forward: a<[f64]> ** x<[f64]>, transposed: a<[f64]>' ** y<[f64]>}\n",
            2,
            0,
        ),
    ] {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let selected = recipes(&jit);
            if selected.len() != 1 {
                eprintln!("SOURCE {source} SELECTED {selected:?}");
                for (site, block) in jit.descriptor().metadata().plan.blocks().iter().enumerate() {
                    eprintln!("{site}: {block:?}");
                }
            }
            assert_eq!(selected.len(), 1, "{source}");
            let r = &selected[0];
            assert_eq!(r.fields.len(), fields);
            assert_eq!(r.scalars.len(), scalars);
            assert!(r.sites.windows(2).all(|pair| pair[0] < pair[1]));
            assert_eq!(r.sites.first(), Some(&r.entry));
            assert_eq!(r.sites.last(), Some(&r.end));
            assert_eq!(r.field_order.len(), fields);
            assert_eq!(
                r.field_order
                    .iter()
                    .copied()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                fields
            );
            assert!(
                jit.descriptor()
                    .metadata()
                    .numeric_binary
                    .epilogue_arguments()
                    >= scalars
            );
            let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
            let m = restored.metadata();
            let decoded: Vec<_> = (0..m.plan.blocks().len())
                .filter_map(|site| m.numeric_binary.pack(site).cloned())
                .collect();
            assert_eq!(decoded, selected);
        }
    }
}
#[test]
fn numeric_output_regions_source_facts_reject_shared_escaped_dependent_and_unsupported_fields() {
    for source in [
        "a<[f64]> ** b<[f64]>\n",
        "p := a<[f64]> ** b<[f64]>\n(p, p)\n",
        "p := a<[f64]> ** b<[f64]>\n(p, p * alpha<f64>)\n",
        "p := a<[f64]> ** b<[f64]>\n(p, p ** c<[f64]>)\n",
        "(a<[f64]> ** b<[f64]>, a<[f64]> ** b<[f64]>, a<[f64]> ** b<[f64]>, a<[f64]> ** b<[f64]>, a<[f64]> ** b<[f64]>)\n",
        "(a<[f64]> * b<[f64]>, c<[f64]> * d<[f64]>)\n",
        "(a<[f64]> ** b<[f64]>, code<u64>)\n",
        "p := a<[f64]> ** b<[f64]>\nq := (flag<bool>? | true => c<[f64]> ** d<[f64]> | false => e<[f64]> ** f<[f64]>)\n(p,q)\n",
    ] {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            assert!(recipes(&jit).is_empty(), "{source}");
        }
    }
}
#[test]
fn numeric_output_regions_source_facts_cover_original_optimization_pair_without_port_edits() {
    for name in ["mvt", "bicg"] {
        let source = std::fs::read_to_string(format!(
            "{}/tests/fixtures/polybench/{name}.mec",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        for artifact in artifacts(&source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let selected = recipes(&jit);
            assert_eq!(selected.len(), 1, "{name}: {selected:?}");
            assert_eq!(selected[0].fields.len(), 2);
            assert!(selected[0].shared_product_pair().is_some());
        }
    }
}

use crate::native_artifact::codegen::options::OptimizationPass;
use mech_core::snapshot::F64Bits;
const OUTPUTS: &str = "p := a<[f64]> ** b<[f64]>\nq := c<[f64]> ** d<[f64]>\n(q,p)\n";
fn bits(words: &[u64], axes: [u64; 2]) -> Data {
    Data::Matrix(
        (0..axes[0] * axes[1])
            .map(|i| Data::F64(F64Bits::from_bits(words[i as usize % words.len()])))
            .collect(),
    )
}
fn outputs(values: &[Option<Value>]) -> Vec<Data> {
    values
        .iter()
        .map(|v| v.as_ref().unwrap().canonical_data_draft().unwrap())
        .collect()
}
fn arguments(
    artifact: &ProgramArtifact,
    memory: &ManagedMemoryBudget,
    a: [u64; 2],
    b: [u64; 2],
    c: [u64; 2],
    d: [u64; 2],
    words: &[u64],
) -> Vec<Value> {
    numeric_maps::typed_arguments(
        artifact,
        memory,
        &[
            ("a", bits(words, a), &a),
            ("b", bits(words, b), &b),
            ("c", bits(words, c), &c),
            ("d", bits(words, d), &d),
        ],
    )
}
fn ordered(words: &[u64], a: [u64; 2], b: [u64; 2]) -> Data {
    if a[0] == 0 || b[1] == 0 {
        return Data::Matrix(Vec::new().into());
    }
    let mut out = Vec::new();
    for i in 0..a[0] {
        for j in 0..b[1] {
            let mut sum = 0.0;
            for k in 0..a[1] {
                let left = f64::from_bits(words[((i * a[1] + k) as usize) % words.len()]);
                let right = f64::from_bits(words[((k * b[1] + j) as usize) % words.len()]);
                sum = sum + left * right;
            }
            out.push(Data::F64(F64Bits::from_bits(sum.to_bits())));
        }
    }
    Data::Matrix(out.into())
}
fn run(
    jit: &JitProgramArtifact,
    args: &[Value],
    output: &mut [Option<Value>],
    policy: NativeProgramExecutionLimits,
    memory: &ManagedMemoryBudget,
    restored: bool,
) -> (
    Result<NativeProgramExecutionReport, NativeProgramExecutionError>,
    observe::Counts,
) {
    if restored {
        observe::run_restored(jit, args, output, policy, memory)
    } else {
        observe::run(jit, args, output, policy, memory)
    }
}
#[test]
fn numeric_output_regions_ordered_independent_rectangles_empty_shapes_no_children_fees_and_restored()
 {
    let catalog = mech_stdlib::source_catalog();
    let words = [
        0.0f64.to_bits(),
        (-0.0f64).to_bits(),
        1.25f64.to_bits(),
        (-0.5f64).to_bits(),
        1,
        0x0010000000000000,
    ];
    for artifact in artifacts(OUTPUTS) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let materialized = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericOutputRegions,
        )
        .unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let selected = recipes(&native);
        assert_eq!(selected.len(), 1);
        let recipe = &selected[0];
        assert_eq!(recipe.field_order, vec![1, 0]);
        let metadata = native.descriptor().metadata();
        let (_, observed) = metadata.numeric_binary
            .prepared_pack(recipe.entry as usize)
            .unwrap();
        assert!(observed.get().is_none());
        let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
        assert_eq!(
            object.metadata()["compiled_numeric_output_regions"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        for (a, b, c, d) in [
            ([2, 3], [3, 5], [3, 2], [2, 4]),
            ([7, 5], [5, 1], [1, 3], [3, 7]),
            ([3, 0], [0, 5], [0, 2], [2, 3]),
            ([0, 3], [3, 5], [2, 0], [0, 4]),
            ([2, 3], [3, 0], [0, 2], [2, 0]),
            ([0, u32::MAX as u64], [u32::MAX as u64, 0], [1, 1], [1, 1]),
            ([u32::MAX as u64, 0], [0, 0], [0, 0], [0, 0]),
        ] {
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let args = arguments(&artifact, &memory, a, b, c, d, &words);
            let aliases = args.clone();
            let before = contents(&args);
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let mut expected = vec![None; artifact.outputs().len()];
            ordinary
                .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                .unwrap();
            let expected_data = outputs(&expected);
            assert_eq!(
                expected_data.last().unwrap(),
                &Data::Tuple(vec![ordered(&words, c, d), ordered(&words, a, b)].into())
            );
            drop(expected);
            for restored in [false, true] {
                for _ in 0..2 {
                    let mut reference = vec![None; artifact.outputs().len()];
                    let (r, materialized_counts) = observe::run(
                        &materialized,
                        &args,
                        &mut reference,
                        mode.execution(),
                        &memory,
                    );
                    let reference_report = r.unwrap();
                    let mut output = vec![None; artifact.outputs().len()];
                    let (r, counts) = run(
                        &native,
                        &args,
                        &mut output,
                        mode.execution(),
                        &memory,
                        restored,
                    );
                    let report = r.unwrap();
                    if !restored {
                        let (first, _) = observed.get().expect("complete pack records one geometry");
                        assert_eq!(&first.dimensions[..4], &[[2, 3], [3, 5], [3, 2], [2, 4]]);
                    }
                    assert_eq!(outputs(&output), expected_data);
                    assert_eq!(outputs(&reference), expected_data);
                    assert_eq!(
                        counts.product_output_regions,
                        vec![(
                            recipe.entry as usize,
                            vec![(a[0] * b[1]) as usize, (c[0] * d[1]) as usize],
                            false
                        )]
                    );
                    assert_eq!(
                        counts.helpers.get(&(
                            recipe.entry as u64,
                            GlobalHelper::NumericProductPackFinish.raw()
                        )),
                        Some(&1)
                    );
                    // Each singleton has a separate checked result before
                    // packing. Without this pack the guard gets its own visit.
                    for field in &recipe.fields {
                        assert_eq!(field.nodes.len(), 1);
                        let (site, _, output) = field.finite(0).unwrap();
                        assert_eq!(output, field.output);
                        assert_eq!(materialized_counts.helpers.get(&(
                            u64::from(site), GlobalHelper::Library.raw(),
                        )), Some(&1));
                    }
                    let removed = recipe.sites.len() - 1;
                    assert_eq!(report.visits + removed as u64, reference_report.visits);
                    assert!(
                        report.work >= reference_report.work,
                        "{a:?}/{b:?}: {report:?} vs {reference_report:?}"
                    );
                    assert!(report.comparison_work >= reference_report.comparison_work);
                    let mut comparable = reference_report;
                    comparable.visits = report.visits;
                    comparable.work = report.work;
                    comparable.comparison_work = report.comparison_work;
                    assert_eq!(report, comparable);
                    assert_eq!(contents(&args), before);
                    assert_eq!(contents(&aliases), before);
                    drop((output, reference));
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        baseline
                    );
                }
            }
            drop((args, aliases));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}
#[test]
fn numeric_output_regions_epilogues_views_records_and_union_scalars_execute() {
    let catalog = mech_stdlib::source_catalog();
    let words = [(-0.0f64).to_bits(), 1.25f64.to_bits(), (-2.0f64).to_bits()];
    for source in [
        "(bias<[f64]> + a<[f64]> ** x<[f64]>, other<[f64]> + a<[f64]>' ** y<[f64]>)\n",
        "{forward: bias<[f64]> + a<[f64]> ** x<[f64]>, transposed: other<[f64]> + a<[f64]>' ** y<[f64]>}\n",
    ] {
        for artifact in artifacts(source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            for (m, n) in [(2, 3), (5, 7), (0, 3), (3, 0)] {
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let args = numeric_maps::typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        ("a", bits(&words, [m, n]), &[m, n]),
                        ("x", bits(&words, [n, 1]), &[n, 1]),
                        ("y", bits(&words, [m, 1]), &[m, 1]),
                        ("bias", bits(&words, [m, 1]), &[m, 1]),
                        ("other", bits(&words, [n, 1]), &[n, 1]),
                    ],
                );
                let before = contents(&args);
                let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                let mut expected = vec![None; artifact.outputs().len()];
                ordinary
                    .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                    .unwrap();
                let expected_data = outputs(&expected);
                drop(expected);
                for restored in [false, true] {
                    let mut output = vec![None; artifact.outputs().len()];
                    let (r, counts) = run(
                        &native,
                        &args,
                        &mut output,
                        mode.execution(),
                        &memory,
                        restored,
                    );
                    r.unwrap();
                    assert_eq!(outputs(&output), expected_data);
                    assert_eq!(counts.product_output_regions.len(), 1);
                    assert_eq!(contents(&args), before);
                    drop(output);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        baseline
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
    let source = "(alpha<f64> * (a<[f64]> ** b<[f64]>) + beta<f64> * c<[f64]>, gamma<f64> * (a<[f64]> ** b<[f64]>) + delta<f64> * c<[f64]>)\n";
    for artifact in artifacts(source) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let args = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[
                ("a", bits(&words, [3, 5]), &[3, 5]),
                ("b", bits(&words, [5, 7]), &[5, 7]),
                ("c", bits(&words, [3, 7]), &[3, 7]),
                ("alpha", Data::F64(F64Bits::from_f64(1.25)), &[]),
                ("beta", Data::F64(F64Bits::from_f64(-2.0)), &[]),
                ("gamma", Data::F64(F64Bits::from_f64(0.5)), &[]),
                ("delta", Data::F64(F64Bits::from_f64(-0.0)), &[]),
            ],
        );
        let mut expected = vec![None; artifact.outputs().len()];
        ordinary
            .evaluate_into(&args, &mut expected, mode.execution(), &memory)
            .unwrap();
        for restored in [false, true] {
            let mut output = vec![None; artifact.outputs().len()];
            let (r, counts) = run(
                &native,
                &args,
                &mut output,
                mode.execution(),
                &memory,
                restored,
            );
            r.unwrap();
            assert_eq!(outputs(&output), outputs(&expected));
            assert_eq!(counts.product_output_regions.len(), 1);
            drop(output);
        }
        drop((expected, args));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}
#[test]
fn numeric_output_regions_nonfinite_invalid_shapes_caps_memory_atomicity_cleanup_and_retry() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(OUTPUTS) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let materialized = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericOutputRegions,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let good = arguments(
            &artifact,
            &memory,
            [2, 3],
            [3, 5],
            [3, 2],
            [2, 4],
            &[1.25f64.to_bits(), (-2.0f64).to_bits()],
        );
        let aliases = good.clone();
        let before = contents(&good);
        let mut prior = vec![None; artifact.outputs().len()];
        native
            .evaluate_into(&good, &mut prior, mode.execution(), &memory)
            .unwrap();
        let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
        for (a, b, c, d, words) in [
            (
                [2, 3],
                [3, 5],
                [3, 2],
                [2, 4],
                vec![0x7ff8000000000042, 0x7ff0000000000031, 0xfff8000000000074],
            ),
            (
                [2, 3],
                [3, 5],
                [3, 2],
                [2, 4],
                vec![f64::INFINITY.to_bits(), 0],
            ),
            ([2, 3], [3, 5], [3, 2], [2, 4], vec![1.0e308f64.to_bits()]),
            ([2, 3], [3, 5], [3, 2], [3, 4], vec![1.0f64.to_bits()]),
            ([0, 3], [3, 5], [3, 2], [2, 4], vec![0x7ff8000000000042]),
        ] {
            let args = arguments(&artifact, &memory, a, b, c, d, &words);
            let saved = contents(&args);
            let held = (memory.used_bytes(), memory.retained_snapshot_nodes());
            for restored in [false, true] {
                let mut reference = prior.clone();
                let expected =
                    materialized.evaluate_into(&args, &mut reference, mode.execution(), &memory);
                let mut output = prior.clone();
                let (actual, _) = run(
                    &native,
                    &args,
                    &mut output,
                    mode.execution(),
                    &memory,
                    restored,
                );
                assert_eq!(
                    actual.is_ok(),
                    expected.is_ok(),
                    "{a:?}/{b:?}/{c:?}/{d:?}: {actual:?}/{expected:?}"
                );
                if actual.is_ok() {
                    assert_eq!(outputs(&output), outputs(&reference));
                } else {
                    assert!(output.iter().zip(&prior).all(|(a, b)| {
                        a.as_ref()
                            .unwrap()
                            .shares_frozen_storage(b.as_ref().unwrap())
                    }));
                }
                assert_eq!(contents(&args), saved);
                drop((output, reference));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    held
                );
            }
            drop(args);
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                baseline
            );
        }
        for case in 0..19 {
            let mut policy = mode.execution();
            match case {
                0 => policy.library.max_output_elements = None,
                1 => policy.library.max_output_elements = Some(0),
                2 => policy.library.max_output_bytes = None,
                3 => policy.library.max_output_bytes = Some(0),
                4 => policy.library.max_temporary_bytes = None,
                5 => policy.library.max_temporary_bytes = Some(0),
                6 => policy.library.max_cloned_bytes = None,
                7 => policy.library.max_cloned_bytes = Some(0),
                8 => policy.library.max_retained_nodes = None,
                9 => policy.library.max_retained_nodes = Some(0),
                10 => policy.library.max_compute_work = None,
                11 => policy.library.max_compute_work = Some(0),
                12 => policy.library.max_comparison_work = None,
                13 => policy.library.max_comparison_work = Some(0),
                14 => policy.library.max_scalar_instructions = None,
                15 => policy.library.max_transfer_bytes = None,
                16 => policy.library.max_storage_buffer_bytes = None,
                17 => policy.library.max_storage_bindings = None,
                _ => policy.execution.max_work = 1,
            }
            for restored in [false, true] {
                let mut reference = prior.clone();
                let expected = materialized.evaluate_into(&good, &mut reference, policy, &memory);
                let mut output = prior.clone();
                let (actual, _) = run(&native, &good, &mut output, policy, &memory, restored);
                assert_eq!(
                    actual.is_ok(),
                    expected.is_ok(),
                    "cap{case}: {actual:?}/{expected:?}"
                );
                if actual.is_err() {
                    assert!(output.iter().zip(&prior).all(|(a, b)| {
                        a.as_ref()
                            .unwrap()
                            .shares_frozen_storage(b.as_ref().unwrap())
                    }));
                } else {
                    assert_eq!(outputs(&output), outputs(&prior));
                }
                drop((output, reference));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
            }
        }
        for restored in [false, true] {
            for nodes in [false, true] {
                let mut denied = 0;
                let mut succeeded = 0;
                for extra in [0, 16, 4096, 65536, 1_048_576, 64_000_000, 1_000_000_000_000] {
                    let bounded = if nodes {
                        memory.with_limits(memory.limit_bytes(), baseline.1 + extra)
                    } else {
                        memory.with_limits(baseline.0 + extra, memory.limit_nodes())
                    };
                    let mut output = prior.clone();
                    let (result, _) = run(
                        &native,
                        &good,
                        &mut output,
                        mode.execution(),
                        &bounded,
                        restored,
                    );
                    if result.is_err() {
                        denied += 1;
                        assert!(output.iter().zip(&prior).all(|(a, b)| {
                            a.as_ref()
                                .unwrap()
                                .shares_frozen_storage(b.as_ref().unwrap())
                        }));
                    } else {
                        succeeded += 1;
                        assert_eq!(outputs(&output), outputs(&prior));
                    }
                    drop(output);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        baseline
                    );
                }
                assert!(denied > 0 && succeeded > 0);
            }
        }
        let mut retry = prior.clone();
        let (r, counts) = run(&native, &good, &mut retry, mode.execution(), &memory, true);
        r.unwrap();
        assert_eq!(counts.product_output_regions.len(), 1);
        assert_eq!(outputs(&retry), outputs(&prior));
        assert_eq!(contents(&good), before);
        assert_eq!(contents(&aliases), before);
        drop((retry, prior, good, aliases));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}

mod output_loan_checks {
    use super::*;
    use crate::native_artifact::program::protocol::abi::{Frame, Helper, NumericProductFrame};
    use std::{cell::Cell, ffi::c_void};
    thread_local! {static ORIGINAL:Cell<Option<Helper>>=const{Cell::new(None)};static CASE:Cell<u8>=const{Cell::new(0)};static CHECKED:Cell<u64>=const{Cell::new(0)};}
    unsafe extern "C" fn helper(
        context: *mut c_void,
        mut site: u64,
        op: u64,
        mut a: u64,
        mut b: u64,
        mut c: u64,
        out: *mut u64,
    ) -> u64 {
        let case = CASE.with(Cell::get);
        if op == GlobalHelper::NumericProductPackPrepare.raw() && case == 19 {
            a ^= 1;
        }
        if op == GlobalHelper::NumericProductPackFinish.raw() {
            CHECKED.with(|n| n.set(n.get() + 1));
            if case == 1 {
                a = 1;
            }
            if case == 2 {
                b += 1;
            }
            if case == 16 {
                site += 1;
            }
            if case == 17 {
                c = 2;
            }
            if case == 21 {
                c = 1;
            }
            if case == 22 || case == 23 {
                c = 1;
            }
            if (3..=11).contains(&case) || case == 20 {
                // Arithmetic has completed. Generated code never observes the
                // forged pointer/geometry/word; only sealed finish checks do.
                let frame =
                    unsafe { &mut *((a as *mut NumericProductFrame).add(usize::from(case == 20))) };
                match case {
                    3 => frame.product.output ^= 1,
                    4 => frame.product.left ^= 1,
                    5 => frame.product.right ^= 1,
                    6 => frame.product.count += 1,
                    7 => frame.product.columns += 1,
                    8 => frame.product.inner += 1,
                    9 => frame.leaves[2].scalar ^= 1,
                    10 => frame.leaves[4].pointer ^= 1,
                    11 => frame.leaves[4].mode = 4,
                    20 => frame.leaves[7].pointer ^= 1,
                    _ => unreachable!(),
                }
            }
            let invocation = unsafe { &mut *context.cast::<Invocation<'_, '_, '_>>() };
            match case {
                12 => invocation.state.control.visits += 1,
                13 => invocation.state.control.current = Some(u32::MAX),
                14 => invocation.state.consumed = true,
                15 => invocation.state.control.previous = None,
                18 => {
                    let visits = invocation.state.control.visits;
                    assert!(invocation.visit(site).is_err());
                    assert!(
                        invocation
                            .helper(site, GlobalHelper::Move.raw(), [0; 3])
                            .is_err()
                    );
                    assert_eq!(invocation.state.control.visits, visits);
                }
                _ => {}
            }
        }
        let status = unsafe { ORIGINAL.with(Cell::get).unwrap()(context, site, op, a, b, c, out) };
        if op == GlobalHelper::NumericProductPackFinish.raw() && (case == 22 || case == 23) {
            // The actual cancelled loan has been released. Exercise a checked
            // late-decline response and reject an unknown acknowledgement.
            unsafe {
                *out = if case == 22 { 2 } else { 3 };
            }
        }
        status
    }
    #[test]
    fn numeric_output_regions_reject_forged_all_frames_epochs_context_interleaving_and_retry() {
        let catalog = mech_stdlib::source_catalog();
        for artifact in artifacts(OUTPUTS) {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let args = arguments(
                &artifact,
                &memory,
                [2, 3],
                [3, 5],
                [3, 2],
                [2, 4],
                &[1.25f64.to_bits(), (-2.0f64).to_bits()],
            );
            let aliases = args.clone();
            let before = contents(&args);
            let mut prior = vec![None; artifact.outputs().len()];
            jit.evaluate_into(&args, &mut prior, mode.execution(), &memory)
                .unwrap();
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            for case in 0..=23 {
                CASE.with(|v| v.set(case));
                CHECKED.with(|v| v.set(0));
                let mut output = prior.clone();
                let entry = jit.test_checked_entry();
                let result = execute(
                    jit.descriptor(),
                    |raw: *mut Frame| unsafe {
                        let old = (*raw).helper;
                        ORIGINAL.with(|v| v.set(Some(old)));
                        (*raw).helper = helper;
                        let status = entry(raw);
                        (*raw).helper = old;
                        ORIGINAL.with(|v| v.set(None));
                        status
                    },
                    &args,
                    &mut output,
                    mode.execution(),
                    &memory,
                );
                assert_eq!(
                    result.is_ok(),
                    case == 0 || case == 18 || case == 22,
                    "case{case}: {result:?}"
                );
                assert_eq!(CHECKED.with(Cell::get), u64::from(case != 19));
                if result.is_err() {
                    assert!(output.iter().zip(&prior).all(|(a, b)| {
                        a.as_ref()
                            .unwrap()
                            .shares_frozen_storage(b.as_ref().unwrap())
                    }));
                } else {
                    assert_eq!(outputs(&output), outputs(&prior));
                }
                drop(output);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
                let mut retry = prior.clone();
                let (result, counts) =
                    observe::run_restored(&jit, &args, &mut retry, mode.execution(), &memory);
                result.unwrap();
                assert_eq!(counts.product_output_regions.len(), 1);
                drop(retry);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
                assert_eq!(contents(&args), before);
            }
            assert_eq!(contents(&aliases), before);
            drop((prior, args, aliases));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}
#[test]
fn numeric_output_regions_three_and_four_field_banks_execute_in_original_order() {
    let catalog = mech_stdlib::source_catalog();
    let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let axes = [
        [2, 3],
        [3, 5],
        [1, 2],
        [2, 3],
        [3, 1],
        [1, 2],
        [2, 2],
        [2, 1],
    ];
    let words = [1.25f64.to_bits(), (-0.0f64).to_bits(), (-2.0f64).to_bits()];
    for count in [3, 4] {
        let source = format!(
            "({})\n",
            (0..count)
                .map(|i| format!("{}<[f64]> ** {}<[f64]>", names[2 * i], names[2 * i + 1]))
                .collect::<Vec<_>>()
                .join(",")
        );
        for artifact in artifacts(&source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let specs = (0..2 * count)
                .map(|i| (names[i], bits(&words, axes[i]), axes[i].as_slice()))
                .collect::<Vec<_>>();
            let args = numeric_maps::typed_arguments(&artifact, &memory, &specs);
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let mut expected = vec![None; artifact.outputs().len()];
            ordinary
                .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                .unwrap();
            let expected_data = outputs(&expected);
            assert_eq!(
                expected_data.last().unwrap(),
                &Data::Tuple(
                    (0..count)
                        .map(|i| ordered(&words, axes[2 * i], axes[2 * i + 1]))
                        .collect()
                )
            );
            drop(expected);
            for restored in [false, true] {
                let mut output = vec![None; artifact.outputs().len()];
                let (r, counts) = run(
                    &native,
                    &args,
                    &mut output,
                    mode.execution(),
                    &memory,
                    restored,
                );
                r.unwrap();
                assert_eq!(outputs(&output), expected_data);
                assert_eq!(counts.product_output_regions.len(), 1);
                assert_eq!(counts.product_output_regions[0].1.len(), count);
                drop(output);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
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

#[test]
fn numeric_output_regions_shared_matvec_proves_origin_and_replays_in_source_order() {
    let catalog = mech_stdlib::source_catalog();
    for (source, expected) in [
        (
            "(a<[f64]> ** x<[f64]>, a<[f64]>' ** y<[f64]>)\n",
            Some([0, 1]),
        ),
        (
            "copy := a<[f64]>\n(copy' ** y<[f64]>, a ** x<[f64]>)\n",
            Some([1, 0]),
        ),
        ("(a<[f64]> ** x<[f64]>, b<[f64]>' ** y<[f64]>)\n", None),
        ("(a<[f64]> ** x<[f64]>, a ** y<[f64]>)\n", None),
    ] {
        for artifact in artifacts(source) {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let selected = recipes(&jit);
            assert_eq!(selected.len(), 1, "{source}");
            assert_eq!(selected[0].shared_product_pair(), expected, "{source}");
        }
    }
    let source = "p := a<[f64]> ** x<[f64]>\nq := a' ** y<[f64]>\n(q,p)\n";
    for artifact in artifacts(source) {
        let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let reference = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericOutputRegions,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        for (m, n, width, words) in [
            (9, 5, 1, vec![1e16f64.to_bits(), 1.0f64.to_bits(), (-1e16f64).to_bits(), (-0.0f64).to_bits()]),
            (4, 1, 1, vec![(-0.0f64).to_bits(), 1.0f64.to_bits()]),
            (
                6,
                19,
                1,
                vec![
                    1e16f64.to_bits(),
                    1.0f64.to_bits(),
                    (-1e16f64).to_bits(),
                    (-0.0f64).to_bits(),
                    2.5f64.to_bits(),
                ],
            ),
            (
                6,
                4,
                1,
                vec![
                    1e16f64.to_bits(),
                    1f64.to_bits(),
                    (-1e16f64).to_bits(),
                    1f64.to_bits(),
                ],
            ),
            (5, 3, 1, vec![(-0.0f64).to_bits(), 1, 1.25f64.to_bits()]),
            (1, 1, 1, vec![(-0.0f64).to_bits()]),
            (4, 5, 2, vec![1f64.to_bits(), (-2f64).to_bits()]),
            (0, 3, 1, vec![0x7ff80000000012ab]),
            (3, 0, 1, vec![0xfff80000000012ab]),
            (3, 3, 1, vec![1f64.to_bits(), 0x7ff80000000012ab]),
            (2, 3, 1, vec![f64::INFINITY.to_bits(), 0]),
            (4, 5, 1, vec![1.25f64.to_bits(), (-2f64).to_bits()]),
        ] {
            let ones = [1.0f64.to_bits()];
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("a", bits(&words, [m, n]), &[m, n]),
                    ("x", bits(&ones, [n, width]), &[n, width]),
                    ("y", bits(&ones, [m, width]), &[m, width]),
                ],
            );
            let owners = contents(&args);
            let before = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let mut control = vec![None; artifact.outputs().len()];
            let expected = reference.evaluate_into(&args, &mut control, mode.execution(), &memory);
            for restored in [false, true] {
                let mut output = vec![None; artifact.outputs().len()];
                let (actual, counts) = run(
                    &jit,
                    &args,
                    &mut output,
                    mode.execution(),
                    &memory,
                    restored,
                );
                assert_eq!(
                    actual.is_ok(),
                    expected.is_ok(),
                    "{m}x{n}x{width}: {actual:?} {expected:?}"
                );
                if actual.is_ok() {
                    assert_eq!(outputs(&output), outputs(&control));
                    if m * n != 0 && words.iter().all(|x| f64::from_bits(*x).is_finite()) {
                        assert_eq!(counts.product_output_regions.len(), 1);
                    }
                } else {
                    assert!(output.iter().all(Option::is_none));
                }
                assert_eq!(contents(&args), owners);
            }
            drop(control);
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                before
            );
        }
    }
}
