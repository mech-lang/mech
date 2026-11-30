use super::*;
use crate::native_artifact::JitProgramArtifact;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn limits() -> NativeProgramExecutionLimits {
    NativeProgramExecutionLimits {
        execution: NativeExecutionLimits {
            max_work: 1_000_000_000,
            ..Default::default()
        },
        library: call_cache_tests::policy(),
    }
}

#[test]
fn synchronous_phases_borrow_the_same_session_state_through_publication() {
    for artifact in call_cache_tests::artifacts("1u64 + 2u64\n") {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let memory = ManagedMemoryBudget::new(256 << 20);
        let mut prepared = Prepared::new(jit.descriptor(), limits(), &memory).unwrap();
        let address = std::ptr::from_ref(prepared.state.as_ref().unwrap());
        let mut native = jit.test_generated_entry();
        let mut phases = Vec::new();
        let mut entry = |frame: *mut Frame| {
            // The synchronous caller owns the frame and its Invocation during this callback.
            let current = unsafe { &*frame };
            let context = unsafe { &*current.base.context.cast::<Invocation<'_, '_, '_>>() };
            assert_eq!(std::ptr::from_ref(&*context.state), address);
            phases.push(current.phase);
            native(frame)
        };
        let mut outputs = [None];
        prepared.activate(&mut entry).unwrap();
        prepared
            .finish_in_place(&mut entry, &[], &[], &mut outputs)
            .unwrap();
        assert_eq!(phases, [PHASE_ACTIVATION, PHASE_TURN]);
        assert!(matches!(
            outputs[0].as_ref().unwrap().data(),
            ValueData::U64(3)
        ));
        drop((prepared, outputs));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}

#[test]
fn failed_or_unwinding_phase_retires_the_state_before_it_can_resume() {
    for artifact in call_cache_tests::artifacts("1u64 + 2u64\n") {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        for unwind in [false, true] {
            let memory = ManagedMemoryBudget::new(256 << 20);
            let mut prepared = Prepared::new(jit.descriptor(), limits(), &memory).unwrap();
            let mut native = jit.test_generated_entry();
            let run = catch_unwind(AssertUnwindSafe(|| {
                prepared.activate(&mut |frame| {
                    let status = native(frame);
                    if unwind {
                        panic!("test unwind after generated activation");
                    }
                    // Corrupt the immutable frame after a real entry has borrowed the state.
                    unsafe {
                        (*frame).base.version = 0;
                    }
                    status
                })
            }));
            if unwind {
                assert!(run.is_err());
            } else {
                assert!(run.unwrap().is_err());
            }
            assert!(prepared.state.is_none());
            assert!(
                prepared
                    .activate(&mut |_| panic!("retired state reentered"))
                    .is_err()
            );
            drop(prepared);
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}
