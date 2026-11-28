//! Exact child-cycle proof and ordinary checked-lowering equivalence.
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use mech_core::snapshot::F64Bits;
fn source() -> String {
    super::numeric_generators::source("4u64").replace("]'\n(answer,image)", "]\n(answer,image)")
}
fn finishes(counts: &observe::Counts) -> u64 {
    counts
        .helpers
        .iter()
        .filter(|((_, op), _)| *op == GlobalHelper::NumericGeneratorFinish.raw())
        .map(|(_, n)| n)
        .sum()
}
fn reverse() -> String {
    source()
        .replace("]',1u64,0.0)", "]',3u64,0.0)")
        .replace("at < end", "at > 0u64")
        .replace("at + 1u64", "at - 1u64")
}
#[test]
fn numeric_generator_counted_cycles_prove_seed_stride_order_terminal_and_exact_totals() {
    for (text, count) in [
        (source(), 3),
        (source().replace("at + 1u64", "at + 2u64"), 2),
        (reverse(), 3),
    ] {
        for artifact in artifacts(&text) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let m = jit.descriptor().metadata();
            assert_eq!(m.numeric_generators.regions.len(), 1);
            let child = &m.numeric_generators.regions[0].region.children[0];
            let p = child
                .counted
                .as_ref()
                .expect("complete deterministic exact cycle");
            assert_eq!(p.count, count);
            assert_eq!(
                p.traversals,
                count + 2,
                "failed active guard and terminal state"
            );
            assert!(p.traversals <= child.trips.maximum);
            assert_eq!(p.bounds.len(), 2, "one source read and one private write");
            assert!(!p.total_words.is_empty());
            assert_eq!(p.body[0], p.header);
            assert_eq!(p.finish.iter().filter(|&&site| site == p.header).count(), 2);
        }
    }
}
#[test]
fn numeric_generator_counted_cycles_decline_unproved_control_addresses_and_progress() {
    for text in [
        source().replace("source[at]", "source[at + 1u64]"),
        source().replace(
            "value := a * source[at] + prior",
            "value := ((a > 0.0)? | true => a * source[at] + prior | false => prior)",
        ),
        source().replace("at + 1u64", "at"),
        source().replace("at + 1u64", "at + 18446744073709551615u64"),
    ] {
        for artifact in artifacts(&text) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            assert!(
                jit.descriptor()
                    .metadata()
                    .numeric_generators
                    .regions
                    .iter()
                    .all(|r| r.region.children.iter().all(|c| c.counted.is_none())),
                "unproved current source cycle must retain ordinary lowering"
            );
        }
    }
}
#[test]
fn numeric_generator_counted_cycles_cover_actual_enclosing_optimization_roots() {
    for artifact in artifacts(include_str!(
        "../../../../../tests/fixtures/polybench/deriche.mec"
    )) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let m = jit.descriptor().metadata();
        assert_eq!(m.numeric_generators.regions.len(), 2);
        for r in &m.numeric_generators.regions {
            assert_eq!(r.region.children.len(), 2);
            for (ordinal, child) in r.region.children.iter().enumerate() {
                let cycle = child
                    .counted
                    .as_ref()
                    .expect("source-proved actual enclosing child");
                assert_eq!(cycle.count, 64);
                assert_eq!(cycle.traversals, 66);
                assert_eq!(cycle.bounds.len(), [3, 2][ordinal]);
            }
        }
    }
}
#[test]
fn numeric_generator_counted_cycles_preserve_bits_first_errors_caps_and_restored_retry() {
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
                OptimizationPass::CountedGeneratorChildren,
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
