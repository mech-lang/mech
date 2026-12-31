#[allow(
    dead_code,
    reason = "standalone objects use only the runtime services selected by their plans"
)]
#[allow(
    unused_imports,
    reason = "standalone objects use a subset of the shared runtime reexports"
)]
#[path = "../../src/native_artifact/compact_runtime/mod.rs"]
mod compact_runtime;
