use super::call_cache_tests::{artifacts, policy};
use super::*;
use crate::native_artifact::JitProgramArtifact;

fn limits() -> NativeProgramExecutionLimits {
    NativeProgramExecutionLimits {
        execution: NativeExecutionLimits {
            max_work: 1_000_000_000,
            ..Default::default()
        },
        library: policy(),
    }
}

fn packed_choice() -> [mech_engine::ProgramArtifact; 2] {
    use mech_syntax::document::{
        AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
        parse_canonical_document,
    };
    let source = "<choice> := :first<u64> | :second<u64>\nvalue := (flag<bool>? | true => :first(21u64) | false => :second(2u64))\n(value? | :first(x) => x | :second(x) => x)\n";
    let text = TextSnapshot::new(DocumentId(0xacc1), Revision(1), source).unwrap();
    let parsed = parse_canonical_document(text, ParseConfig::default());
    assert!(parsed.is_strictly_clean());
    let origin =
        mech_core::CanonicalNominalPath::new(vec!["mech-test".into(), "empty-activation".into()])
            .unwrap();
    let original = mech_engine::CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &DocumentSyntax::cast(parsed.syntax()).unwrap(),
            &origin,
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
    let image = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&image).unwrap();
    [original, decoded]
}

#[test]
fn empty_activation_transports_the_generated_words_and_exact_entry_visit() {
    for (variants, has_literals, has_packed_fields) in [
        (artifacts("seed<u64> + 2u64\n"), true, false),
        (
            artifacts(
                "(flag<bool>? | true => (1u8, 2u16, 3u32, 4u64, 0i64, true, 0.0) | false => (7u8, 9u16, 12u32, 13u64, 7i64, false, 2.5)).5\n",
            ),
            true,
            false,
        ),
        (
            artifacts(include_str!(
                "../../../../../tests/fixtures/polybench/doitgen.mec"
            )),
            false,
            false,
        ),
        (packed_choice(), true, true),
    ] {
        for artifact in variants {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
            for descriptor in [jit.descriptor(), &restored] {
                let metadata = descriptor.metadata();
                let words = metadata
                    .empty_activation_words
                    .as_ref()
                    .expect("structural entry");
                assert_eq!(!words.is_empty(), has_literals);
                if has_packed_fields {
                    let constants = metadata.scalar_aggregates.constants();
                    assert_eq!(constants.len(), 2);
                    for (target, fields) in constants {
                        let (start, len) = metadata.scalar_aggregates.slot(*target).unwrap();
                        assert_eq!(len, 2);
                        assert!(matches!(fields.as_ref(), [0, 21] | [1, 2]));
                        for (index, &field) in fields.iter().enumerate() {
                            assert!(words.contains(&(start + index, field)));
                        }
                    }
                }
                let cold = ManagedMemoryBudget::new(256 << 20);
                let fast = ManagedMemoryBudget::new(256 << 20);
                let mut control = Prepared::new_complete(descriptor, limits(), &cold).unwrap();
                let mut fused = Prepared::new_complete(descriptor, limits(), &fast).unwrap();
                // Poison the candidate words on both sides, including zero-valued constants.
                for &(slot, bits) in words.iter() {
                    let index = metadata.plan.transport_input_count() + slot;
                    control.storage.values_mut()[index] = !bits;
                    fused.storage.values_mut()[index] = !bits;
                }
                control.activate(&mut jit.test_generated_entry()).unwrap();
                fused
                    .activate_fresh(&mut |_| panic!("empty entry executed"))
                    .unwrap();
                assert_eq!(fused.storage.values(), control.storage.values());
                let first = &control.state.as_ref().unwrap().control;
                let second = &fused.state.as_ref().unwrap().control;
                assert_eq!(second.previous, Some(metadata.plan.entry()));
                assert_eq!(second.visits, 1);
                assert_eq!(
                    (first.previous, first.visits, first.work.used()),
                    (second.previous, second.visits, second.work.used())
                );
                drop((control, fused));
                assert_eq!((cold.used_bytes(), fast.used_bytes()), (0, 0));
            }
        }
    }
}

#[test]
fn empty_activation_one_shot_matches_the_explicit_phase_and_prior_output() {
    for (variants, empty) in [
        (
            artifacts(
                "(seed<bool>? | true => (true, 21u64, 2.75) | false => (false, 2u64, 0.0)).2\\n",
            ),
            true,
        ),
        (packed_choice(), true),
        (artifacts("1u64 + 2u64\\n"), false),
    ] {
        for artifact in variants {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
            for descriptor in [jit.descriptor(), &restored] {
                assert_eq!(
                    descriptor.metadata().empty_activation_words.is_some(),
                    empty
                );
                let memory = ManagedMemoryBudget::new(256 << 20);
                let mut original = [None];
                let mut fused = [None];
                for flag in [true, false] {
                    let inputs = if empty {
                        let value = ValueDraft {
                            schema: descriptor.metadata().plan.transport_input_type(0).schema(),
                            shape_values: Box::new([]),
                            data: ValueDataDraft::Bool(flag),
                        }
                        .finalize(&SnapshotValidationContext::with_shared_schemas(
                            &descriptor.metadata().schemas,
                        ))
                        .unwrap();
                        let mut reserve = memory
                            .reserve_capacity(value.memory_budget_admission_bytes(&memory).unwrap())
                            .unwrap();
                        vec![value.into_memory_budget(&mut reserve).unwrap()]
                    } else {
                        vec![]
                    };
                    let mut native = jit.test_generated_entry();
                    let mut session =
                        Prepared::new_complete(descriptor, limits(), &memory).unwrap();
                    session.activate(&mut native).unwrap();
                    let before = session
                        .finish_in_place(&mut native, &inputs, &[], &mut original)
                        .unwrap();
                    let mut phases = Vec::new();
                    let after = execute(
                        descriptor,
                        |frame| {
                            // This callback borrows the exact live generated-entry frame.
                            phases.push(unsafe { (*frame).phase });
                            native(frame)
                        },
                        &inputs,
                        &mut fused,
                        limits(),
                        &memory,
                    )
                    .unwrap();
                    assert_eq!(
                        phases.as_slice(),
                        if empty {
                            &[PHASE_TURN][..]
                        } else {
                            &[PHASE_ACTIVATION, PHASE_TURN][..]
                        }
                    );
                    assert_eq!(before, after);
                    let expect = if empty { if flag { 21 } else { 2 } } else { 3 };
                    assert!(
                        matches!(fused[0].as_ref().unwrap().data(), ValueData::U64(x) if *x == expect)
                    );
                    assert_eq!(
                        original[0]
                            .as_ref()
                            .unwrap()
                            .canonical_data_draft()
                            .unwrap(),
                        fused[0].as_ref().unwrap().canonical_data_draft().unwrap()
                    );
                }
                drop((original, fused));
                assert_eq!(memory.used_bytes(), 0);
            }
        }
    }
}

#[test]
fn empty_activation_charge_denial_precedes_fresh_input_admission() {
    for artifact in artifacts("seed<u64> + 2u64\n") {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let descriptor = jit.descriptor();
        assert!(descriptor.metadata().empty_activation_words.is_some());
        let memory = ManagedMemoryBudget::new(256 << 20);
        let mut full = Prepared::new_complete(descriptor, limits(), &memory).unwrap();
        let setup = full.state.as_ref().unwrap().control.work.used();
        full.activate(&mut jit.test_generated_entry()).unwrap();
        let through_activation = full.state.as_ref().unwrap().control.work.used();
        drop(full);
        for bound in [setup, through_activation - 1, through_activation] {
            let mut bounded = limits();
            bounded.execution.max_work = bound;
            let mut prior = [None];
            let mut fast = [None];
            let mut original = Prepared::new_complete(descriptor, bounded, &memory).unwrap();
            let mut native = jit.test_generated_entry();
            let slow_error = original
                .activate(&mut native)
                .and_then(|_| original.finish_in_place(&mut native, &[], &[], &mut prior))
                .unwrap_err();
            let fast_error =
                execute(descriptor, native, &[], &mut fast, bounded, &memory).unwrap_err();
            assert_eq!(format!("{slow_error:?}"), format!("{fast_error:?}"));
            assert!(fast[0].is_none() && prior[0].is_none());
            assert_eq!(
                matches!(
                    fast_error,
                    NativeProgramExecutionError::Base(NativeExecutionError::InvalidInputs { .. })
                ),
                bound == through_activation
            );
        }
        assert_eq!(memory.used_bytes(), 0);
    }
}
