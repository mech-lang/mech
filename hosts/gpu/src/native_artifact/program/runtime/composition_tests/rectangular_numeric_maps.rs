//! Rectangular numeric source programs: native selection and exact fallback.
use super::*;

#[test]
fn rectangular_numeric_maps_execute_one_native_rectangle_and_match_ordinary_bits() {
    use super::numeric_maps::{Flags, run, typed_arguments};
    use mech_core::snapshot::F64Bits;
    let source =
        "data := values<[f64]:1,4>\n[[data[i] * data[j] | i <- 1u64..=3u64]' | j <- 1u64..=4u64]\n";
    let artifact = super::super::tests::artifact_source(source);
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(
        &mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap(),
    )
    .unwrap();
    for artifact in [artifact, decoded] {
        let mode = NativeProgramLimitMode::NoLimits;
        let jit = JitProgramArtifact::compile_with_limits(
            &artifact,
            &mech_stdlib::source_catalog(),
            mode.compilation(),
        )
        .unwrap();
        let rectangles = jit
            .descriptor()
            .metadata()
            .numeric_maps
            .regions
            .iter()
            .filter(|r| r.rectangle.is_some())
            .collect::<Vec<_>>();
        assert_eq!(rectangles.len(), 1);
        let rectangle = rectangles[0];
        let mech_engine::native_artifact::NativeControlLoop::Collection(outer) =
            &jit.descriptor().plan().iterations()[rectangle.iteration as usize]
        else {
            panic!("rectangle outer source")
        };
        assert!(
            matches!(
                outer.source(),
                mech_engine::native_artifact::NativeCollectionSource::U64Range(_)
            ),
            "block source must use a cursor while the rectangle executes natively"
        );
        crate::native_artifact::emit_program_object(&artifact, &mech_stdlib::source_catalog())
            .unwrap();
        for restored in [false, true] {
            let memory = mode.memory_budget();
            let cells = Data::Matrix(
                [1.25, -2.0, 3.5, 0.0]
                    .map(|x| Data::F64(F64Bits::from_f64(x)))
                    .into(),
            );
            let args = typed_arguments(&artifact, &memory, &[("values", cells, &[1, 4])]);
            let inputs = args
                .iter()
                .map(|v| v.canonical_data_draft().unwrap())
                .collect::<Vec<_>>();
            let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let mut expected = vec![None; artifact.outputs().len()];
            let (reference, ordinary) = run(
                &jit,
                &args,
                &mut expected,
                &memory,
                mode.execution(),
                restored,
                Flags {
                    ordinary: true,
                    ..Default::default()
                },
            );
            reference.unwrap();
            assert_eq!(ordinary.complete, 0);
            assert_eq!(ordinary.block_permutations, 1);
            assert_eq!(ordinary.direct_rectangles, 0);
            let mut output = vec![None; artifact.outputs().len()];
            let (result, counts) = run(
                &jit,
                &args,
                &mut output,
                &memory,
                mode.execution(),
                restored,
                Flags::default(),
            );
            result.unwrap();
            assert_eq!(counts.complete, 1, "{counts:?}");
            assert_eq!(counts.selected, 1, "{counts:?}");
            assert_eq!(counts.block_permutations, 0, "{counts:?}");
            assert_eq!(counts.direct_rectangles, 1, "{counts:?}");
            for &site in &rectangle.body {
                assert_eq!(
                    counts
                        .helpers
                        .keys()
                        .filter(|(at, _)| *at == u64::from(site))
                        .count(),
                    0,
                    "per-cell helper at {site}"
                );
            }
            assert_eq!(
                output
                    .last()
                    .unwrap()
                    .as_ref()
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                expected
                    .last()
                    .unwrap()
                    .as_ref()
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap()
            );
            assert_eq!(
                args.iter()
                    .map(|v| v.canonical_data_draft().unwrap())
                    .collect::<Vec<_>>(),
                inputs
            );
            drop((output, expected));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                retained
            );
            drop(args);
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

fn snapshots(output: &[Option<Value>]) -> Vec<Option<(mech_core::SchemaId, Vec<u64>, Data)>> {
    output
        .iter()
        .map(|v| {
            v.as_ref().map(|v| {
                (
                    v.schema(),
                    v.shape().parameter_values().to_vec(),
                    v.canonical_data_draft().unwrap(),
                )
            })
        })
        .collect()
}
fn artifacts(source: &str) -> [ProgramArtifact; 2] {
    let artifact = super::super::tests::artifact_source(source);
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(
        &mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap(),
    )
    .unwrap();
    [artifact, decoded]
}

#[test]
fn rectangular_numeric_maps_all_exact_kinds_keep_branches_shapes_fresh_payloads_and_empty_sources()
{
    exact_kinds(false);
}
#[test]
fn rectangular_numeric_maps_current_bounds_keep_all_exact_kinds_and_empty_sources() {
    exact_kinds(true);
}
fn exact_kinds(current: bool) {
    use super::numeric_maps::{Flags, run, typed_arguments};
    use mech_core::snapshot::F64Bits;
    let cases = [
        (
            "bool",
            vec![Data::Bool(true), Data::Bool(false), Data::Bool(true)],
        ),
        ("u8", vec![Data::U8(0), Data::U8(255), Data::U8(17)]),
        ("u16", vec![Data::U16(0), Data::U16(65535), Data::U16(17)]),
        (
            "u32",
            vec![Data::U32(0), Data::U32(u32::MAX), Data::U32(17)],
        ),
        (
            "u64",
            vec![Data::U64(0), Data::U64(u64::MAX), Data::U64(17)],
        ),
        (
            "i64",
            vec![Data::I64(i64::MIN), Data::I64(i64::MAX), Data::I64(-17)],
        ),
        (
            "f64",
            [0x8000_0000_0000_0000, 0x7fef_ffff_ffff_ffff, 1]
                .map(|x| Data::F64(F64Bits::from_bits(x)))
                .to_vec(),
        ),
        (
            "f64",
            [0x8000_0000_0000_0000, 0x7ff8_0000_0000_1234, 1]
                .map(|x| Data::F64(F64Bits::from_bits(x)))
                .to_vec(),
        ),
    ];
    for (kind, cells) in cases {
        let endpoints = if current {
            "begin..=end"
        } else {
            "1u64..=3u64"
        };
        let prefix = if current {
            "begin := first<u64>\nend := last<u64>\n"
        } else {
            ""
        };
        let source = format!(
            "{prefix}data := values<[{kind}]:1,3>\n[[((j == 1u64)? | true => data[i] | false => data[4u64 - i]) | i <- {endpoints}]' | j <- items<[u64]>]\n"
        );
        for artifact in artifacts(&source) {
            let mode = NativeProgramLimitMode::NoLimits;
            let catalog = mech_stdlib::source_catalog();
            let jit =
                JitProgramArtifact::compile_with_limits(&artifact, &catalog, mode.compilation())
                    .unwrap();
            assert_eq!(
                jit.descriptor()
                    .metadata()
                    .numeric_maps
                    .regions
                    .iter()
                    .filter(|r| r.rectangle.is_some())
                    .count(),
                1,
                "{kind}"
            );
            crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
            for restored in [false, true] {
                for items in [vec![], vec![1u64], vec![2u64, 1, 2, 3]] {
                    for values in [cells.clone(), cells.iter().rev().cloned().collect()] {
                        let memory = mode.memory_budget();
                        let args = typed_arguments(
                            &artifact,
                            &memory,
                            &[
                                ("values", Data::Matrix(values.into()), &[1, 3]),
                                ("first", Data::U64(1), &[]),
                                ("last", Data::U64(3), &[]),
                                (
                                    "items",
                                    Data::Matrix(items.iter().copied().map(Data::U64).collect()),
                                    &[1, items.len() as u64],
                                ),
                            ],
                        );
                        let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
                        let before = args
                            .iter()
                            .map(|v| v.canonical_data_draft().unwrap())
                            .collect::<Vec<_>>();
                        let mut reference = vec![None; artifact.outputs().len()];
                        let expected = run(
                            &jit,
                            &args,
                            &mut reference,
                            &memory,
                            mode.execution(),
                            restored,
                            Flags {
                                ordinary: true,
                                ..Default::default()
                            },
                        )
                        .0;
                        let mut output = vec![None; artifact.outputs().len()];
                        let (result, counts) = run(
                            &jit,
                            &args,
                            &mut output,
                            &memory,
                            mode.execution(),
                            restored,
                            Flags::default(),
                        );
                        let nonfinite = cells.iter().any(|cell| matches!(cell, Data::F64(bits) if !bits.to_f64().is_finite()));
                        if nonfinite {
                            let error = format!("{:?}", expected.unwrap_err());
                            assert!(error.contains("NonFiniteInput"), "{error}");
                            assert_eq!(format!("{:?}", result.unwrap_err()), error);
                            assert!(output.iter().all(Option::is_none));
                            assert_eq!(counts.complete, 0);
                            drop((output, reference, args));
                            assert_eq!((memory.used_bytes(), memory.retained_snapshot_nodes()), (0, 0));
                            continue;
                        }
                        expected.unwrap();
                        result.unwrap();
                        assert_eq!(
                            counts.complete,
                            u64::from(!items.is_empty()),
                            "{kind} {counts:?}"
                        );
                        assert_eq!(counts.block_permutations, 0, "{kind} {counts:?}");
                        assert_eq!(
                            counts.direct_rectangles,
                            u64::from(items.len() > 1),
                            "{kind} {counts:?}"
                        );
                        assert_eq!(snapshots(&output), snapshots(&reference), "{kind}");
                        assert_eq!(
                            args.iter()
                                .map(|v| v.canonical_data_draft().unwrap())
                                .collect::<Vec<_>>(),
                            before
                        );
                        drop((output, reference));
                        assert_eq!(
                            (memory.used_bytes(), memory.retained_snapshot_nodes()),
                            retained
                        );
                        drop(args);
                        assert_eq!(
                            (memory.used_bytes(), memory.retained_snapshot_nodes()),
                            (0, 0)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn rectangular_numeric_maps_replay_partial_bounds_and_arithmetic_errors_with_finite_limits() {
    finite_limits(false);
}
#[test]
fn rectangular_numeric_maps_current_bounds_preserve_finite_limits_and_original_errors() {
    finite_limits(true);
}
fn finite_limits(current: bool) {
    use super::numeric_maps::{Flags, run, typed_arguments};
    let source = "data := values<[u64]:1,3>\ndenominator := divisor<u64>\n[[((j == 1u64)? | true => data[i] / denominator | false => data[j + 8u64]) | i <- 1u64..=3u64]' | j <- items<[u64]>]\n";
    let source = if current {
        format!(
            "end := last<u64>\n{}",
            source.replace("1u64..=3u64", "1u64..=end")
        )
    } else {
        source.to_owned()
    };
    for artifact in artifacts(&source) {
        let mode = NativeProgramLimitMode::NoLimits;
        let jit = JitProgramArtifact::compile_with_limits(
            &artifact,
            &mech_stdlib::source_catalog(),
            mode.compilation(),
        )
        .unwrap();
        assert_eq!(
            jit.descriptor()
                .metadata()
                .numeric_maps
                .regions
                .iter()
                .filter(|r| r.rectangle.is_some())
                .count(),
            1
        );
        for restored in [false, true] {
            let memory = ManagedMemoryBudget::new(512 * 1024 * 1024);
            let make = |divisor, items: &[u64]| {
                typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        (
                            "values",
                            Data::Matrix(vec![Data::U64(2), Data::U64(4), Data::U64(6)].into()),
                            &[1, 3],
                        ),
                        ("divisor", Data::U64(divisor), &[]),
                        ("last", Data::U64(3), &[]),
                        (
                            "items",
                            Data::Matrix(items.iter().copied().map(Data::U64).collect()),
                            &[1, items.len() as u64],
                        ),
                    ],
                )
            };
            let good = make(2, &[1, 1]);
            let mut prior = vec![None; artifact.outputs().len()];
            run(
                &jit,
                &good,
                &mut prior,
                &memory,
                mode.execution(),
                restored,
                Flags {
                    ordinary: true,
                    ..Default::default()
                },
            )
            .0
            .unwrap();
            for args in [make(0, &[1]), make(2, &[2]), make(2, &[1, 2])] {
                let mut reference = prior.clone();
                let mut output = prior.clone();
                let expected = run(
                    &jit,
                    &args,
                    &mut reference,
                    &memory,
                    mode.execution(),
                    restored,
                    Flags {
                        ordinary: true,
                        ..Default::default()
                    },
                )
                .0
                .unwrap_err();
                let (actual, counts) = run(
                    &jit,
                    &args,
                    &mut output,
                    &memory,
                    mode.execution(),
                    restored,
                    Flags::default(),
                );
                assert!(
                    counts.selected > 0,
                    "native attempt must actually decline: {counts:?}"
                );
                assert_eq!(
                    format!("{:?}", actual.unwrap_err()),
                    format!("{expected:?}")
                );
                assert_eq!(snapshots(&output), snapshots(&prior));
                assert_eq!(snapshots(&reference), snapshots(&prior));
            }
            // Complete finite bounds admit a real rectangle. Tight variants
            // retain the original source success/error and old outputs.
            let mut generous = mode.execution();
            generous.execution.max_work = 1_000_000_000_000_000;
            generous.library.max_temporary_bytes = Some(512 * 1024 * 1024);
            generous.library.max_output_elements = Some(1_000_000);
            generous.library.max_output_bytes = Some(512 * 1024 * 1024);
            generous.library.max_retained_nodes = Some(1_000_000);
            generous.library.max_compute_work = Some(1_000_000_000_000_000);
            generous.library.max_comparison_work = Some(1_000_000_000_000_000);
            generous.library.max_cloned_bytes = Some(1_000_000_000_000_000);
            let mut output = prior.clone();
            let (result, counts) = run(
                &jit,
                &good,
                &mut output,
                &memory,
                generous,
                restored,
                Flags::default(),
            );
            result.unwrap();
            assert_eq!(counts.complete, 1);
            drop(output);
            for dimension in 0..9 {
                let mut policy = generous;
                match dimension {
                    0 => policy.execution.max_work = 100_000,
                    1 => policy.library.max_output_elements = Some(5),
                    2 => policy.library.max_output_bytes = Some(512),
                    3 => policy.library.max_temporary_bytes = Some(8192),
                    4 => policy.library.max_cloned_bytes = Some(32),
                    5 => policy.library.max_retained_nodes = Some(8),
                    6 => policy.library.max_compute_work = Some(1_000_000),
                    7 => policy.library.max_comparison_work = Some(0),
                    8 => policy.execution.max_transport_bytes = 64,
                    _ => unreachable!(),
                }
                let mut reference = prior.clone();
                let mut output = prior.clone();
                let (expected, _) = run(
                    &jit,
                    &good,
                    &mut reference,
                    &memory,
                    policy,
                    restored,
                    Flags {
                        ordinary: true,
                        ..Default::default()
                    },
                );
                let (actual, _) = run(
                    &jit,
                    &good,
                    &mut output,
                    &memory,
                    policy,
                    restored,
                    Flags::default(),
                );
                // The existing inner native map retains an exact three-cell
                // unsigned bank; ordinary Vec growth retains four cells.
                // A later transpose therefore reports a smaller actual clone
                // requirement. Keep exact origin/phase/dimension/limit and
                // rejection parity without treating spare capacity as data.
                use mech_core::{MemoryBudgetDimension, ResidentKernelError};
                use mech_engine::native_artifact::NativeCollectionInvocationError as LeafError;
                match (actual.as_ref().err(), expected.as_ref().err()) {
                    (
                        Some(NativeProgramExecutionError::Library {
                            origin: a,
                            error:
                                LeafError::Kernel(ResidentKernelError::ResourceLimit {
                                    phase: ap,
                                    dimension: MemoryBudgetDimension::ClonedBytes,
                                    required: ar,
                                    limit: al,
                                }),
                        }),
                        Some(NativeProgramExecutionError::Library {
                            origin: b,
                            error:
                                LeafError::Kernel(ResidentKernelError::ResourceLimit {
                                    phase: bp,
                                    dimension: MemoryBudgetDimension::ClonedBytes,
                                    required: br,
                                    limit: bl,
                                }),
                        }),
                    ) => {
                        assert_eq!((a, ap, al), (b, bp, bl));
                        assert!(
                            ar <= br,
                            "exact capacity may only lower the measured clone bound"
                        );
                    }
                    // Eliminating repeated selected-call preparation can
                    // finish within a compute cap that ordinary execution
                    // exhausts. Verify the complete semantic oracle in that
                    // case; the generated attempt still prepays its own work.
                    (
                        None,
                        Some(NativeProgramExecutionError::Collection {
                            error:
                                ResidentKernelError::ResourceLimit {
                                    dimension: MemoryBudgetDimension::ComputeWork,
                                    ..
                                },
                            ..
                        }),
                    ) => {
                        assert!(actual.is_ok());
                        assert_eq!(snapshots(&output), snapshots(&prior));
                    }
                    _ => assert_eq!(
                        format!("{:?}", actual.as_ref().err()),
                        format!("{:?}", expected.as_ref().err()),
                        "dimension {dimension}"
                    ),
                }
                assert_eq!(
                    snapshots(&output),
                    if actual.is_ok() {
                        snapshots(&prior)
                    } else {
                        snapshots(&reference)
                    },
                    "dimension {dimension}"
                );
            }
            drop((good, prior));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn rectangular_numeric_maps_reject_changed_loans_and_interleaving_then_retry() {
    changed_loans(false);
}
#[test]
fn rectangular_numeric_maps_current_bounds_reject_changed_loans_and_allow_retry() {
    changed_loans(true);
}
fn changed_loans(current: bool) {
    use super::numeric_maps::{Flags, run, typed_arguments};
    use mech_core::snapshot::F64Bits;
    let source = "data := values<[f64]:1,3>\n[[data[i] | i <- 1u64..=3u64]' | j <- items<[u64]>]\n";
    let source = if current {
        format!(
            "end := last<u64>\n{}",
            source.replace("1u64..=3u64", "1u64..=end")
        )
    } else {
        source.to_owned()
    };
    for artifact in artifacts(&source) {
        let mode = NativeProgramLimitMode::NoLimits;
        let jit = JitProgramArtifact::compile_with_limits(
            &artifact,
            &mech_stdlib::source_catalog(),
            mode.compilation(),
        )
        .unwrap();
        for restored in [false, true] {
            let memory = mode.memory_budget();
            let args = typed_arguments(
                &artifact,
                &memory,
                &[
                    (
                        "values",
                        Data::Matrix(
                            [1.0, 2.0, 3.0]
                                .map(|x| Data::F64(F64Bits::from_f64(x)))
                                .into(),
                        ),
                        &[1, 3],
                    ),
                    ("last", Data::U64(3), &[]),
                    (
                        "items",
                        Data::Matrix(vec![Data::U64(1), Data::U64(2)].into()),
                        &[1, 2],
                    ),
                ],
            );
            let mut prior = vec![None; artifact.outputs().len()];
            run(
                &jit,
                &args,
                &mut prior,
                &memory,
                mode.execution(),
                restored,
                Flags {
                    ordinary: true,
                    ..Default::default()
                },
            )
            .0
            .unwrap();
            let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
            for corrupt in [1, 3, 5, 8, 9, 14, 16, 17, 25, 26, 27, 28] {
                let mut output = prior.clone();
                let (result, counts) = run(
                    &jit,
                    &args,
                    &mut output,
                    &memory,
                    mode.execution(),
                    restored,
                    Flags {
                        corrupt,
                        ..Default::default()
                    },
                );
                assert!(result.is_err(), "corruption {corrupt}");
                assert!(counts.selected > 0);
                assert_eq!(snapshots(&output), snapshots(&prior));
                drop(output);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    retained
                );
                let mut output = prior.clone();
                let (result, counts) = run(
                    &jit,
                    &args,
                    &mut output,
                    &memory,
                    mode.execution(),
                    restored,
                    Flags {
                        interleave: true,
                        ..Default::default()
                    },
                );
                result.unwrap();
                assert_eq!(counts.complete, 1);
                assert_eq!(counts.interleaved_refused, 2);
                assert_eq!(snapshots(&output), snapshots(&prior));
                drop(output);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    retained
                );
            }
            drop((prior, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn rectangular_numeric_maps_keep_outer_dependent_inner_ranges_on_the_original_path() {
    for source in [
        "data := values<[f64]:1,3>\n[[data[i] | i <- j..=3u64]' | j <- items<[u64]>]\n",
        "data := values<[f64]:1,3>\n[[data[i] | i <- 1u64..=j]' | j <- items<[u64]>]\n",
    ] {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            assert!(
                jit.descriptor()
                    .metadata()
                    .numeric_maps
                    .regions
                    .iter()
                    .all(|r| r.rectangle.is_none())
            );
        }
    }
}

#[test]
fn rectangular_numeric_maps_current_endpoints_are_fresh_and_keep_original_failures() {
    use super::numeric_maps::{Flags, run, typed_arguments};
    for inclusive in [false, true] {
        let range = if inclusive {
            "begin..=end"
        } else {
            "begin..end"
        };
        let source = format!(
            "begin := first<u64>\nend := last<u64>\ndata := values<[u64]:1,5>\n[[data[i] + j | i <- {range}]' | j <- items<[u64]>]\n"
        );
        for artifact in artifacts(&source) {
            let mode = NativeProgramLimitMode::NoLimits;
            let jit = JitProgramArtifact::compile_with_limits(
                &artifact,
                &mech_stdlib::source_catalog(),
                mode.compilation(),
            )
            .unwrap();
            let rectangles = jit
                .descriptor()
                .metadata()
                .numeric_maps
                .regions
                .iter()
                .filter(|r| r.rectangle.is_some())
                .collect::<Vec<_>>();
            assert_eq!(rectangles.len(), 1);
            assert!(rectangles[0].rectangle.as_ref().unwrap().fixed().is_none());
            crate::native_artifact::emit_program_object(&artifact, &mech_stdlib::source_catalog())
                .unwrap();
            for restored in [false, true] {
                let memory = mode.memory_budget();
                let make = |first, last, items: &[u64]| {
                    typed_arguments(
                        &artifact,
                        &memory,
                        &[
                            ("first", Data::U64(first), &[]),
                            ("last", Data::U64(last), &[]),
                            (
                                "values",
                                Data::Matrix([17, 34, 51, 68, 85].map(Data::U64).into()),
                                &[1, 5],
                            ),
                            (
                                "items",
                                Data::Matrix(items.iter().copied().map(Data::U64).collect()),
                                &[1, items.len() as u64],
                            ),
                        ],
                    )
                };
                // Different starts, rows and column counts on the SAME compiled
                // program, including a one-row result and repeated source words.
                for (first, last, items) in [
                    (1, if inclusive { 3 } else { 4 }, vec![2, 1]),
                    (3, if inclusive { 5 } else { 6 }, vec![3, 1, 3, 2]),
                    (2, if inclusive { 2 } else { 3 }, vec![9]),
                    (1, if inclusive { 5 } else { 6 }, vec![4, 2, 4]),
                ] {
                    let args = make(first, last, &items);
                    let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
                    let input_before = args
                        .iter()
                        .map(|v| v.canonical_data_draft().unwrap())
                        .collect::<Vec<_>>();
                    let mut ordinary = vec![None; artifact.outputs().len()];
                    run(
                        &jit,
                        &args,
                        &mut ordinary,
                        &memory,
                        mode.execution(),
                        restored,
                        Flags {
                            ordinary: true,
                            ..Default::default()
                        },
                    )
                    .0
                    .unwrap();
                    let mut output = vec![None; artifact.outputs().len()];
                    let (result, counts) = run(
                        &jit,
                        &args,
                        &mut output,
                        &memory,
                        mode.execution(),
                        restored,
                        Flags::default(),
                    );
                    result.unwrap();
                    assert_eq!(counts.complete, 1, "{counts:?}");
                    assert_eq!(counts.block_permutations, 0);
                    assert_eq!(snapshots(&output), snapshots(&ordinary));
                    assert_eq!(
                        args.iter()
                            .map(|v| v.canonical_data_draft().unwrap())
                            .collect::<Vec<_>>(),
                        input_before
                    );
                    drop((ordinary, output));
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        retained
                    );
                    drop(args);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        (0, 0)
                    );
                }
                let good = make(1, 3, &[1, 2]);
                let mut prior = vec![None; artifact.outputs().len()];
                run(
                    &jit,
                    &good,
                    &mut prior,
                    &memory,
                    mode.execution(),
                    restored,
                    Flags {
                        ordinary: true,
                        ..Default::default()
                    },
                )
                .0
                .unwrap();
                // The ordinary source owns errors for reversed/empty/overflowed
                // ranges and checked matrix accesses, including partial banks.
                let mut failures = vec![(9, 2), (0, u64::MAX), (0, 1), (u64::MAX, u64::MAX)];
                if !inclusive {
                    failures.push((2, 2));
                }
                for (first, last) in failures {
                    for items in [vec![], vec![1, 2]] {
                        let args = make(first, last, &items);
                        let mut reference = prior.clone();
                        let mut output = prior.clone();
                        let expected = run(
                            &jit,
                            &args,
                            &mut reference,
                            &memory,
                            mode.execution(),
                            restored,
                            Flags {
                                ordinary: true,
                                ..Default::default()
                            },
                        )
                        .0;
                        let (actual, _) = run(
                            &jit,
                            &args,
                            &mut output,
                            &memory,
                            mode.execution(),
                            restored,
                            Flags::default(),
                        );
                        assert_eq!(
                            format!("{:?}", actual.as_ref().err()),
                            format!("{:?}", expected.as_ref().err()),
                            "{first}..{last}, outer={items:?}"
                        );
                        assert_eq!(actual.is_ok(), items.is_empty());
                        assert_eq!(snapshots(&output), snapshots(&reference));
                        if actual.is_err() {
                            assert_eq!(snapshots(&output), snapshots(&prior));
                        }
                    }
                }
                drop((good, prior));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
            }
        }
    }
}

#[test]
fn rectangular_numeric_maps_current_bounds_cannot_become_fixed_phase_banks() {
    use crate::native_artifact::program::prepare::numeric_phase::matrix_maps;
    let source = "end := last<u64>\ndata := values<[u64]:1,3>\n[[data[i] + j | i <- 1u64..=end]' | j <- 1u64..=4u64]\n";
    for artifact in artifacts(source) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let metadata = jit.descriptor().metadata();
        assert_eq!(
            metadata
                .numeric_maps
                .regions
                .iter()
                .filter(|r| r.rectangle.as_ref().is_some_and(|r| r.fixed().is_none()))
                .count(),
            1
        );
        assert!(
            matrix_maps::from_layout(&metadata.plan.facts(), &metadata.numeric_maps)
                .iter()
                .all(|map| map
                    .region
                    .rectangle
                    .as_ref()
                    .is_none_or(|r| r.fixed().is_some()))
        );
    }
}

#[test]
fn rectangular_numeric_maps_spent_shared_comparison_fuel_declines_and_recovers() {
    use super::numeric_maps::{Flags, run, typed_arguments};
    for current in [false, true] {
        let endpoint = if current { "end" } else { "3u64" };
        let source = format!(
            "end := last<u64>\ndata := values<[u64]:1,3>\n[[data[i] + j | i <- 1u64..={endpoint}]' | j <- items<[u64]>]\n"
        );
        for artifact in artifacts(&source) {
            let mode = NativeProgramLimitMode::NoLimits;
            let jit = JitProgramArtifact::compile_with_limits(
                &artifact,
                &mech_stdlib::source_catalog(),
                mode.compilation(),
            )
            .unwrap();
            let header = jit
                .descriptor()
                .metadata()
                .numeric_maps
                .regions
                .iter()
                .find(|region| region.rectangle.is_some())
                .unwrap()
                .header;
            for restored in [false, true] {
                let memory = mode.memory_budget();
                let args = typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        ("last", Data::U64(3), &[]),
                        (
                            "values",
                            Data::Matrix([2, 4, 6].map(Data::U64).into()),
                            &[1, 3],
                        ),
                        ("items", Data::Matrix([1, 2].map(Data::U64).into()), &[1, 2]),
                    ],
                );
                let aliases = args.clone();
                let inputs = args
                    .iter()
                    .map(|v| v.canonical_data_draft().unwrap())
                    .collect::<Vec<_>>();
                let mut policy = mode.execution();
                policy.library.max_comparison_work = Some(1_000_000_000_000);
                let mut prior = vec![None; artifact.outputs().len()];
                let (result, selected) = run(
                    &jit,
                    &args,
                    &mut prior,
                    &memory,
                    policy,
                    restored,
                    Flags::default(),
                );
                result.unwrap();
                assert!(selected.elements.contains_key(&u64::from(header)));
                let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
                let mut expected = prior.clone();
                let mut output = prior.clone();
                let reference = run(
                    &jit,
                    &args,
                    &mut expected,
                    &memory,
                    policy,
                    restored,
                    Flags {
                        ordinary: true,
                        corrupt: 29,
                        ..Default::default()
                    },
                )
                .0;
                assert!(
                    reference.is_err(),
                    "spent source comparison ledger must reject"
                );
                let (actual, counts) = run(
                    &jit,
                    &args,
                    &mut output,
                    &memory,
                    policy,
                    restored,
                    Flags {
                        corrupt: 29,
                        ..Default::default()
                    },
                );
                assert!(
                    actual.is_err(),
                    "spent shared ledger cannot fund a native rectangle: {actual:?} {counts:?}"
                );
                assert!(
                    !counts.elements.contains_key(&u64::from(header)),
                    "spent comparison ledger must decline before the rectangular loan: {counts:?}"
                );
                assert_eq!(snapshots(&output), snapshots(&prior));
                assert_eq!(snapshots(&expected), snapshots(&prior));
                drop((output, expected));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    retained
                );
                let (retry, counts) = run(
                    &jit,
                    &args,
                    &mut prior,
                    &memory,
                    policy,
                    restored,
                    Flags::default(),
                );
                retry.unwrap();
                assert!(counts.elements.contains_key(&u64::from(header)));
                assert_eq!(
                    args.iter()
                        .map(|v| v.canonical_data_draft().unwrap())
                        .collect::<Vec<_>>(),
                    inputs
                );
                assert_eq!(
                    aliases
                        .iter()
                        .map(|v| v.canonical_data_draft().unwrap())
                        .collect::<Vec<_>>(),
                    inputs
                );
                drop((prior, args, aliases));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
            }
        }
    }
}

#[test]
fn rectangular_numeric_maps_pay_each_original_row_transpose_comparison_fee() {
    use super::numeric_maps::{Flags, run, typed_arguments};
    use mech_core::snapshot::F64Bits;
    for (kind, cells) in [
        ("u64", vec![Data::U64(2), Data::U64(4), Data::U64(6)]),
        (
            "f64",
            [1.25, -0.0, 7.5]
                .map(|x| Data::F64(F64Bits::from_f64(x)))
                .to_vec(),
        ),
    ] {
        for current in [false, true] {
            let endpoint = if current { "end" } else { "3u64" };
            let source = format!(
                "end := last<u64>\ndata := values<[{kind}]:1,3>\n[[data[i] | i <- 1u64..={endpoint}]' | j <- items<[u64]>]\n"
            );
            for artifact in artifacts(&source) {
                let mode = NativeProgramLimitMode::NoLimits;
                let jit = JitProgramArtifact::compile_with_limits(
                    &artifact,
                    &mech_stdlib::source_catalog(),
                    mode.compilation(),
                )
                .unwrap();
                for restored in [false, true] {
                    for columns in [1u64, 4] {
                        let memory = mode.memory_budget();
                        let args = typed_arguments(
                            &artifact,
                            &memory,
                            &[
                                ("last", Data::U64(3), &[]),
                                ("values", Data::Matrix(cells.clone().into()), &[1, 3]),
                                (
                                    "items",
                                    Data::Matrix((1..=columns).map(Data::U64).collect()),
                                    &[1, columns],
                                ),
                            ],
                        );
                        let aliases = args.clone();
                        let before = args
                            .iter()
                            .map(|v| v.canonical_data_draft().unwrap())
                            .collect::<Vec<_>>();
                        let mut reference = vec![None; artifact.outputs().len()];
                        let (source, source_counts) = run(
                            &jit,
                            &args,
                            &mut reference,
                            &memory,
                            mode.execution(),
                            restored,
                            Flags {
                                corrupt: 30,
                                ..Default::default()
                            },
                        );
                        let source = source.unwrap();
                        assert_eq!(source_counts.transpose_complete, columns);
                        assert!(source.comparison_work > 0);
                        let mut output = vec![None; artifact.outputs().len()];
                        let (native, counts) = run(
                            &jit,
                            &args,
                            &mut output,
                            &memory,
                            mode.execution(),
                            restored,
                            Flags::default(),
                        );
                        let native = native.unwrap();
                        assert_eq!(counts.transpose_complete, 0);
                        assert_eq!(counts.complete, 1);
                        assert!(
                            native.comparison_work >= source.comparison_work,
                            "all original row fees must be paid: native={native:?}, source={source:?}"
                        );
                        assert!(
                            native.visits < source.visits,
                            "physical visits must remain honest"
                        );
                        assert_eq!(snapshots(&output), snapshots(&reference));
                        assert_eq!(
                            aliases
                                .iter()
                                .map(|v| v.canonical_data_draft().unwrap())
                                .collect::<Vec<_>>(),
                            before
                        );
                        drop((args, aliases, output, reference));
                        assert_eq!(
                            (memory.used_bytes(), memory.retained_snapshot_nodes()),
                            (0, 0)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn compact_masked_maps_keep_live_aliases_and_simultaneous_reads_in_linked_objects() {
    run_linked_masked_map(false);
}

#[test]
fn compact_source_work_reports_masked_cells_copy_bytes_and_phase_decisions() {
    run_linked_masked_map(true);
}

fn run_linked_masked_map(work: bool) {
    use crate::native_artifact::{
        NativeCompilerConfiguration, emit_compact_closed_object_with_configuration_for_diagnostic,
    };
    use std::{fs, path::Path, process::Command};

    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/native/compact-masked-map-alias.mec"
    ));
    let host = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/compact_masked_map_alias.rs");
    let config = NativeCompilerConfiguration::capture(
        work.then(|| ("MECH_COMPACT_SOURCE_WORK".into(), "1".into())),
    );
    let catalog = mech_stdlib::source_catalog();
    let mut first_error = None;
    for artifact in artifacts(source) {
        let (object, metadata) = emit_compact_closed_object_with_configuration_for_diagnostic(
            &artifact, &catalog, &config, work, None,
        ).unwrap();
        if work {
            let rows = metadata["compact_phase_admission"].as_array().unwrap();
            assert!(!rows.is_empty());
            assert!(rows.iter().all(|r| r["header"].is_u64() &&
                (r["selected"] == true || r["rejection"].is_string())));
        } else {
            assert!(metadata.get("source_work").is_none());
        }
        assert_eq!(metadata["symbol"], "mech_compact_closed_v2");
        assert_eq!(metadata["input_words"], 9);
        assert_eq!(metadata["output_words"], 12);
        let ports = metadata["inputs"].as_array().unwrap();
        let offsets = ["matrix", "selection", "passes", "failAt"].map(|wanted| {
            let port = ports.iter().find(|port| {
                mech_engine::decode_source_input_name(port["name"].as_str().unwrap()).as_deref() == Some(wanted)
            }).unwrap();
            port["input_offset"].as_u64().unwrap().to_string()
        });

        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join("entry.o"), object).unwrap();
        let worker = temp.path().join(format!("worker{}", std::env::consts::EXE_SUFFIX));
        let linked = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
            .current_dir(temp.path())
            .args(if work { &["--cfg", "source_work"][..] } else { &[] })
            .args(["--edition=2024", "-C", "link-arg=entry.o", "-o"])
            .arg(&worker).arg(&host).output().unwrap();
        assert!(linked.status.success(), "{}", String::from_utf8_lossy(&linked.stderr));
        let run = Command::new(worker).args(offsets).output().unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let error_origin = String::from_utf8(run.stdout).unwrap().trim().parse::<u64>().unwrap();
        assert!(error_origin < metadata["source_blocks"].as_u64().unwrap());
        assert_eq!(error_origin, *first_error.get_or_insert(error_origin));
    }
}
