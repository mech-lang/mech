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
