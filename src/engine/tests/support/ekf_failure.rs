//! Faults shared by the frozen EKF execution and recording contracts.
use mech_core::{BoundResidentKernel, ResidentKernelError, ResidentValueMut};
use mech_engine::__resident::{
    EkfKernel, FrozenEkfCompilation, ReactiveInstance, ResidentExecutionError,
};

/// The motion Jacobian is the first floating result that uses frame[0].
pub fn motion_failure(compilation: &FrozenEkfCompilation) -> ResidentExecutionError {
    let closure = &compilation.source_closure;
    let index = closure
        .resident_kernels
        .iter()
        .position(|kernel| kernel.operation == EkfKernel::MotionJacobian)
        .unwrap();
    ResidentExecutionError::Kernel {
        node: closure.finite_checks[index],
        error: ResidentKernelError::Arithmetic,
    }
}

/// Exercise integrity checking with a finite input. Replace only the predicate
/// producer, then restore it before any retry on the same instance.
pub fn reject_predicate(
    instance: &mut ReactiveInstance,
    execute: impl FnOnce(&mut ReactiveInstance) -> ResidentExecutionError,
) -> ResidentExecutionError {
    let constraint = instance.plan.constraints[0];
    let producer = constraint.producer.unwrap().get() as usize;
    let reject = BoundResidentKernel::new(
        |_, _, output| {
            let ResidentValueMut::Bool([predicate]) = output else {
                return Err(ResidentKernelError::InvalidOutput);
            };
            *predicate = 0;
            Ok(true)
        },
        Box::new([]),
    );
    let original = instance.plan.replace_kernel_for_test(producer, reject);
    let error = execute(instance);
    instance.plan.replace_kernel_for_test(producer, original);
    assert_eq!(
        error,
        ResidentExecutionError::Integrity {
            constraint: constraint.artifact_id,
        }
    );
    error
}
