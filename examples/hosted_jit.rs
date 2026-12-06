//! Benchmark a hosted source program with a fresh Cranelift JIT in each process.
//! The launch config supplies resource grants. Work limits are explicitly
//! unlimited for this benchmark, including compilation and execution.
//! The hosted executable uses the same allocator as the native Mech compiler.
#[cfg(all(feature = "compiler", not(target_arch = "wasm32")))]
#[path = "../src/compiler_allocator.rs"]
mod compiler_allocator;

use mech_core::{MResult, MechError};
use mech_gpu::native_artifact::launch::hosted_cli_factory;
use mech_gpu::native_artifact::{JitProgramArtifact, NativeJitStrategy, NativeProgramLimitMode};
use mech_runtime::{
    CanonicalNativeResourceCompletion, CanonicalNativeResourceLimits, ConfigProfileOptions,
    ConfigValue, HostInstanceConfig, RuntimeBuilder, RuntimeConfig, parse_config_document,
};
use std::{env, fs, time::Instant};

fn execute() -> Result<(), String> {
    let mut args = env::args_os().skip(1).peekable();
    let timings = args.next_if(|arg| arg == "--timings").is_some();
    let strategy = if args.next_if(|arg| arg == "--throughput").is_some() {
        NativeJitStrategy::Throughput
    } else {
        NativeJitStrategy::LowLatency
    };
    let mut start = Instant::now();
    let mut phase = |name: &str| {
        if timings {
            let now = Instant::now();
            eprintln!("{name}\t{:.3} ms", (now - start).as_secs_f64() * 1000.0);
            start = Instant::now();
        }
    };
    let [source, config]: [_; 2] = args
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: hosted_jit [--timings] [--throughput] SOURCE.mec RUN.mcfg")?;
    let source = fs::read_to_string(source).map_err(|e| e.to_string())?;
    let config = fs::read_to_string(config).map_err(|e| e.to_string())?;
    let document = parse_config_document("run.mcfg", &config, ConfigProfileOptions::default())
        .map_err(|e| format!("{e:?}"))?;
    let settings = RuntimeConfig::default()
        .apply_patch(&document.runtime)
        .map_err(|e| format!("{e:?}"))?;
    let grants = document.run.unwrap_or_default().grants;
    phase("Read source and launch config");
    let catalog = mech_stdlib::execution_source_catalog();
    phase("Build function catalog");
    let limits = CanonicalNativeResourceLimits {
        max_ports: usize::MAX,
        max_input_text_bytes: u64::MAX - 1,
        max_output_text_bytes: u64::MAX,
    };
    let builder = || -> MResult<RuntimeBuilder> {
        let mut builder = RuntimeBuilder::new()
            .config(settings.clone())
            .function_catalog(catalog.clone())
            .host_factory(hosted_cli_factory(limits.max_input_text_bytes, Vec::new())?)?
            .host_instance(HostInstanceConfig {
                name: "cli".into(),
                provider: "cli".into(),
                settings: ConfigValue::Map(Default::default()),
            });
        for grant in &grants {
            builder = builder.run_resource_grant(grant.clone());
        }
        Ok(builder)
    };
    let mut compiler = builder()
        .and_then(RuntimeBuilder::build_compiler)
        .map_err(|e| format!("{e:?}"))?;
    phase("Create compiler");
    let compiled = compiler
        .compile_canonical_source_artifact(&source)
        .map_err(|e| format!("{e:?}"))?;
    let artifact = compiled.artifact();
    phase("Compile Mech source");
    let mode = NativeProgramLimitMode::NoLimits;
    let jit =
        JitProgramArtifact::compile_with_strategy(artifact, &catalog, mode.compilation(), strategy)
            .map_err(|e| e.to_string())?;
    let plan = jit.descriptor().plan();
    phase("Lower and compile Cranelift JIT");
    if !plan.inputs().is_empty() {
        return Err("hosted benchmark requires a source with no unbound inputs".into());
    }
    let mut outputs = vec![None; plan.transport_output_count()];
    let memory = mode.memory_budget();
    let mut runtime = builder()
        .and_then(RuntimeBuilder::build)
        .map_err(|e| format!("{e:?}"))?;
    phase("Create hosted runtime");
    runtime
        .with_canonical_native_resources_phased_text(
            artifact,
            limits,
            |admission| {
                jit.prepare_hosted(admission, mode.execution(), &memory)
                    .and_then(|session| {
                        session.with_text_capture(limits.max_input_text_bytes, 64 * 1024)
                    })
                    .map_err(|error| MechError::new(error, None))
            },
            |session, chunk| {
                session
                    .capture_chunk(chunk)
                    .map_err(|error| MechError::new(error, None))
            },
            |session, turn| {
                session
                    .resume_hosted_into(turn, &[], &mut outputs)
                    .map_err(|error| MechError::new(error, None))?;
                let effects = outputs[plan.outputs().len()..]
                    .iter_mut()
                    .map(|value| value.take().expect("checked native result"))
                    .collect();
                Ok(CanonicalNativeResourceCompletion {
                    result: (),
                    effects,
                })
            },
        )
        .map_err(|e| e.to_string())?;
    phase("Read stdin, execute and publish");
    Ok(())
}
fn main() -> std::process::ExitCode {
    match execute() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}
