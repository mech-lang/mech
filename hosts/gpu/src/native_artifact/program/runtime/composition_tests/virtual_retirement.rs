//! Native segment temporaries have no physical owners until an actual export.
use super::*;
use std::collections::BTreeSet;

#[test]
fn private_segment_temporaries_keep_prices_publication_errors_and_retry_without_retirement() {
    let mut physical = 0;
    let mut omitted = 0;
    for artifact in artifacts(multiple_children::SOURCE) {
        let mode = NativeProgramLimitMode::NoLimits;
        let jit = JitProgramArtifact::compile_with_limits(
            &artifact,
            &mech_stdlib::source_catalog(),
            mode.compilation(),
        )
        .unwrap();
        let candidates = jit
            .descriptor()
            .metadata()
            .compositions
            .parents
            .iter()
            .flat_map(|parent| &parent.segments)
            .filter(|segment| segment.numeric.is_some())
            .flat_map(|segment| {
                let frames = segment.frame_plan.as_ref().unwrap();
                frames
                    .retirements
                    .iter()
                    .flat_map(|(site, values)| {
                        values.iter().filter_map(|&value| {
                            let private_frame =
                                frames.frames.iter().any(|frame| frame.value == value)
                                    && !frames.inputs.contains(&value);
                            let private_alias = frames
                                .aliases
                                .iter()
                                .any(|alias| alias.value.get() == value);
                            (private_frame || private_alias).then_some((*site, value))
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<BTreeSet<_>>();
        assert!(
            !candidates.is_empty(),
            "the source must contain real private retirement candidates"
        );
        for restored in [false, true] {
            let memory = mode.memory_budget();
            let mut published = vec![None; artifact.outputs().len()];
            let mut successes = 0;
            for allowed in [true, false, true] {
                let args = inputs(
                    &artifact,
                    &[
                        ("words", Data::Matrix(vec![Data::U64(7)].into())),
                        ("steps", Data::U64(3)),
                        ("flag", Data::Bool(false)),
                        ("first-allowed", Data::Bool(true)),
                        ("second-allowed", Data::Bool(allowed)),
                        ("divisor", Data::U64(1)),
                    ],
                    &memory,
                );
                let before = contents(&args);
                let aliases = args.clone();
                let prior = published.clone();
                let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
                let (result, counts) = observe::with_work_trace(|| if restored {
                    observe::run_restored(&jit, &args, &mut published, mode.execution(), &memory)
                } else {
                    observe::run(&jit, &args, &mut published, mode.execution(), &memory)
                });
                assert!(counts.selected > 0);
                if allowed {
                    let report = result.unwrap();
                    let layout = (
                        Value::canonical_owner_allocation_bytes(),
                        Value::memory_budget_claim_metadata_bytes(),
                    );
                    let expected = if layout == (400, 216) {
                        // Separate invocation setup, selected callbacks and
                        // completion. A retained output changes setup only.
                        let debits = &counts.callback_work;
                        let setup = [761_934, 778_330][successes];
                        assert_eq!(debits.first().unwrap().2, setup);
                        assert!(debits.windows(2).all(|w| w[0].3 == w[1].2));
                        let callbacks = debits.iter().map(|&(_, _, before, after)| after - before)
                            .sum::<u64>();
                        assert_eq!(callbacks, 3_921_186_804);
                        let completion = 48;
                        assert_eq!(debits.last().unwrap().3 + completion, report.work);
                        setup + callbacks + completion
                    } else {
                        owner_layout_work(
                            [197_475_444, 197_491_776][successes],
                            [197_462_004, 197_478_272][successes],
                        )
                    };
                    assert_eq!(report.work, expected);
                    if successes > 0 && layout == (400, 216) {
                        // Check the receipt against the independent execution
                        // limit, with a live old owner on both attempts.
                        let run = if restored { observe::run_restored } else { observe::run };
                        let old = published.clone();
                        let held = (memory.used_bytes(), memory.retained_nodes());
                        let mut low = mode.execution();
                        low.execution.max_work = expected - 1;
                        // The final pack's speculative admission can decline
                        // to a cheaper ordinary path. Pin its independent cost.
                        let mut fallback = published.clone();
                        let receipt = run(&jit, &args, &mut fallback, low, &memory).0.unwrap();
                        assert_eq!(receipt.work, 197_526_634);
                        assert_eq!(fallback.last().unwrap().as_ref().unwrap().canonical_data_draft().unwrap(),
                            old.last().unwrap().as_ref().unwrap().canonical_data_draft().unwrap());
                        drop(fallback);
                        let mut low = mode.execution();
                        low.execution.max_work = receipt.work - 1;
                        let error = run(&jit, &args, &mut published, low, &memory).0.unwrap_err();
                        assert!(format!("{error:?}").contains("Work"), "{error:?}");
                        super::read_packs::unchanged_publication(&published, &old);
                        assert_eq!(held, (memory.used_bytes(), memory.retained_nodes()));
                        let mut exact = mode.execution();
                        exact.execution.max_work = receipt.work;
                        let retry = run(&jit, &args, &mut published, exact, &memory).0.unwrap();
                        assert_eq!(retry.work, receipt.work);
                    }
                    successes += 1;
                    assert_eq!(
                        published
                            .last()
                            .unwrap()
                            .as_ref()
                            .unwrap()
                            .canonical_data_draft()
                            .unwrap(),
                        Data::Tuple(
                            vec![Data::Matrix(vec![Data::U64(34)].into()), Data::Bool(true)].into()
                        )
                    );
                    physical += counts
                        .segment_retirements
                        .iter()
                        .filter(|(key, _)| candidates.contains(key))
                        .map(|(_, &count)| count)
                        .sum::<u64>();
                    omitted += counts.virtual_retirements.values().sum::<u64>();
                    println!(
                        "virtual-retirement-work={} physical={physical} omitted={omitted}",
                        report.work
                    );
                } else {
                    assert!(format!("{:?}", result.unwrap_err()).contains("Integrity"));
                    assert!(published.iter().zip(&prior).all(|(now, old)| {
                        now.as_ref()
                            .unwrap()
                            .shares_frozen_storage(old.as_ref().unwrap())
                    }));
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        retained
                    );
                }
                assert_eq!(contents(&args), before);
                assert_eq!(contents(&aliases), before);
                drop((args, aliases, prior));
            }
            drop(published);
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
    assert_eq!(
        physical, 0,
        "private word/buffer bindings must not incur physical retirement"
    );
    assert!(
        omitted > 0,
        "the witness must actually reach the prepared virtual cleanup"
    );
}

#[test]
fn private_segment_cleanup_keeps_finite_denial_prefixes_and_retry() {
    resources::finite_boundaries(multiple_children::SOURCE, |artifact, memory| {
        inputs(
            artifact,
            &[
                ("words", Data::Matrix(vec![Data::U64(7)].into())),
                ("steps", Data::U64(3)),
                ("flag", Data::Bool(false)),
                ("first-allowed", Data::Bool(true)),
                ("second-allowed", Data::Bool(true)),
                ("divisor", Data::U64(1)),
            ],
            memory,
        )
    });
}

#[test]
fn private_segment_cleanup_is_rederived_and_cannot_be_supplied_as_image_authority() {
    for artifact in artifacts(multiple_children::SOURCE) {
        let jit = JitProgramArtifact::compile_with_limits(
            &artifact,
            &mech_stdlib::source_catalog(),
            NativeProgramLimitMode::NoLimits.compilation(),
        )
        .unwrap();
        let image: serde_json::Value =
            serde_json::from_slice(&jit.descriptor().encode_build_owned_image().unwrap()).unwrap();
        assert!(
            image["descriptor"].get("compositions").is_none(),
            "physical cleanup is a derived cache, not wire authority"
        );
        let mut recipe = serde_json::to_value(&jit.descriptor().metadata().compositions).unwrap();
        let mut changed = false;
        for parent in recipe["parents"].as_array_mut().unwrap() {
            for segment in parent["segments"].as_array_mut().unwrap() {
                if let Some(groups) = segment
                    .pointer_mut("/numeric/retirement_effects")
                    .and_then(|groups| groups.as_array_mut())
                {
                    for group in groups {
                        let Some(steps) = group.as_array_mut() else {
                            continue;
                        };
                        for step in steps {
                            if step.get("Pay").is_some() {
                                *step = serde_json::json!({"Pay":0});
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
        assert!(changed, "the witness must have actual virtual cleanup");
        let mut bad = image;
        bad["descriptor"]["compositions"] = recipe;
        assert!(super::super::tests::rejects_malformed_helper_image(
            &serde_json::to_vec(&bad).unwrap()
        ));
    }
}
