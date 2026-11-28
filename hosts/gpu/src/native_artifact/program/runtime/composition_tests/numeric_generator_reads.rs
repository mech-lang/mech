//! Captured-read source proofs and checked execution equivalence.
use super::*;
use crate::native_artifact::{
    codegen::options::OptimizationPass, program::codegen::numeric_generator::reads,
};
use mech_core::snapshot::F64Bits;
fn source() -> String {
    super::numeric_generators::source("4u64").replace("]'\n(answer,image)", "]\n(answer,image)")
}
fn duplicate() -> String {
    source().replace(
        ":Walk(next,at + 1u64,value)",
        ":Walk(next,at + 1u64,source[at])",
    )
}
fn early() -> String {
    source().replace("a * source[at] + prior", "a * prior + source[at]")
}
fn rectangle() -> String {
    duplicate()
        .replace("#Scan(source<[f64]:3,1>", "#Scan(source<[f64]:2,3>")
        .replace(
            "#Scan([image[row,column] | column <- 1u64..=3u64]',",
            "#Scan(image,",
        )
        .replace("source[at]", "source[2u64,at]")
}
fn alias() -> String {
    duplicate().replace(
        ":Walk([0.0 | j <- 1u64..=3u64]',1u64,0.0)",
        ":Walk(source,1u64,0.0)",
    )
}
fn finishes(counts: &observe::Counts) -> u64 {
    counts
        .helpers
        .iter()
        .filter(|((_, op), _)| *op == GlobalHelper::NumericGeneratorFinish.raw())
        .map(|(_, n)| n)
        .sum()
}
fn descriptions(jit: &JitProgramArtifact) -> Vec<(u32, Vec<Vec<usize>>)> {
    let m = jit.descriptor().metadata();
    m.numeric_generators
        .regions
        .iter()
        .flat_map(|r| reads::derive(&m.plan, &r.region, &r.banks, &m.closed_tails).descriptions())
        .collect()
}
#[test]
fn numeric_generator_captured_read_packs_derive_current_immutable_linear_cell_and_alias_sources() {
    for (text, uses) in [
        (duplicate(), 2),
        (early(), 1),
        (rectangle(), 2),
        (alias(), 2),
    ] {
        for artifact in artifacts(&text) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            assert_eq!(
                jit.descriptor().metadata().numeric_generators.regions.len(),
                1
            );
            let d = descriptions(&jit);
            assert_eq!(d.len(), 1, "{d:?}");
            assert_eq!(d[0].1.len(), 1);
            assert_eq!(d[0].1[0].len(), uses);
            assert!(
                d[0].0 < (d[0].1[0][0] as u32),
                "read moves only within its current source visit"
            );
        }
    }
}
#[test]
fn numeric_generator_captured_read_packs_decline_changed_selectors_mutable_reads_and_branch_crossing()
 {
    for text in [
        source().replace(
            ":Walk(next,at + 1u64,value)",
            ":Walk(next,at + 1u64,next[at])",
        ),
        duplicate().replace("source[at]", "source[at + 1u64]"),
        source().replace(
            "next[at] = value",
            "next[at] = value\n        chosen := ((at < 2u64)? | true => source[at] | false => source[at])",
        ).replace(":Walk(next,at + 1u64,value)", ":Walk(next,at + 1u64,chosen)"),
    ] {
        for artifact in artifacts(&text) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            assert!(descriptions(&jit).is_empty(), "{:?}", descriptions(&jit));
        }
    }
}
#[test]
fn numeric_generator_captured_read_packs_require_disjoint_current_bank_provenance_and_cover_active_roots()
 {
    for artifact in artifacts(&duplicate()) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let m = jit.descriptor().metadata();
        let r = &m.numeric_generators.regions[0];
        let mut unknown = r.banks.clone();
        unknown.values.clear();
        unknown.inputs.clear();
        assert!(
            reads::derive(&m.plan, &r.region, &unknown, &m.closed_tails)
                .descriptions()
                .is_empty()
        );
        let child = &r.region.children[0];
        let proof = m.closed_tails.regions[child.region]
            .numeric
            .as_ref()
            .unwrap();
        let value=proof.arrays.iter().find_map(|a|match a.storage{crate::native_artifact::program::prepare::readonly_numeric::ArrayStorage::Capture{value}if a.immutable_capture()=>Some(value),_=>None}).unwrap();
        let mut overlap = r.banks.clone();
        let captured = overlap.values[&value];
        for (owner, _, bank) in &mut overlap.children {
            if *owner == child.region {
                *bank = captured;
            }
        }
        assert!(
            reads::derive(&m.plan, &r.region, &overlap, &m.closed_tails)
                .descriptions()
                .is_empty()
        );
    }
    for artifact in artifacts(include_str!(
        "../../../../../tests/fixtures/polybench/deriche.mec"
    )) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let d = descriptions(&jit);
        assert_eq!(d.len(), 4, "{d:?}");
        assert_eq!(d.iter().map(|(_, ls)| ls.len()).sum::<usize>(), 4);
        assert_eq!(
            d.iter()
                .flat_map(|(_, ls)| ls)
                .map(|uses| uses.len())
                .sum::<usize>(),
            6
        );
        eprintln!("actual enclosing captured-read packs: {d:?}");
    }
}
#[test]
fn numeric_generator_captured_read_packs_preserve_bits_first_errors_caps_and_restored_retry() {
    for (late, text) in [
        (false, duplicate()),
        (false, early()),
        (false, rectangle()),
        (false, alias()),
        (true, duplicate().replace("source[at]", "source[at + 1u64]")),
        (
            true,
            rectangle().replace("at + 1u64,source[2u64,at]", "at + 1u64,source[3u64,at]"),
        ),
    ] {
        for artifact in artifacts(&text) {
            let catalog = mech_stdlib::source_catalog();
            let fast = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let old = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::GeneratorCapturedReads,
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
