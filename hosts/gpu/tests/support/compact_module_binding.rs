// Shared by the standalone linked witnesses.
macro_rules! bind {
    ($symbol:ident) => {{
        unsafe extern "C" {
            static $symbol: mech_gpu::native_artifact::NativeCompactModule;
        }
        // SAFETY: each witness links this exact compiler-emitted module and its
        // private adapter and contract for the life of the test process.
        unsafe { mech_gpu::native_artifact::LinkedCompactProgram::from_compiled_module(&$symbol) }
            .unwrap()
    }};
}

#[allow(
    unused_macros,
    reason = "only linked byte witnesses construct byte loans"
)]
macro_rules! initialized_byte_loan {
    ($slice:ident) => {{
        // SAFETY: the initialized slice establishes at least this capacity.
        unsafe { mech_gpu::native_artifact::CompactByteLoan::new($slice, $slice.len()) }.unwrap()
    }};
}
