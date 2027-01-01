//! Separately linked runtime host. Input is a single bytecode container.
#[path = "../../../../src/runtime/tests/support/queue_host.rs"]
mod queue;
use mech_runtime::{ResidentDurabilityPolicy::Retained, RuntimeBuilder};
use queue::*;
use serde_json::json;

fn main() {
    let mut args = std::env::args_os().skip(1);
    let file = args.next().expect("expected a single bytecode path");
    assert!(args.next().is_none());
    let bytes = std::fs::read(&file).unwrap();
    std::fs::remove_file(file).unwrap();
    assert!(std::fs::read_dir(".").unwrap().next().is_none());
    let host = |mode: &str| {
        let q = Queue::default();
        q.state.lock().unwrap().items = VecDeque::from([2, 1]);
        let mut runtime = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::runtime_catalog())
            .resource_provider(Box::new(q.clone()))
            .build()
            .unwrap();
        grant(&mut runtime, mode);
        let load = runtime.load_bytecode_program(&bytes, Retained);
        (runtime, q, load)
    };
    let (denied, q, result) = host("read");
    let mut row = assert_denied(&denied, &q, result.unwrap_err());
    row["denied_dispatches"] = json!(denied.program_execution_info().resident_accepted_turns);
    let (mut runtime, q, result) = host("consume");
    let revision = result.unwrap().info.program_revision.unwrap();
    row["bytecode_sha256"] = json!(hash(&bytes));
    row["program_revision"] = json!(revision);
    row["backend"] = json!("standalone");
    let guard = std::env::var("MECH_EXPECTED_GUARD").unwrap();
    turns(
        &mut runtime,
        &q,
        1.25,
        &guard,
        |rt| rt.program_execution_info().resident_accepted_turns,
        &mut row,
    );
    println!("{row}");
}
