use super::fixture::{artifacts, execute, limits, no_resident, quiet, runtime};
use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::{
    JitProgramArtifact, NativeCompileError, NativeCompileLimits, NativeJitStrategy,
};
use mech_runtime::CanonicalNativeResourceRunError;

#[test]
fn low_latency_jit_preserves_hosted_work_limits_and_checked_effects() {
    let source = "+> sequence\n+> @in := cli/stdin\n+> @out := cli/stdout\nn := sequence/length(@in/text)\nanswer := n - 2u64\n@out/text <- answer<string>\n";
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let mut reference = None;
        for strategy in [NativeJitStrategy::Throughput, NativeJitStrategy::LowLatency] {
            let finite = NativeCompileLimits {
                max_code_bytes: 0,
                ..Default::default()
            };
            assert!(matches!(
                JitProgramArtifact::compile_with_strategy(&artifact, &catalog, finite, strategy),
                Err(NativeCompileError::Limit { .. })
            ));
            let jit = JitProgramArtifact::compile_with_strategy(
                &artifact,
                &catalog,
                Default::default(),
                strategy,
            )
            .unwrap();
            let memory = ManagedMemoryBudget::new(64 * 1024 * 1024);
            let mut accounts = Vec::new();
            for (input, expected) in [(b"four".as_slice(), "2"), (b"three".as_slice(), "3")] {
                let (mut host, trace) = runtime(input, true);
                let report = execute(&mut host, &artifact, &jit, limits(), &memory).unwrap();
                assert_eq!(trace.lock().unwrap().output, expected);
                no_resident(&host);
                accounts.push((
                    report.work,
                    report.comparison_work,
                    report.visits,
                    report.transport_bytes,
                ));
                host.shutdown().unwrap();
                let (mut host, trace) = runtime(input, true);
                let mut short = limits();
                short.execution.max_work = report.work - 1;
                assert!(matches!(
                    execute(&mut host, &artifact, &jit, short, &memory),
                    Err(CanonicalNativeResourceRunError::BeforeCommit {
                        phase: "native execution",
                        ..
                    })
                ));
                assert!(trace.lock().unwrap().output.is_empty());
                host.shutdown().unwrap();
            }
            if let Some(ref first) = reference {
                assert_eq!(&accounts, first);
            } else {
                reference = Some(accounts);
            }
            let (mut host, trace) = runtime(b"x", true);
            assert!(execute(&mut host, &artifact, &jit, limits(), &memory).is_err());
            assert!(trace.lock().unwrap().output.is_empty());
            host.shutdown().unwrap();
            let (mut host, trace) = runtime(b"four", false);
            assert!(matches!(
                execute(&mut host, &artifact, &jit, limits(), &memory),
                Err(CanonicalNativeResourceRunError::BeforeCommit {
                    phase: "admission",
                    ..
                })
            ));
            quiet(&trace);
            host.shutdown().unwrap();
            assert_eq!(memory.used_bytes(), 0);
        }
    }
}
