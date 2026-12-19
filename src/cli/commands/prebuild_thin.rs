//! Build the Darwin host libraries once when packaging the Mech compiler.
//! This code never sees a Mech program or an input file.
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

#[path = "thin_sources.rs"]
mod sources;

include!("../../build/src/cargo/toolchain.rs");

fn put(path: impl AsRef<Path>, data: impl AsRef<[u8]>) -> io::Result<()> {
    let path = path.as_ref();
    if fs::read(path).ok().as_deref() != Some(data.as_ref()) {
        fs::write(path, data)?;
    }
    Ok(())
}

pub fn build() -> io::Result<()> {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let root = out.join("thin-runtime");
    let target = root.join("target");
    fs::create_dir_all(root.join("src"))?;
    for (name, bytes) in sources::FILES {
        put(root.join(name), bytes)?;
    }
    put(
        root.join("src/layout.rs"),
        include_str!("templates/thin_layout.rs.in"),
    )?;
    let mut members = Vec::new();
    // Each variant preserves the entry ABI and the corresponding stack or
    // heap representation. The actual reservation counts are supplied at link.
    for name in [
        "byte",
        "retry",
        "small",
        "frame",
        "stack",
        "heap",
        "pair",
        "many",
        "line_small",
        "line_stack",
        "line_heap",
    ] {
        members.push(name);
        let dir = root.join(name);
        fs::create_dir_all(&dir)?;
        let storage = name.strip_prefix("line_").unwrap_or(name);
        let mut flags = vec!["macos_release", "prebuilt"];
        if name.starts_with("line_") {
            flags.push("direct_line");
        }
        if matches!(name, "byte" | "retry") {
            flags.push("byte_entry");
        }
        if name == "retry" {
            flags.push("byte_fallback");
        }
        if matches!(name, "small" | "frame") {
            flags.push("scoped");
        }
        if name == "frame" {
            flags.push("direct_allocator");
        }
        if matches!(storage, "small" | "frame") {
            flags.push("inline_input");
        }
        let (values, lines) = match storage {
            "many" => (usize::MAX, sources::INLINE_LINES + 1),
            "heap" => (usize::MAX, sources::INLINE_LINES),
            "pair" => {
                flags.push("pair");
                (usize::MAX, 2)
            }
            "stack" | "frame" => (sources::STACK_SLOTS, sources::INLINE_LINES),
            _ => (sources::SMALL_SLOTS, sources::INLINE_LINES),
        };
        let main = format!(
            "{}\nconst VALUE_SLOTS: usize = {values};\nconst OUTPUT_LINES: usize = {lines};\n\
             const INLINE_TEXT_BYTES: usize = 8192;\nconst ASCII_SPAN_OWNER: u64 = u64::MAX - 1;\n\
             const _: () = assert!(VALUE_SLOTS == usize::MAX || INLINE_VALUES == VALUE_SLOTS);\n\
             const _: () = assert!(OUTPUT_LINES > {limit} || INLINE_LINES == OUTPUT_LINES);\n",
            sources::MAIN,
            limit = sources::INLINE_LINES,
        );
        put(root.join(format!("src/{name}.rs")), main)?;
        let cfgs: String = flags
            .iter()
            .map(|f| format!("println!(\"cargo:rustc-cfg=mech_thin_{f}\");\n"))
            .collect();
        put(dir.join("build.rs"), format!("fn main() {{\n{cfgs}}}\n"))?;
        put(dir.join("Cargo.toml"), sources::library(name))?;
    }
    // Optimize the stack-backed, direct-output host for code footprint.
    // The Cranelift program and hosts with queued output keep their own settings.
    put(
        root.join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"3\"\nmembers = {members:?}\n\n{}\n[profile.release.package.line_small]\nopt-level = \"s\"\n",
            sources::profile()
        ),
    )?;
    // Keep the host independent of user build flags and the outer Cargo
    // target lock. Dependencies are already in the compiler's resolution.
    let seed = fs::read("Cargo.lock")?;
    put(root.join("Cargo.lock"), &seed)?;
    let manifest = root.join("Cargo.toml");
    let run = |action: &str, args: &[&str], manifest: &Path| -> io::Result<()> {
        let mut build = Command::new("rustup");
        for (key, _) in env::vars_os() {
            let name = key.to_string_lossy();
            if (name.starts_with("CARGO_") && name != "CARGO_HOME")
                || (name.starts_with("RUST") && name != "RUSTUP_HOME")
            {
                build.env_remove(key);
            }
        }
        build.args(["run", NATIVE_RUST_TOOLCHAIN, "cargo"]);
        build.env("CARGO_TARGET_DIR", &target);
        // A copied target directory may contain absolute dep-info pointing
        // at a different, still-present checkout. Make the actual source root
        // part of Cargo's rustflags fingerprint. Remapping also keeps the
        // builder's path out of diagnostics embedded in the host libraries.
        let mut remap = std::ffi::OsString::from("--remap-path-prefix=");
        remap.push(root.as_os_str());
        remap.push("=/mech/thin-runtime");
        build.env("CARGO_ENCODED_RUSTFLAGS", remap);
        let result = build
            .current_dir("/")
            .args([action, "--offline", "--manifest-path"])
            .arg(manifest)
            .args(args)
            .output()?;
        if !result.status.success() {
            return Err(io::Error::other(
                String::from_utf8_lossy(&result.stderr).into_owned(),
            ));
        }
        Ok(())
    };
    run("build", &["--workspace", "--release", "--lib"], &manifest)?;
    // Resolve the optional retained project's lockfile once against the
    // same seed. Its package name is the only program-dependent entry.
    let project = out.join("thin-project");
    fs::create_dir_all(project.join("src"))?;
    put(project.join("src/main.rs"), "")?;
    put(
        project.join("Cargo.toml"),
        sources::manifest("mech-prebuilt-runtime"),
    )?;
    put(project.join("Cargo.lock"), &seed)?;
    run(
        "metadata",
        &["--format-version", "1"],
        &project.join("Cargo.toml"),
    )?;
    // Fat LTO emits one native object per library. The platform linker
    // supplies compiler builtins, so avoid bundling duplicate runtimes.
    for name in members {
        let lib = target.join(format!("release/lib{name}.a"));
        let list = Command::new("/usr/bin/ar").arg("-t").arg(&lib).output()?;
        let names = String::from_utf8_lossy(&list.stdout);
        let objects = names
            .lines()
            .filter(|n| n.starts_with(&format!("{name}-")) && n.ends_with(".rcgu.o"))
            .collect::<Vec<_>>();
        if !list.status.success() || objects.len() != 1 {
            return Err(io::Error::other(format!(
                "expected one runtime object for {name}"
            )));
        }
        let object = Command::new("/usr/bin/ar")
            .arg("-p")
            .arg(&lib)
            .arg(objects[0])
            .output()?;
        if !object.status.success() || !object.stdout.starts_with(&[0xcf, 0xfa, 0xed, 0xfe]) {
            return Err(io::Error::other(format!(
                "could not extract runtime {name}"
            )));
        }
        put(out.join(format!("thin-{name}.o")), object.stdout)?;
    }
    Ok(())
}
