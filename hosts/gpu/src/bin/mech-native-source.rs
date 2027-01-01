//! Explicit source-native tool. The managed CLI never falls back to this frontend.
use std::path::Path;

fn run() -> Result<(), String> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    if !args.get(1).is_some_and(|s| s == "emit") {
        return mech_gpu::execution::run_cli();
    }
    let Some(directory) = args.get(2).map(Path::new) else {
        return Err(
            "usage: mech-native-source SOURCE emit NEW_DIRECTORY [--scalar] [--fp-contract-loop]"
                .into(),
        );
    };
    let mut simd = true;
    let mut loop_fma = false;
    for flag in &args[3..] {
        match flag.to_str() {
            Some("--scalar") if simd => simd = false,
            Some("--fp-contract-loop") if !loop_fma => loop_fma = true,
            _ => return Err(format!("unsupported or repeated emit option: {flag:?}")),
        }
    }
    let workspace = std::env::current_dir().map_err(|e| e.to_string())?;
    if !workspace.join("hosts/gpu/Cargo.toml").is_file() {
        return Err("run emit from the Mech workspace root".into());
    }
    // Never overwrite a user project or reuse stale objects after failed admission.
    std::fs::create_dir(directory).map_err(|e| format!("{}: {e}", directory.display()))?;
    let kind = mech_gpu::native_build::emit_application(
        Path::new(&args[0]),
        directory,
        &workspace,
        "program",
        simd,
        loop_fma,
    )?;
    println!("{kind:?}");
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
