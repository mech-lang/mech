use super::*;

fn load(source: &str, decoded: bool) -> crate::MechRuntime {
    let mut loaded = runtime();
    loaded
        .load_interactive_source_program(source, crate::ResidentDurabilityPolicy::Retained)
        .unwrap();
    if !decoded {
        return loaded;
    }
    let ActiveProgramExecution::ResidentPure(execution) = &loaded.active_program else {
        panic!("projection fixture must remain a pure resident program")
    };
    let artifact = decode_program_artifact_bytecode_v1(
        &encode_program_artifact_bytecode_v1(&execution.artifact).unwrap(),
    )
    .unwrap();
    let mut loaded = runtime();
    loaded
        .load_compiled_program(artifact, crate::ResidentDurabilityPolicy::Retained)
        .unwrap();
    loaded
}

#[test]
fn compatible_replacement_refreshes_new_control_outputs_without_advancing_state() {
    let source = "~state := 1.0\nstate = state + 1.0\nstate\n";
    for decoded in [false, true] {
        for (projection, expected) in [
            (
                "extra := (state ? | 0.0 => 0.0 | * => state + 10.0)\nextra\n",
                vec![14.0],
            ),
            (
                "extra := [state + item | item <- [1.0 2.0]]\nextra\n",
                vec![5.0, 6.0],
            ),
            (
                "increment(value<f64>) => <f64> := value + 1.0\nextra := state |2> increment\nextra\n",
                vec![6.0],
            ),
            (
                "increment(value<f64>) => <f64> := value + 1.0\nextra := state |[2]> increment\nextra\n",
                vec![6.0],
            ),
        ] {
            let mut previous = load(source, decoded);
            previous.step_active_program().unwrap();
            previous.step_active_program().unwrap();
            assert_eq!(
                canonical_f64(previous.root_symbol_value("state").unwrap().value()),
                4.0
            );
            let mut candidate = load(&format!("{source}{projection}"), decoded);
            let ActiveProgramExecution::ResidentPure(execution) = &candidate.active_program else {
                unreachable!()
            };
            let candidate_epoch = execution.instance.published_epoch();
            candidate
                .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
                .unwrap();
            let ActiveProgramExecution::ResidentPure(execution) = &candidate.active_program else {
                unreachable!()
            };
            assert_eq!(execution.instance.published_epoch(), candidate_epoch);
            assert_eq!(
                canonical_f64(candidate.root_symbol_value("state").unwrap().value()),
                4.0
            );
            let output = candidate.root_symbol_value("extra").unwrap();
            let actual = match output.value().data() {
                ValueData::F64(_) => vec![canonical_f64(output.value())],
                ValueData::Matrix(_) => canonical_f64_matrix(output.value()),
                other => panic!("unexpected projection {other:?}"),
            };
            assert_eq!(actual, expected, "decoded={decoded}: {projection}");
            assert_eq!(candidate.program_output_value().unwrap().unwrap(), output);
            candidate.step_active_program().unwrap();
            assert_eq!(
                canonical_f64(candidate.root_symbol_value("state").unwrap().value()),
                5.0
            );
        }
    }
}

#[test]
fn replacement_keeps_ordered_candidate_projections_of_explicitly_mutated_state() {
    let source = "~counter := 0.0\ncounter += 1.0\n~steady := 5.0\nsteady += 1.0\ndisplay := counter + 10.0\ndisplay\n";
    for decoded in [false, true] {
        let mut previous = load(source, decoded);
        previous.step_active_program().unwrap();
        previous.step_active_program().unwrap();
        assert_eq!(
            canonical_f64(previous.root_symbol_value("display").unwrap().value()),
            13.0
        );
        let mut candidate = load(
            &format!(
                "{source}counter += 1.0\nextra := steady + 100.0\nsafe! := display < 12.0\nextra\n"
            ),
            decoded,
        );
        let epoch = resident_parts(&candidate).1.published_epoch();
        candidate
            .preserve_compatible_resident_state_from(
                &previous,
                &BTreeSet::from(["counter".to_owned()]),
            )
            .unwrap();
        assert_eq!(resident_parts(&candidate).1.published_epoch(), epoch);
        for (name, expected) in [
            ("counter", 2.0),
            ("display", 11.0),
            ("steady", 8.0),
            ("extra", 108.0),
        ] {
            assert_eq!(
                canonical_f64(candidate.root_symbol_value(name).unwrap().value()),
                expected,
                "decoded={decoded}, projection={name}",
            );
        }
        assert_eq!(
            canonical_f64(previous.root_symbol_value("counter").unwrap().value()),
            3.0
        );
        assert_eq!(
            canonical_f64(previous.root_symbol_value("display").unwrap().value()),
            13.0
        );
    }
}

#[test]
fn replacement_refreshes_outputs_combining_reset_and_migrated_state() {
    let source = "~counter := 0.0\ncounter += 1.0\n~steady := 5.0\nsteady += 1.0\nmixed := counter + steady\nmixed\n";
    for decoded in [false, true] {
        for later_mutation in ["", "counter += 1.0\n"] {
            let mut previous = load(source, decoded);
            previous.step_active_program().unwrap();
            previous.step_active_program().unwrap();
            assert_eq!(
                canonical_f64(previous.root_symbol_value("mixed").unwrap().value()),
                11.0
            );
            let mut candidate = load(&format!("{source}{later_mutation}"), decoded);
            let epoch = resident_parts(&candidate).1.published_epoch();
            candidate
                .preserve_compatible_resident_state_from(
                    &previous,
                    &BTreeSet::from(["counter".to_owned()]),
                )
                .unwrap();
            for (name, expected) in [
                ("counter", if later_mutation.is_empty() { 1.0 } else { 2.0 }),
                ("steady", 8.0),
                ("mixed", 9.0),
            ] {
                assert_eq!(
                    canonical_f64(candidate.root_symbol_value(name).unwrap().value()),
                    expected,
                    "decoded={decoded}, later_mutation={later_mutation:?}, projection={name}",
                );
            }
            assert_eq!(resident_parts(&candidate).1.published_epoch(), epoch);
            assert_eq!(
                canonical_f64(previous.root_symbol_value("mixed").unwrap().value()),
                11.0
            );
            candidate.step_active_program().unwrap();
            for (name, expected) in [
                ("counter", if later_mutation.is_empty() { 2.0 } else { 4.0 }),
                ("steady", 9.0),
                (
                    "mixed",
                    if later_mutation.is_empty() {
                        11.0
                    } else {
                        12.0
                    },
                ),
            ] {
                assert_eq!(
                    canonical_f64(candidate.root_symbol_value(name).unwrap().value()),
                    expected,
                    "next turn: decoded={decoded}, later_mutation={later_mutation:?}, projection={name}",
                );
            }
        }
    }
}

#[test]
fn replacement_orders_new_candidate_owned_state_and_raw_state_constraints() {
    let retained = "~steady := 5.0\nsteady += 1.0\nsteady\n";
    for decoded in [false, true] {
        for initial_constraint in ["", "initial! := counter == 0.0\n"] {
            let mut previous = load(retained, decoded);
            previous.step_active_program().unwrap();
            previous.step_active_program().unwrap();
            let mut candidate = load(
                &format!(
                    "{retained}~counter := 0.0\n{initial_constraint}counter += 1.0\nmixed := counter + steady\ncounter += 1.0\nmixed\n"
                ),
                decoded,
            );
            let epoch = resident_parts(&candidate).1.published_epoch();
            candidate
                .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
                .unwrap();
            for (name, expected) in [("counter", 2.0), ("steady", 8.0), ("mixed", 9.0)] {
                assert_eq!(
                    canonical_f64(candidate.root_symbol_value(name).unwrap().value()),
                    expected,
                    "decoded={decoded}, initial_constraint={initial_constraint:?}, name={name}",
                );
            }
            assert_eq!(resident_parts(&candidate).1.published_epoch(), epoch);
            if initial_constraint.is_empty() {
                candidate.step_active_program().unwrap();
                for (name, expected) in [("counter", 4.0), ("steady", 9.0), ("mixed", 12.0)] {
                    assert_eq!(
                        canonical_f64(candidate.root_symbol_value(name).unwrap().value()),
                        expected,
                    );
                }
            } else {
                let hash = resident_parts(&candidate).1.published_state_hash();
                let error = candidate.step_active_program().unwrap_err();
                assert!(error.display_message().contains("Integrity"), "{error:?}");
                assert_eq!(resident_parts(&candidate).1.published_state_hash(), hash);
                assert_eq!(resident_parts(&candidate).1.published_epoch(), epoch);
            }
            assert_eq!(
                canonical_f64(previous.root_symbol_value("steady").unwrap().value()),
                8.0
            );
        }
    }
}

#[test]
fn replacement_checks_mixed_reset_and_migrated_projections_before_acceptance() {
    let source = "~counter := 0.0\ncounter += 1.0\n~steady := 5.0\nsteady += 1.0\nmixed := counter + steady\nmixed\n";
    for decoded in [false, true] {
        let mut previous = load(source, decoded);
        previous.step_active_program().unwrap();
        previous.step_active_program().unwrap();
        let mut candidate = load(
            &format!("{source}safe! := mixed < 8.0\ncounter += 1.0\nmixed\n"),
            decoded,
        );
        let error = candidate
            .preserve_compatible_resident_state_from(
                &previous,
                &BTreeSet::from(["counter".to_owned()]),
            )
            .expect_err("the candidate's initializer result7 cannot validate migrated result9");
        assert!(error.display_message().contains("Integrity"), "{error:?}");
        assert_eq!(
            canonical_f64(previous.root_symbol_value("mixed").unwrap().value()),
            11.0
        );
        previous.step_active_program().unwrap();
        assert_eq!(
            canonical_f64(previous.root_symbol_value("mixed").unwrap().value()),
            13.0
        );
    }
}

#[test]
fn replacement_keeps_hidden_invariant_order_around_an_explicit_state_edit() {
    for decoded in [false, true] {
        for retained_state in [false, true] {
            let steady = if retained_state {
                "~steady := 5.0\nsteady += 1.0\n"
            } else {
                "steady := 0.0\n"
            };
            let mut previous = load(
                &format!("~counter := 0.0\ncounter += 1.0\n{steady}counter\n"),
                decoded,
            );
            previous.step_active_program().unwrap();
            previous.step_active_program().unwrap();
            let mut candidate = load(
                &format!(
                    "~counter := 0.0\ncounter += 1.0\n{steady}safe! := counter + steady < 10.0\ncounter += 1.0\ncounter\n"
                ),
                decoded,
            );
            candidate
                .preserve_compatible_resident_state_from(
                    &previous,
                    &BTreeSet::from(["counter".to_owned()]),
                )
                .unwrap();
            assert_eq!(
                canonical_f64(candidate.root_symbol_value("counter").unwrap().value()),
                2.0
            );
            assert_eq!(
                canonical_f64(candidate.root_symbol_value("steady").unwrap().value()),
                if retained_state { 8.0 } else { 0.0 }
            );
            assert_eq!(
                canonical_f64(previous.root_symbol_value("counter").unwrap().value()),
                3.0
            );
        }
    }
}

#[test]
fn compatible_replacement_reuses_published_fsm_projection_without_resuming_it() {
    use mech_syntax::document::{DocumentId, ParseConfig, Revision, TextSnapshot};

    let source = r#"
@fast := test://clock/fast{:read(delta-seconds)}
fast := @fast/delta-seconds
~state := 1.0
#Deferred(value<f64>) => <f64>
  | :Start(value<f64>)
  | :Done(value<f64>).
#Deferred(value) -> :Start(value)
  :Start(value) ~> :Done(value)
  :Done(value) => value.
deferred := #Deferred(fast)
state
"#;
    // These are revisions of one document, not independently owned nominal
    // declarations. Preserve the same origin exactly as an interactive host.
    let origin = crate::SourceDocument::new_standalone_origin();
    let load = |source: &str, decoded: bool, origin: &mech_core::CanonicalNominalPath| {
        let (mut loaded, reads) = independent_external_runtime_with_source("true\n");
        loaded.unload_active_program().unwrap();
        let document = crate::SourceDocument::parse(
            TextSnapshot::new(DocumentId(0x901), Revision(1), source).unwrap(),
            ParseConfig::default(),
        )
        .with_nominal_origin(origin.clone());
        loaded
            .load_interactive_document_program(&document, crate::ResidentDurabilityPolicy::Retained)
            .unwrap();
        if decoded {
            let ActiveProgramExecution::ResidentExternal(execution) = &loaded.active_program else {
                unreachable!()
            };
            let artifact = decode_program_artifact_bytecode_v1(
                &encode_program_artifact_bytecode_v1(&execution.artifact).unwrap(),
            )
            .unwrap();
            loaded.unload_active_program().unwrap();
            loaded
                .load_compiled_program(artifact, crate::ResidentDurabilityPolicy::Retained)
                .unwrap();
        }
        (loaded, reads)
    };
    for decoded in [false, true] {
        let (mut previous, previous_reads) = load(source, decoded, &origin);
        previous
            .ingress()
            .submit(crate::RuntimeHostInput::single(
                RuntimeHostInputSource::new("test://clock/fast", "delta-seconds").unwrap(),
                RuntimeHostInputValue::F64(7.0),
            ))
            .unwrap();
        previous.drain_resident_host_inputs(1).unwrap();
        assert_eq!(
            canonical_f64(previous.root_symbol_value("deferred").unwrap().value()),
            7.0
        );

        let (mut candidate, candidate_reads) = load(
            &format!("{source}extra := deferred + state\nextra\n"),
            decoded,
            &origin,
        );
        let ActiveProgramExecution::ResidentExternal(execution) = &candidate.active_program else {
            unreachable!()
        };
        let epoch = execution.coordinator.instance().published_epoch();
        let ready = execution.coordinator.instance().ready_continuation_count();
        candidate
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap();
        assert_eq!(
            canonical_f64(candidate.root_symbol_value("deferred").unwrap().value()),
            7.0
        );
        assert_eq!(
            canonical_f64(candidate.root_symbol_value("extra").unwrap().value()),
            8.0
        );
        let ActiveProgramExecution::ResidentExternal(execution) = &candidate.active_program else {
            unreachable!()
        };
        assert_eq!(execution.coordinator.instance().published_epoch(), epoch);
        assert_eq!(
            execution.coordinator.instance().ready_continuation_count(),
            ready
        );
        assert_eq!(previous_reads.load(Ordering::SeqCst), 0);
        assert_eq!(candidate_reads.load(Ordering::SeqCst), 0);

        let unrelated_origin = crate::SourceDocument::new_standalone_origin();
        let (mut unrelated, unrelated_reads) = load(
            &format!("{source}extra := deferred + state\nextra\n"),
            decoded,
            &unrelated_origin,
        );
        unrelated
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap();
        assert!(unrelated.root_symbol_value("deferred").is_err());
        assert!(unrelated.root_symbol_value("extra").is_err());
        assert_eq!(unrelated_reads.load(Ordering::SeqCst), 0);
    }
}

#[test]
fn anonymous_state_migration_preserves_exact_identity_without_guessing_across_revisions() {
    let source =
        "~left := 1.0\n~right := 1.0\nleft = left + 1.0\nright = right + 1.0\nleft + right\n";
    for decoded in [false, true] {
        let configure = |source: &str| {
            let mut loaded = runtime();
            loaded
                .load_source_program(source, crate::ResidentDurabilityPolicy::Retained)
                .unwrap();
            if decoded {
                let bytes = encode_program_artifact_bytecode_v1(resident_parts(&loaded).0).unwrap();
                loaded.unload_active_program().unwrap();
                loaded
                    .load_bytecode_program(&bytes, crate::ResidentDurabilityPolicy::Retained)
                    .unwrap();
            }
            loaded
        };
        let mut previous = configure(source);
        previous.step_active_program().unwrap();
        previous.step_active_program().unwrap();
        assert_eq!(
            canonical_f64(previous.program_output_value().unwrap().unwrap().value()),
            8.0
        );
        let mut unchanged = configure(source);
        assert_eq!(
            resident_parts(&unchanged).0.revision(),
            resident_parts(&previous).0.revision()
        );
        unchanged
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap();
        assert_eq!(
            canonical_f64(unchanged.program_output_value().unwrap().unwrap().value()),
            8.0
        );
        unchanged.step_active_program().unwrap();
        assert_eq!(
            canonical_f64(unchanged.program_output_value().unwrap().unwrap().value()),
            10.0,
            "retained cells, not only a cached output, must migrate"
        );
        let mut candidate = configure(&format!("{source}safe! := left + right < 5.0\n"));
        assert_ne!(
            resident_parts(&candidate).0.revision(),
            resident_parts(&previous).0.revision()
        );
        candidate
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap();
        assert_eq!(
            canonical_f64(candidate.program_output_value().unwrap().unwrap().value()),
            4.0
        );
        assert_eq!(
            canonical_f64(previous.program_output_value().unwrap().unwrap().value()),
            8.0
        );
    }
}

#[test]
fn anonymous_state_migration_rejects_asymmetric_ambiguity_in_every_declaration_order() {
    fn configure(source: &str, decoded: bool) -> crate::MechRuntime {
        let mut loaded = runtime();
        loaded
            .load_source_program(source, crate::ResidentDurabilityPolicy::Retained)
            .unwrap();
        if decoded {
            let bytes = encode_program_artifact_bytecode_v1(resident_parts(&loaded).0).unwrap();
            loaded.unload_active_program().unwrap();
            loaded
                .load_bytecode_program(&bytes, crate::ResidentDurabilityPolicy::Retained)
                .unwrap();
        }
        loaded
    }
    fn states(runtime: &crate::MechRuntime) -> Vec<f64> {
        let (artifact, instance) = resident_parts(runtime);
        artifact
            .slots()
            .iter()
            .filter(|slot| slot.role == SlotRole::State)
            .map(|slot| {
                let ResidentValueBorrow::F64 { values, .. } =
                    instance.state_borrow(slot.slot).unwrap()
                else {
                    panic!("anonymous fixture must retain scalar F64 state")
                };
                assert_eq!(values.len(), 1);
                values[0]
            })
            .collect()
    }
    let single = "~kept := 1.0\nkept = kept + 1.0\nkept\n";
    for decoded in [false, true] {
        for declarations in [
            "~fresh := 1.0\n~kept := 1.0\n",
            "~kept := 1.0\n~fresh := 1.0\n",
        ] {
            for assignments in [
                "fresh = fresh + 1.0\nkept = kept + 1.0\n",
                "kept = kept + 1.0\nfresh = fresh + 1.0\n",
            ] {
                let pair = format!("{declarations}{assignments}kept - fresh\n");
                for (old, new, old_count, new_count) in
                    [(single, pair.as_str(), 1, 2), (pair.as_str(), single, 2, 1)]
                {
                    let mut previous = configure(old, decoded);
                    previous.step_active_program().unwrap();
                    previous.step_active_program().unwrap();
                    assert_eq!(states(&previous), vec![4.0; old_count]);
                    let old_epoch = resident_parts(&previous).1.published_epoch();
                    let old_hash = resident_parts(&previous).1.published_state_hash();
                    let mut candidate = configure(new, decoded);
                    assert_eq!(states(&candidate), vec![2.0; new_count]);
                    let candidate_epoch = resident_parts(&candidate).1.published_epoch();
                    candidate
                        .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
                        .unwrap();
                    assert_eq!(states(&candidate), vec![2.0; new_count]);
                    assert_eq!(
                        canonical_f64(candidate.program_output_value().unwrap().unwrap().value()),
                        if new_count == 1 { 2.0 } else { 0.0 },
                    );
                    assert_eq!(
                        resident_parts(&candidate).1.published_epoch(),
                        candidate_epoch
                    );
                    candidate.step_active_program().unwrap();
                    assert_eq!(states(&candidate), vec![3.0; new_count]);
                    assert_eq!(
                        canonical_f64(candidate.program_output_value().unwrap().unwrap().value()),
                        if new_count == 1 { 3.0 } else { 0.0 },
                    );
                    assert_eq!(states(&previous), vec![4.0; old_count]);
                    assert_eq!(resident_parts(&previous).1.published_epoch(), old_epoch);
                    assert_eq!(resident_parts(&previous).1.published_state_hash(), old_hash);
                }
            }
        }
        // A unique anonymous writer is still a legitimate migration, even
        // across revisions and lexical spelling changes in noninteractive input.
        let mut previous = configure(single, decoded);
        previous.step_active_program().unwrap();
        let mut unique = configure("~other := 1.0\nother = other + 1.0\nother\n", decoded);
        unique
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap();
        assert_eq!(states(&unique), [3.0]);
        unique.step_active_program().unwrap();
        assert_eq!(states(&unique), [4.0]);
    }
}

#[test]
fn replacement_rejects_a_suspended_frame_and_leaves_the_old_runtime_resumable() {
    let source = "#Deferred() => <u64>\n  | :Start\n  | :Done.\n#Deferred() -> :Start\n  :Start ~> :Done\n  :Done => 42u64.\n#Deferred()\n";
    for decoded in [false, true] {
        let mut previous = load(source, decoded);
        let artifact = resident_parts(&previous).0.clone();
        let mut suspended = mech_engine::resident::activate(
            mech_core::ReactiveInstanceId::new(0x903, 0),
            &artifact,
            &mech_stdlib::source_catalog(),
            &mech_engine::resident::ActivationFacts::default(),
        )
        .unwrap();
        suspended.turn(&[]).unwrap();
        assert!(suspended.has_suspended_continuation());
        let wakeup = suspended.continuation_wakeup().unwrap();
        let epoch = suspended.published_epoch();
        let ActiveProgramExecution::ResidentPure(execution) = &mut previous.active_program else {
            unreachable!()
        };
        execution.instance = suspended;
        let mut candidate = load(source, decoded);
        let candidate_hash = resident_parts(&candidate).1.published_state_hash();
        let error = candidate
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap_err();
        assert!(
            error
                .display_message()
                .contains("SuspendedContinuationMigration"),
            "{error:?}"
        );
        assert_eq!(
            resident_parts(&candidate).1.published_state_hash(),
            candidate_hash
        );
        assert_eq!(resident_parts(&previous).1.published_epoch(), epoch);
        assert!(
            resident_parts(&previous)
                .1
                .accepts_continuation_wakeup(wakeup)
        );
        previous.step_active_program().unwrap();
        assert!(!resident_parts(&previous).1.has_suspended_continuation());
        assert_eq!(
            previous
                .program_output_value()
                .unwrap()
                .unwrap()
                .value()
                .canonical_data_draft()
                .unwrap(),
            ValueDataDraft::U64(42)
        );
        candidate
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap();
    }
}

#[test]
fn replacement_refreshes_renamed_outputs_without_any_state_mapping() {
    let original =
        "@fast := test://clock/fast{:read(delta-seconds)}\nold := @fast/delta-seconds + 1.0\nold\n";
    let replacement = "@fast := test://clock/fast{:read(delta-seconds)}\nnew := @fast/delta-seconds + 10.0\nnew\n";
    for decoded in [false, true] {
        let configure = |source| {
            let (mut loaded, reads) = independent_external_runtime_with_source(source);
            if decoded {
                let (artifact, _) = resident_parts(&loaded);
                let bytes = encode_program_artifact_bytecode_v1(artifact).unwrap();
                loaded.unload_active_program().unwrap();
                loaded
                    .load_bytecode_program(&bytes, crate::ResidentDurabilityPolicy::Retained)
                    .unwrap();
            }
            (loaded, reads)
        };
        let (mut previous, previous_reads) = configure(original);
        previous
            .ingress()
            .submit(crate::RuntimeHostInput::single(
                RuntimeHostInputSource::new("test://clock/fast", "delta-seconds").unwrap(),
                RuntimeHostInputValue::F64(7.0),
            ))
            .unwrap();
        previous.drain_resident_host_inputs(1).unwrap();
        assert_eq!(
            canonical_f64(previous.root_symbol_value("old").unwrap().value()),
            8.0
        );
        let (mut candidate, candidate_reads) = configure(replacement);
        let (artifact, instance) = resident_parts(&candidate);
        assert!(
            artifact
                .slots()
                .iter()
                .all(|slot| slot.role != SlotRole::State)
        );
        let named = artifact
            .interactive_symbol_bindings()
            .map(|binding| binding.lexical_name.as_str())
            .filter(|name| *name != "ans")
            .collect::<Vec<_>>();
        assert_eq!(named, ["new"]);
        let epoch = instance.published_epoch();
        candidate
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap();
        assert_eq!(
            canonical_f64(candidate.root_symbol_value("new").unwrap().value()),
            17.0
        );
        assert_eq!(resident_parts(&candidate).1.published_epoch(), epoch);
        assert_eq!(previous_reads.load(Ordering::SeqCst), 0);
        assert_eq!(candidate_reads.load(Ordering::SeqCst), 0);
    }
}

#[test]
fn replacement_leaves_new_observation_projections_unavailable_until_a_real_turn() {
    let original = "@fast := test://clock/fast{:read(delta-seconds)}\nfast := @fast/delta-seconds\n~state := 1.0\nstate = state + fast\nanswer := state + fast\nanswer\n";
    let additions = "@slow := test://clock/slow{:read(delta-seconds)}\nslow := @slow/delta-seconds\nnew := (slow ? | 0.0 => 1.0 | * => slow + state)\npositive! := new > 0.0\nindependent := state + 10.0\nindependent\n";
    for decoded in [false, true] {
        let configure = |source| {
            let (mut loaded, reads) = independent_external_runtime_with_source(source);
            if decoded {
                let (artifact, _) = resident_parts(&loaded);
                let bytes = encode_program_artifact_bytecode_v1(artifact).unwrap();
                loaded.unload_active_program().unwrap();
                loaded
                    .load_bytecode_program(&bytes, crate::ResidentDurabilityPolicy::Retained)
                    .unwrap();
            }
            (loaded, reads)
        };
        let (mut previous, previous_reads) = configure(original);
        previous
            .ingress()
            .submit(crate::RuntimeHostInput::single(
                RuntimeHostInputSource::new("test://clock/fast", "delta-seconds").unwrap(),
                RuntimeHostInputValue::F64(2.0),
            ))
            .unwrap();
        previous.drain_resident_host_inputs(1).unwrap();
        let (mut candidate, candidate_reads) = configure(&format!("{original}{additions}"));
        candidate
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap();
        assert_eq!(
            canonical_f64(candidate.root_symbol_value("state").unwrap().value()),
            3.0
        );
        assert_eq!(
            canonical_f64(candidate.root_symbol_value("independent").unwrap().value()),
            13.0
        );
        assert!(candidate.root_symbol_value("slow").is_err());
        assert!(candidate.root_symbol_value("new").is_err());
        assert_eq!(candidate_reads.load(Ordering::SeqCst), 0);
        candidate
            .ingress()
            .submit(crate::RuntimeHostInput::single(
                RuntimeHostInputSource::new("test://clock/slow", "delta-seconds").unwrap(),
                RuntimeHostInputValue::F64(5.0),
            ))
            .unwrap();
        candidate.drain_resident_host_inputs(1).unwrap();
        assert_eq!(
            canonical_f64(candidate.root_symbol_value("new").unwrap().value()),
            10.0
        );
        assert_eq!(
            canonical_f64(candidate.root_symbol_value("state").unwrap().value()),
            5.0
        );
        assert_eq!(previous_reads.load(Ordering::SeqCst), 0);
        assert_eq!(candidate_reads.load(Ordering::SeqCst), 0);
    }
}

#[test]
fn replacement_checks_unpublished_document_invariants_against_migrated_state() {
    let source = "~state := 1.0\nstate = state + 1.0\nstate\n";
    for decoded in [false, true] {
        for extra in ["", "extra := state + 10.0\nextra\n"] {
            let configure = |source: &str| {
                let mut loaded = runtime();
                loaded
                    .load_source_program(source, crate::ResidentDurabilityPolicy::Retained)
                    .unwrap();
                if decoded {
                    let (artifact, _) = resident_parts(&loaded);
                    let bytes = encode_program_artifact_bytecode_v1(artifact).unwrap();
                    loaded.unload_active_program().unwrap();
                    loaded
                        .load_bytecode_program(&bytes, crate::ResidentDurabilityPolicy::Retained)
                        .unwrap();
                }
                loaded
            };
            let mut previous = configure(source);
            previous.step_active_program().unwrap();
            previous.step_active_program().unwrap();
            let before = previous.program_output_value().unwrap().unwrap();
            assert_eq!(canonical_f64(before.value()), 4.0);
            let mut candidate = configure(&format!("{source}valid! := state < 3.0\n{extra}"));
            let error = candidate
                .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
                .expect_err("a predicate true for activation state2 must reject migrated state4");
            assert!(error.display_message().contains("Integrity"), "{error:?}");
            assert_eq!(previous.program_output_value().unwrap().unwrap(), before);
            previous.step_active_program().unwrap();
            assert_eq!(
                canonical_f64(previous.program_output_value().unwrap().unwrap().value()),
                5.0
            );
        }
    }
}

/// Exercise the actual portable graph, including the state declaration,
/// ordinary arithmetic, activation scope and matrix projection.
#[cfg(all(feature = "compiler", not(feature = "no_std")))]
#[test]
fn draft16_tick_updates_derived_outputs_and_migrates_the_state_slot() {
    use crate::ResidentDurabilityPolicy::Retained;
    let build = |multiple: u64, decoded: bool| {
        let source = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../examples/draft16/counter.mec"
        ))
        .replace("2u64", &format!("{multiple}u64"));
        let mut active = runtime();
        active
            .load_interactive_source_program(&source, Retained)
            .unwrap();
        let (artifact, _) = resident_parts(&active);
        assert!(
            artifact
                .slots()
                .iter()
                .any(|slot| slot.role == mech_engine::SlotRole::State)
        );
        assert!(artifact.nodes().len() >= 3);
        assert!(artifact.outputs().len() >= 3);
        if !decoded {
            return active;
        }
        let revision = artifact.revision();
        let bytes = encode_program_artifact_bytecode_v1(artifact).unwrap();
        drop(active);
        let mut active = runtime();
        let info = active.load_bytecode_program(&bytes, Retained).unwrap().info;
        assert_eq!(info.program_revision, Some(revision));
        active
    };
    let check = |active: &crate::MechRuntime, count: u64, multiple: u64| {
        for (name, expected) in [("count", count), ("doubled", count * multiple)] {
            let actual = active
                .root_symbol_value(name)
                .unwrap_or_else(|e| panic!("at count {count}, multiple {multiple}: {e:?}"));
            assert!(
                matches!(actual.value().data(),ValueData::U64(n) if *n == expected),
                "{name}: {actual:?} expected {expected}"
            );
        }
        let row = active.root_symbol_value("row").unwrap();
        let mech_core::ValueData::Matrix(values) = row.value().data() else {
            panic!("missing matrix")
        };
        match values.elements() {
            SequenceView::U64(cells) => assert_eq!(cells, &[count, count * multiple]),
            SequenceView::Values([ValueData::U64(a), ValueData::U64(b)]) => {
                assert_eq!((*a, *b), (count, count * multiple))
            }
            other => panic!("wrong row: {other:?}"),
        }
    };
    for decoded in [false, true] {
        let mut active = build(2, decoded);
        check(&active, 0, 2);
        for n in 1..=2 {
            active.step_active_program().unwrap();
            check(&active, n, 2);
        }
        let ActiveProgramExecution::ResidentPure(execution) = &mut active.active_program else {
            panic!("counter should have a resident state slot")
        };
        execution.instance.execute_then_abort(&[]).unwrap();
        check(&active, 2, 2);
        let mut edited = build(3, decoded);
        edited
            .preserve_compatible_resident_state_from(&active, &BTreeSet::new())
            .unwrap();
        check(&edited, 2, 3);
        edited.step_active_program().unwrap();
        check(&edited, 3, 3);
        check(&active, 2, 2);
    }
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
#[test]
fn annotations_and_options_never_intercept_standard_recurrences() {
    for annotation in ["", "<f64>"] {
        let source = format!("~state{annotation} := 1.0\nstate = state + 1.0\nstate\n");
        for decoded in [false, true] {
            let mut active = load(&source, decoded);
            for expected in [2., 3., 4.] {
                assert_eq!(
                    canonical_f64(active.root_symbol_value("state").unwrap().value()),
                    expected
                );
                active.step_active_program().unwrap();
            }
        }
    }
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
#[test]
fn editing_a_callback_keeps_compatible_choices_without_relabelling_indices() {
    let source = r#"
inc(x<f64>) => <f64> := x + 1.
twice(x<f64>) => <f64> := x * 2.
<+ inc
<+ twice
~slot<f64 => f64> := inc
~value<f64> := 2
~> tick { value = slot(value) }
"#;
    for decoded in [false, true] {
        let mut previous = load(source, decoded);
        previous.select_callback("slot", "main", "twice").unwrap();
        previous.step_active_program().unwrap();
        for (edit, expected) in [
            (source.to_owned(), 8.0),
            (
                source
                    .replace("twice", "triple")
                    .replace("x * 2.", "x * 3."),
                5.0,
            ),
        ] {
            let mut candidate = load(&edit, decoded);
            candidate
                .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
                .unwrap();
            assert_eq!(
                canonical_f64(candidate.root_symbol_value("value").unwrap().value()),
                4.0
            );
            candidate.step_active_program().unwrap();
            assert_eq!(
                canonical_f64(candidate.root_symbol_value("value").unwrap().value()),
                expected
            );
        }
        previous.step_active_program().unwrap();
        assert_eq!(
            canonical_f64(previous.root_symbol_value("value").unwrap().value()),
            8.0
        );
    }
}

#[cfg(all(feature = "full_compiler", not(feature = "no_std")))]
#[test]
fn opaque_results_survive_replacement_and_reject_lost_contracts() {
    use mech_engine::{
        decode_program_artifact_sections, encode_program_artifact_sections,
        resident::ResidentActivationError,
    };
    let source = "<month> ::= <u8:1..=12>\n~m := month(6)\n~> tick { m = month(7) }\nm";
    let read = |runtime: &crate::MechRuntime| {
        let result = runtime.program_output_value().unwrap().unwrap();
        let id = result.opaque_identity().expect("nominal result");
        let (artifact, instance) = resident_parts(runtime);
        assert_eq!(
            artifact.opaque_output_key(artifact.outputs()[0].output),
            Some(id)
        );
        let state = artifact
            .slots()
            .iter()
            .find(|s| s.role == SlotRole::State)
            .unwrap();
        assert_eq!(artifact.state_unit_key(state.slot), Some(id));
        for view in [instance.output_borrow(0), instance.state_borrow(state.slot)] {
            assert!(matches!(view, Some(ResidentValueBorrow::Opaque { key }) if key == id));
        }
        assert!(matches!(
            instance.copied_output(0),
            Err(ResidentActivationError::OpaqueOutput { output: 0 })
        ));
        result
    };
    for decoded in [false, true] {
        let mut previous = load(source, decoded);
        let initial = read(&previous);
        previous.step_active_program().unwrap();
        let committed = read(&previous);
        assert_ne!(committed, initial);
        let mut candidate = load(source, decoded);
        candidate
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap();
        assert_eq!(read(&candidate), committed);

        let changed = source
            .replace("1..=12", "1..=6")
            .replace("month(7)", "month(5)");
        let mut narrower = load(&changed, decoded);
        let reset = read(&narrower);
        assert_ne!(reset.opaque_identity(), committed.opaque_identity());
        narrower
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap();
        assert_eq!(read(&narrower), reset);
        assert_eq!(read(&previous), committed);

        let draft = encode_program_artifact_sections(resident_parts(&previous).0).unwrap();
        let mut outputs: serde_json::Value = serde_json::from_slice(&draft.outputs).unwrap();
        let mut broken = draft.clone();
        for replacement in [serde_json::Value::Null, serde_json::json!(vec![0; 32])] {
            outputs[0]["opaque_kind"] = replacement;
            broken.outputs = serde_json::to_vec(&outputs).unwrap();
            let err = decode_program_artifact_sections(&broken)
                .err()
                .expect("lost output contract");
            assert!(format!("{err:?}").contains("opaque revision"), "{err:?}");
        }
        let mut broken = draft;
        let mut graph: serde_json::Value = serde_json::from_slice(&broken.nodes).unwrap();
        // The trigger reduction also needs a non-erasable graph revision.
        assert_eq!(graph["revision"], 24);
        graph["revision"] = 18.into();
        broken.nodes = serde_json::to_vec(&graph).unwrap();
        let err = decode_program_artifact_sections(&broken)
            .err()
            .expect("old wire revision");
        assert!(format!("{err:?}").contains("graph revision"), "{err:?}");
    }
}

#[cfg(all(feature = "full_compiler", not(feature = "no_std")))]
#[test]
fn replacing_an_interval_witness_validates_the_migrated_value() {
    let source =
        |width| format!("~w<u64> := {width}\n~v<u64:1..=w> := 2\n~> tick {{ v += 1u64 }}\nv");
    let check = |runtime: &crate::MechRuntime, expected| {
        assert!(
            matches!(runtime.root_symbol_value("v").unwrap().value().data(),
                ValueData::U64(value) if *value == expected)
        );
    };
    for decoded in [false, true] {
        let mut previous = load(&source(4), decoded);
        previous.step_active_program().unwrap();
        check(&previous, 3);
        let mut compatible = load(&source(3), decoded);
        compatible
            .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
            .unwrap();
        check(&compatible, 3);
        let mut narrowed = load(&source(2), decoded);
        let result = narrowed.preserve_compatible_resident_state_from(&previous, &BTreeSet::new());
        if result.is_ok() {
            panic!(
                "unexpected migration: w={:?}, v={:?}",
                narrowed.root_symbol_value("w").unwrap().value().data(),
                narrowed.root_symbol_value("v").unwrap().value().data()
            );
        }
        let error = result.unwrap_err();
        assert!(error.display_message().contains("Integrity"), "{error:?}");
        check(&previous, 3);
        previous.step_active_program().unwrap();
        check(&previous, 4);
    }
}
