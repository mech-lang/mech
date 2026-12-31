//! Source/decoded/restored comparisons for native point expression prefixes.
use super::ordered_map_dots::compare as compare_pair;
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use crate::native_artifact::program::codegen::numeric_cell_prefix;
use mech_core::snapshot::F64Bits;
fn pair(artifact: &ProgramArtifact) -> (JitProgramArtifact, JitProgramArtifact) {
    let catalog = mech_stdlib::source_catalog();
    let fast = JitProgramArtifact::compile(artifact, &catalog).unwrap();
    let old = JitProgramArtifact::compile_for_test(
        artifact,
        &catalog,
        OptimizationPass::CellExpressionPrefixes,
    )
    .unwrap();
    assert!(
        fast.descriptor()
            .metadata()
            .closed_tails
            .regions
            .iter()
            .filter_map(|r| r.numeric.as_ref())
            .any(
                |p| !numeric_cell_prefix::derive(&fast.descriptor().metadata().plan.facts(), p)
                    .is_empty()
            ),
        "source-derived point prefix actually admitted"
    );
    crate::native_artifact::emit_program_object(artifact, &catalog).unwrap();
    (fast, old)
}
fn compare(
    fast: &JitProgramArtifact,
    old: &JitProgramArtifact,
    artifact: &ProgramArtifact,
    args: &[Value],
    memory: &ManagedMemoryBudget,
    limits: NativeProgramExecutionLimits,
    restored: bool,
) {
    let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
    let aliases = args.to_vec();
    let mut outputs = vec![None; artifact.outputs().len()];
    let mut previous = outputs.clone();
    compare_pair(
        fast,
        old,
        args,
        memory,
        limits,
        restored,
        &mut outputs,
        &mut previous,
    );
    assert_eq!(contents(&aliases), contents(args));
    outputs.fill(None);
    previous.fill(None);
    assert_eq!(
        (memory.used_bytes(), memory.retained_snapshot_nodes()),
        retained,
        "all prefix and fallback temporaries released"
    );
}
fn source(expression: &str, shape: [u64; 2]) -> String {
    let [rows, columns] = shape;
    format!(
        r#"+> math
#Walk(initial<[f64]:{rows},{columns}>, row<u64>, first<u64>, end<u64>, offset<u64>, gain<f64>) => <[f64]:{rows},{columns}>
  | :Sweep(a<[f64]:{rows},{columns}>, r<u64>, c<u64>, end<u64>, offset<u64>, gain<f64>)
  | :Done(a<[f64]:{rows},{columns}>).
#Walk(initial,row,first,end,offset,gain) -> :Sweep(initial,row,first,end,offset,gain)
  :Sweep(a,r,c,end,offset,gain)
    | c >= end -> :Done(a)
    | * -> {{
        value := {expression}
        ~next := a
        next[r,c] = value
      }} -> :Sweep(next,r,c + 1u64,end,offset,gain)
  :Done(a) => a.
a := input<[f64]:{rows},{columns}>
answer := #Walk(a,row<u64>,first<u64>,last<u64>,offset<u64>,gain<f64>)
(answer,a)
"#
    )
}

#[test]
fn cell_prefix_public_sequential_dependencies_bits_aliases_errors_and_restored_replay() {
    for expression in [
        "(a[r,c] + a[r,c + offset]) / gain",
        "a[r,c - offset] - gain * a[r,c]",
        "-math/sqrt(1.0 / (a[r,c] * a[r,c + offset]))",
        "(a[r,c] + a[r,c + offset]) * (a[r,c] - a[r,c + offset]) / gain",
    ] {
        for shape in [[2, 5], [5, 2], [1, 10]] {
            for artifact in artifacts(&source(expression, shape)) {
                let (fast, old) = pair(&artifact);
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let samples = [
                    0u64,
                    (-0.0f64).to_bits(),
                    1,
                    1.25f64.to_bits(),
                    f64::MAX.to_bits(),
                    f64::INFINITY.to_bits(),
                    f64::NEG_INFINITY.to_bits(),
                    0x7ff8_1234_5678_9abc,
                    0x7ff0_1234_5678_9abc,
                    0xfff8_4321_1234_abcd,
                ];

                for seed in 0..samples.len() {
                    let cells = (0..10)
                        .map(|i| Data::F64(F64Bits::from_bits(samples[(seed + i) % samples.len()])))
                        .collect::<Vec<_>>();
                    for (row, first, last, offset) in [
                        (1, 1, shape[1], 0),
                        (1, 2, shape[1], 1),
                        (shape[0], 1, shape[1] + 1, 1),
                        (0, 1, 3, 0),
                        (1, 0, 3, 1),
                        (1, 1, 3, u64::MAX),
                        (1, 1, 1, 0),
                    ] {
                        let args = numeric_maps::typed_arguments(
                            &artifact,
                            &memory,
                            &[
                                ("input", Data::Matrix(cells.clone().into()), &shape),
                                ("row", Data::U64(row), &[]),
                                ("first", Data::U64(first), &[]),
                                ("last", Data::U64(last), &[]),
                                ("offset", Data::U64(offset), &[]),
                                ("gain", Data::F64(F64Bits::from_f64(9.0)), &[]),
                            ],
                        );
                        for restored in [false, true] {
                            compare(
                                &fast,
                                &old,
                                &artifact,
                                &args,
                                &memory,
                                mode.execution(),
                                restored,
                            );
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn cell_prefix_public_finite_caps_exact_reports_and_cleanup_after_prior_changes() {
    for artifact in artifacts(&source("(a[r,c] + a[r,c + offset]) / gain", [3, 4])) {
        let (fast, old) = pair(&artifact);
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
        for restored in [false, true] {
            for zero in [false, true] {
                let cells = (0..12)
                    .map(|v| Data::F64(F64Bits::from_f64(if zero { 0.0 } else { v as f64 + 1.0 })))
                    .collect::<Vec<_>>();
                let mut outputs = vec![None; artifact.outputs().len()];
                let mut previous = outputs.clone();
                for last in [4, 5] {
                    let args = numeric_maps::typed_arguments(
                        &artifact,
                        &memory,
                        &[
                            ("input", Data::Matrix(cells.clone().into()), &[3, 4]),
                            ("row", Data::U64(2), &[]),
                            ("first", Data::U64(1), &[]),
                            ("last", Data::U64(last), &[]),
                            ("offset", Data::U64(1), &[]),
                            ("gain", Data::F64(F64Bits::from_f64(2.0)), &[]),
                        ],
                    );
                    compare_pair(
                        &fast,
                        &old,
                        &args,
                        &memory,
                        mode.execution(),
                        restored,
                        &mut outputs,
                        &mut previous,
                    );
                    let mut cap = mode.execution();
                    cap.library.max_compute_work = Some(1);
                    compare_pair(
                        &fast,
                        &old,
                        &args,
                        &memory,
                        cap,
                        restored,
                        &mut outputs,
                        &mut previous,
                    );
                    cap = mode.execution();
                    cap.library.max_cloned_bytes = Some(0);
                    compare_pair(
                        &fast,
                        &old,
                        &args,
                        &memory,
                        cap,
                        restored,
                        &mut outputs,
                        &mut previous,
                    );
                    compare_pair(
                        &fast,
                        &old,
                        &args,
                        &memory,
                        mode.execution(),
                        restored,
                        &mut outputs,
                        &mut previous,
                    );
                }
                outputs.fill(None);
                previous.fill(None);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    retained,
                    "cleanup after prior published values, late errors, finite denial and retry"
                );
            }
        }
    }
}
#[test]
fn cell_prefix_proof_tracks_full_source_read_tree_and_single_export_without_loop_crossing() {
    for artifact in artifacts(include_str!(
        "../../../../../tests/fixtures/polybench/seidel-2d.mec"
    )) {
        let catalog = mech_stdlib::source_catalog();
        let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let metadata = jit.descriptor().metadata();
        let prefixes = metadata
            .closed_tails
            .regions
            .iter()
            .filter_map(|r| r.numeric.as_ref())
            .flat_map(|p| numeric_cell_prefix::derive(&metadata.plan.facts(), p))
            .collect::<Vec<_>>();
        assert!(
            prefixes
                .iter()
                .any(|p| p.read_sites.len() == 9 && p.exports.len() == 1),
            "complete nine-read ordered cell expression"
        );
        for prefix in prefixes {
            assert!(prefix.sites.len() < 128);
            assert!(!prefix.sites.contains(&(prefix.next as usize)));
        }
    }
}

#[test]
fn cell_prefix_source_proof_declines_integer_reads_writes_and_branch_crossings() {
    let ordinary = source("a[r,c] + a[r,c + offset]", [2, 5]);
    let split = ordinary.replace("value := a[r,c] + a[r,c + offset]", "x := a[r,c]\n        ~changed := a\n        changed[r,c] = gain\n        value := x + changed[r,c + offset]");
    let branch = ordinary.replace("value := a[r,c] + a[r,c + offset]", "x := a[r,c]\n        choice := gain > 0.0\n        value := x + (choice? | true => a[r,c + offset] | false => a[r,c])");
    let cases = [ordinary.replace("f64", "u64"), split, branch];
    for source in cases {
        for artifact in artifacts(&source) {
            let catalog = mech_stdlib::source_catalog();
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let metadata = jit.descriptor().metadata();
            assert!(
                metadata
                    .closed_tails
                    .regions
                    .iter()
                    .filter_map(|r| r.numeric.as_ref())
                    .all(|p| numeric_cell_prefix::derive(&metadata.plan.facts(), p).is_empty()),
                "no prefix crosses an unsupported read kind, write or branch"
            );
        }
    }
}

#[test]
fn cell_prefix_load_only_escaping_values_keep_original_checks_and_public_errors() {
    let ordinary = source("a[r,c] + a[r,c + offset]", [2, 5]);
    let text = ordinary.replace("value := a[r,c] + a[r,c + offset]", "left := a[r,c]\n        right := a[r,c + offset]\n        value := ((left < right)? | true => right | false => left)");
    assert_ne!(ordinary, text);
    let partial = text.replace(
        "right := a[r,c + offset]",
        "right := a[r,c + offset] + gain",
    );
    for text in [text, partial] {
        for artifact in artifacts(&text) {
            let catalog = mech_stdlib::source_catalog();
            let fast = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let old = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::CellExpressionPrefixes,
            )
            .unwrap();
            let metadata = fast.descriptor().metadata();
            assert!(
                metadata
                    .closed_tails
                    .regions
                    .iter()
                    .filter_map(|r| r.numeric.as_ref())
                    .all(
                        |proof| numeric_cell_prefix::derive(&metadata.plan.facts(), proof)
                            .is_empty()
                    ),
                "two escaping loads collapse no floating classifications"
            );
            let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
            assert!(
                object.metadata()["compiled_numeric_write_loops"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|row| row["cell_expression_prefixes"]
                        .as_array()
                        .unwrap()
                        .is_empty()),
                "ordinary native checks actually emitted"
            );
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            for special in [
                None,
                Some(0x7ff0_1234_5678_9abcu64),
                Some(f64::INFINITY.to_bits()),
            ] {
                let mut cells = (0..10)
                    .map(|n| Data::F64(F64Bits::from_f64(n as f64 / 13.0)))
                    .collect::<Vec<_>>();
                if let Some(bits) = special {
                    cells[3] = Data::F64(F64Bits::from_bits(bits));
                }
                for last in [5, 6] {
                    let args = numeric_maps::typed_arguments(
                        &artifact,
                        &memory,
                        &[
                            ("input", Data::Matrix(cells.clone().into()), &[2, 5]),
                            ("row", Data::U64(1), &[]),
                            ("first", Data::U64(1), &[]),
                            ("last", Data::U64(last), &[]),
                            ("offset", Data::U64(1), &[]),
                            ("gain", Data::F64(F64Bits::from_f64(9.0)), &[]),
                        ],
                    );
                    for restored in [false, true] {
                        compare(
                            &fast,
                            &old,
                            &artifact,
                            &args,
                            &memory,
                            mode.execution(),
                            restored,
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn compact_cell_windows_require_bounded_offsets_for_each_integer_subexpression() {
    use crate::native_artifact::{
        NativeCompilerConfiguration, emit_compact_closed_object_with_configuration_for_diagnostic,
    };
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    for (expression, expected_reads) in [
        (
            "(a[r - 1u64,c] + a[r,c - 1u64] - a[r + 1u64,c + 1u64]) / gain",
            Some(3),
        ),
        ("(a[r,c - 1u64] + a[r,c + 1u64]) / gain", Some(2)),
        ("(a[r,c] + a[r + offset,c + 1u64]) / gain", None),
        // The final coordinate lies in the footprint, but the intermediate
        // addition can fail. Its ordinary source check must stay reachable.
        ("(a[r + 4u64 - 4u64,c] + a[r - 1u64,c + 1u64]) / gain", None),
    ] {
        for artifact in artifacts(&source(expression, [5, 7])) {
            let (_, metadata) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            let windows: Vec<_> = metadata["numeric_phases"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|phase| phase["cell_windows"].as_array())
                .flatten()
                .map(|row| row[1].as_u64().unwrap())
                .collect();
            assert_eq!(
                windows,
                expected_reads.into_iter().collect::<Vec<_>>(),
                "{expression}"
            );
        }
    }
}

#[test]
fn compact_row_runs_require_a_stable_full_carrier_and_exclusive_column_guard() {
    use crate::native_artifact::{
        NativeCompilerConfiguration, emit_compact_closed_object_with_configuration_for_diagnostic,
    };
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    let base = source("(a[r,c - 1u64] + a[r,c] + a[r,c + 1u64]) / gain", [5, 7]);
    for (label, text, expect) in [
        ("matching tagged carry", base.clone(), true),
        (
            "other live scalar changes",
            base.replace("1u64,end,offset,gain)", "1u64,end,offset + 1u64,gain)"),
            false,
        ),
        // No extra scalar operation: reusing an already available column
        // as a different payload field still changes the visible source state.
        (
            "other carried scalar replaced",
            base.replace("1u64,end,offset,gain)", "1u64,end,c,gain)"),
            false,
        ),
        (
            "second column-dependent guard",
            base.replace(
                "    | c >= end",
                "    | c == 4u64 -> :Done(a)\n    | c >= end",
            ),
            false,
        ),
        (
            "changes row",
            base.replace(":Sweep(next,r,c +", ":Sweep(next,r + 1u64,c +"),
            false,
        ),
        (
            "column skips a point",
            base.replace("c + 1u64,end,offset", "c + 2u64,end,offset"),
            false,
        ),
        (
            "inclusive final point",
            base.replace("c >= end", "c > end"),
            false,
        ),
        (
            "wrong result carried",
            base.replace(":Sweep(next,r,c +", ":Sweep(a,r,c +"),
            false,
        ),
    ] {
        for artifact in artifacts(&text) {
            let (_, metadata) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            let runs: Vec<_> = metadata["numeric_phases"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|p| p["row_runs"].as_array())
                .flatten()
                .collect();
            assert_eq!(runs.len(), usize::from(expect), "{label}");
            if expect {
                assert_eq!(runs[0][2], 3);
                assert_eq!(runs[0][3], 1);
            }
        }
    }
}

#[test]
fn compact_ordered_conditional_fold_requires_an_exact_update_and_one_stable_limit() {
    use crate::native_artifact::{
        NativeCompilerConfiguration, emit_compact_closed_object_with_configuration_for_diagnostic,
    };
    let base = include_str!("../../../../../tests/fixtures/polybench/nussinov.mec");
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    for (label, text, expected) in [
        ("mixed horizontal and vertical reads", base.to_owned(), 1),
        (
            "both inputs run along columns",
            base.replace("table[k + 1u64,j]", "table[j,k + 1u64]"),
            1,
        ),
        (
            "strict tie changes source select",
            base.replace("a >= b?", "a > b?"),
            0,
        ),
        (
            "inclusive final coordinate",
            base.replace("| k < j ->", "| k <= j ->"),
            0,
        ),
        (
            "induction skips a source point",
            base.replace("j, k + 1u64, most", "j, k + 2u64, most"),
            0,
        ),
        (
            "other fields change",
            base.replace(
                ":Split(table, i, j, k + 1u64",
                ":Split(table, j, i, k + 1u64",
            ),
            0,
        ),
    ] {
        for artifact in artifacts(&text) {
            let (_, metadata) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            let runs: usize = metadata["numeric_phases"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|phase| phase["ordered_conditional_folds"].as_array())
                .map(Vec::len)
                .sum();
            assert_eq!(runs, expected, "{label}");
        }
    }
}
