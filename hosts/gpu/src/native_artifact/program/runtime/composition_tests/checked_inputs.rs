//! Root admission precedes any kernel or helper. Failed admission must
//! preserve the previous owner and must not charge a subsequent retry.
use super::numeric_masked_maps::output_data;
use super::*;
use crate::native_artifact::{NativeExecutionError, NativeValueError};
use mech_core::snapshot::F64Bits;

/// Preserve the schemas and actual extents of an exceptional f64 fixture.
/// Use ones for matrix cells and two for scalar operands so a private
/// denominator such as (s - 1) also has an ordinary successful execution.
pub(super) fn finite_control(
    artifact: &ProgramArtifact,
    inputs: &[Value],
    memory: &ManagedMemoryBudget,
) -> Vec<Value> {
    inputs.iter().map(|input| {
        let data = match input.canonical_data_draft().unwrap() {
            Data::Matrix(cells) => Data::Matrix(vec![
                Data::F64(F64Bits::from_f64(1.0)); cells.len()
            ].into()),
            Data::F64(_) => Data::F64(F64Bits::from_f64(2.0)),
            _ => panic!("expected a floating matrix or scalar"),
        };
        let value = ValueDraft {
            schema: input.schema(),
            shape_values: input.shape().parameter_values().into(),
            data,
        }
        .finalize(&SnapshotValidationContext::new(artifact.schemas()))
        .unwrap();
        let mut reservation = memory
            .reserve_capacity(value.memory_budget_admission_bytes(memory).unwrap())
            .unwrap();
        value.into_memory_budget(&mut reservation).unwrap()
    }).collect()
}

pub(super) fn reject_and_retry(
    artifact: &ProgramArtifact,
    jit: &JitProgramArtifact,
    good: &[Value],
    bad: &[Value],
    memory: &ManagedMemoryBudget,
) {
    let input = bad
        .iter()
        .position(|v| !v.data().has_finite_components())
        .unwrap();
    check_retry(artifact, jit, good, bad, memory, |error, counts| {
        assert!(
            matches!(error, NativeProgramExecutionError::Value(NativeValueError::Base(
            NativeExecutionError::NonFiniteInput { input: index }
        )) if index == input),
            "{error:?}"
        );
        assert!(counts.binary_input_validation.is_empty());
        assert!(counts.binary_product_cancellations.is_empty());
        assert!(counts.product_cancellations.is_empty());
    });
}

/// Finite roots can pass admission and fail at a particular source operation.
pub(super) fn arithmetic_and_retry(
    artifact: &ProgramArtifact,
    ordinary: &JitProgramArtifact,
    native: &JitProgramArtifact,
    good: &[Value],
    bad: &[Value],
    memory: &ManagedMemoryBudget,
    check_native: impl Fn(&observe::Counts),
) {
    assert!(bad.iter().all(|v| v.data().has_finite_components()));
    let mut original = None;
    for (jit, optimized) in [(ordinary, false), (native, true)] {
        check_retry(artifact, jit, good, bad, memory, |error, counts| {
            let NativeProgramExecutionError::Library {
                origin,
                error:
                    NativeCollectionInvocationError::Kernel(mech_core::ResidentKernelError::Arithmetic),
            } = error
            else {
                panic!("expected arithmetic failure, got {error:?}")
            };
            assert_eq!(origin, *original.get_or_insert(origin));
            if optimized {
                check_native(counts);
            }
        });
    }
}

fn check_retry(
    artifact: &ProgramArtifact,
    jit: &JitProgramArtifact,
    good: &[Value],
    bad: &[Value],
    memory: &ManagedMemoryBudget,
    mut verify: impl FnMut(NativeProgramExecutionError, &observe::Counts),
) {
    let aliases = bad.to_vec();
    let before = contents(bad);
    let limits = NativeProgramLimitMode::NoLimits.execution();
    let mut outputs = vec![None; artifact.outputs().len()];
    observe::run(jit, good, &mut outputs, limits, memory)
        .0
        .unwrap();
    let bytes = output_data(&outputs);
    // Replacing an output also prices its validation. Compare with a clean
    // replacement with the same previous output, not a vacant slot.
    let expected = observe::run(jit, good, &mut outputs.clone(), limits, memory)
        .0
        .unwrap();
    for run in [observe::run, observe::run_restored] {
        let previous = outputs.clone();
        let retained = (
            memory.used_bytes(),
            memory.retained_nodes(),
            memory.retained_snapshot_nodes(),
        );
        let (result, counts) = run(jit, bad, &mut outputs, limits, memory);
        verify(result.unwrap_err(), &counts);
        assert_eq!(contents(bad), before);
        assert!(
            bad.iter()
                .zip(&aliases)
                .all(|(a, b)| a.shares_frozen_storage(b))
        );
        assert!(outputs.iter().zip(&previous).all(|(a, b)| {
            a.as_ref()
                .unwrap()
                .shares_frozen_storage(b.as_ref().unwrap())
        }));
        assert_eq!(output_data(&outputs), bytes);
        assert_eq!(
            (
                memory.used_bytes(),
                memory.retained_nodes(),
                memory.retained_snapshot_nodes()
            ),
            retained
        );
        assert_eq!(
            run(jit, good, &mut outputs, limits, memory).0.unwrap(),
            expected
        );
        assert_eq!(output_data(&outputs), bytes);
    }
}

/// Inject one invalid live word at a time, including unselected operands.
pub(super) fn check_nonfinite_retry(
    artifact: &ProgramArtifact,
    jit: &JitProgramArtifact,
    good: &[Value],
    memory: &ManagedMemoryBudget,
) {
    let mut tested = 0;
    for (index, value) in good.iter().enumerate() {
        let mut data = value.canonical_data_draft().unwrap();
        for bits in [
            0x7ff8_0000_0000_0037,
            0x7ff0_0000_0000_0031,
            0xfff8_0000_0000_0064,
            f64::INFINITY.to_bits(),
            f64::NEG_INFINITY.to_bits(),
        ] {
            let cell = match &mut data {
                Data::Matrix(words) => words.last_mut(),
                v => Some(v),
            };
            let Some(Data::F64(cell)) = cell else { break };
            *cell = F64Bits::from_bits(bits);
            let invalid = ValueDraft {
                schema: value.schema(),
                shape_values: value.shape().parameter_values().into(),
                data: data.clone(),
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap();
            let mut reservation = memory
                .reserve_capacity(invalid.memory_budget_admission_bytes(memory).unwrap())
                .unwrap();
            let mut bad = good.to_vec();
            bad[index] = invalid.into_memory_budget(&mut reservation).unwrap();
            drop(reservation);
            reject_and_retry(artifact, jit, good, &bad, memory);
            tested += 1;
        }
    }
    assert!(tested > 0);
}
