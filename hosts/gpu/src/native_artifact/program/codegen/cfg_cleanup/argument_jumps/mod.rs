//! Bypass jump-only argument transport without evaluating or cloning code.
pub(in crate::native_artifact) use cranelift_codegen::block_arguments::forward;

#[cfg(test)]
mod tests;
