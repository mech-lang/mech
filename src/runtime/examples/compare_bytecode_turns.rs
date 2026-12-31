//! Compare two independently built, deterministic tick programs on the same
//! resident CPU runtime. Check the committed result outside each timed window.
use mech_engine::draft16::Optimizations;
use mech_runtime::{MechRuntime, ResidentDurabilityPolicy, RuntimeBuilder};
use std::time::Instant;

fn load(bytes: &[u8], opt: Optimizations) -> MechRuntime {
    let mut rt = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .build()
        .unwrap();
    rt.set_graph_optimizations(opt);
    rt.load_bytecode_program(bytes, ResidentDurabilityPolicy::Retained)
        .unwrap();
    rt
}

fn check(a: &MechRuntime, b: &MechRuntime) {
    let output = |rt: &MechRuntime| {
        rt.program_output_value()
            .unwrap()
            .expect("visible program result")
            .value()
            .canonical_data_draft()
            .unwrap()
    };
    assert_eq!(output(a), output(b));
}

fn main() {
    const TICKS: u128 = 500;
    let [old, new]: [Vec<u8>; 2] = std::env::args_os()
        .skip(1)
        .map(|p| std::fs::read(p).unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap_or_else(|_| panic!("expected two executable bytecode paths"));
    for bytes in [&old, &new] {
        let artifact = mech_engine::decode_program_artifact_bytecode_v1(bytes).unwrap();
        let operations = artifact
            .nodes()
            .iter()
            .filter_map(|n| n.as_operation())
            .map(|n| n.operation.canonical_name())
            .collect::<Vec<_>>();
        eprintln!("{} bytes, {operations:?}", bytes.len());
    }
    println!("optimization,pair,old_ns,new_ns");
    for (mode, opt) in [("none", Optimizations::NONE), ("all", Optimizations::ALL)] {
        let mut runtimes = [load(&old, opt), load(&new, opt)];
        check(&runtimes[0], &runtimes[1]);
        for pair in 0..33 {
            let mut ns = [0; 2];
            for i in [pair % 2, 1 - pair % 2] {
                let rt = &mut runtimes[i];
                let start = Instant::now();
                for _ in 0..TICKS {
                    rt.step_active_program().unwrap();
                }
                ns[i] = start.elapsed().as_nanos() / TICKS;
            }
            check(&runtimes[0], &runtimes[1]);
            if pair >= 2 {
                println!("{mode},{},{},{}", pair - 1, ns[0], ns[1]);
            }
        }
    }
}
