//! Exercise production code across numeric executors. The same expectations
//! are also used by the CPU-only runtime suite and the GPS/IMU replay.
#[path = "../../../src/runtime/tests/support/draft16_parity.rs"]
mod parity;
#[path = "../../../src/runtime/tests/support/typed_physics.rs"]
mod typed_physics;
#[path = "../../../src/runtime/tests/support/writer_parity.rs"]
mod writer_parity;

use mech_engine::{
    draft16::{NumericBackend, Optimizations},
    resident::{GraphNumericBackend, ResidentBackend},
};

fn verify(name: &str, backend: impl Fn() -> Option<Box<dyn NumericBackend>>) {
    for (optimized, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
        let executor = GraphNumericBackend::new(backend(), optimized, optimized);
        assert_eq!(executor.name(), name);
        parity::quantities(&executor, options);
        parity::callbacks(&executor, options);
        writer_parity::writers(&executor, options);
        typed_physics::checked_root(&executor, options);
        typed_physics::ekf(&executor, options);
        typed_physics::trace::run(&executor, options, 4);
        typed_physics::n_body(&executor, options);
    }
}

#[test]
fn interpreter_and_resident_source_and_bytecode() {
    verify("interpreter", || None);
    verify("resident", || Some(Box::new(ResidentBackend::default())));
}

#[cfg(feature = "draft16-native")]
#[test]
fn native_source_and_bytecode() {
    verify("native", || {
        Some(Box::new(
            mech_gpu::draft16_native::NativeBackend::new().unwrap(),
        ))
    });
}

#[cfg(feature = "draft16-gpu")]
#[test]
fn gpu_source_and_bytecode() {
    use mech_gpu::draft16_gpu::GpuBackend;
    match GpuBackend::new() {
        Ok(gpu) => eprintln!("Testing {}", gpu.adapter_name()),
        Err(reason)
            if reason.contains("no hardware wgpu adapter")
                && std::env::var("MECH_REQUIRE_GPU").as_deref() != Ok("1") =>
        {
            eprintln!("Skipping optional hardware test. {reason}");
            return;
        }
        Err(reason) => panic!("{reason}"),
    }
    verify("gpu", || Some(Box::new(GpuBackend::new().unwrap())));
}

fn full_trace(backend: impl Fn() -> Option<Box<dyn NumericBackend>>) {
    for (optimized, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
        let executor = GraphNumericBackend::new(backend(), optimized, optimized);
        typed_physics::trace::run(&executor, options, 4096);
    }
}

#[test]
#[ignore = "full 4,096-frame qualification, run in release mode"]
fn full_trace_resident() {
    full_trace(|| Some(Box::new(ResidentBackend::default())))
}

#[test]
#[ignore = "full 4,096-frame qualification, run in release mode"]
fn full_trace_interpreter() {
    full_trace(|| None)
}

#[cfg(feature = "draft16-native")]
#[test]
#[ignore = "full 4,096-frame qualification, run in release mode"]
fn full_trace_native() {
    full_trace(|| {
        Some(Box::new(
            mech_gpu::draft16_native::NativeBackend::new().unwrap(),
        ))
    })
}

#[cfg(feature = "draft16-gpu")]
#[test]
#[ignore = "requires a hardware adapter and synchronous scalar device readbacks"]
fn full_trace_gpu() {
    full_trace(|| Some(Box::new(mech_gpu::draft16_gpu::GpuBackend::new().unwrap())))
}

#[cfg(feature = "draft16-gpu")]
#[path = "support/trace_batch.rs"]
mod trace_batch;
