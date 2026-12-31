use mech_build::{
    CargoInvocation, GeneratedDependency, NativeProjectManifest, parse_cargo_build_messages,
    render_native_project_manifest,
};
use sha2::{Digest, Sha256};
use std::{fs, io::Cursor, path::Path, process::Command};

pub(super) struct Host {
    project: tempfile::TempDir,
    build: Command,
    binary: String,
}
impl Host {
    pub(super) fn new(binary: &str, driver: &str, link: &str) -> Self {
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let shared = std::env::var_os("MECH_TEST_COMPACT_LINK_TARGET");
        // Cargo caches the link script's absolute object paths by package
        // and publishes a single executable per binary name. Share compiled
        // dependencies, but give each temporary project its own pair.
        let temporary = tempfile::Builder::new()
            .prefix(binary)
            .rand_bytes(12)
            .tempdir()
            .unwrap();
        let project = temporary.path();
        let binary = if shared.is_some() {
            project.file_name().unwrap().to_str().unwrap()
        } else {
            binary
        };
        let manifest = NativeProjectManifest::new(
            binary,
            binary,
            vec![
                GeneratedDependency::workspace(
                    "mech-core",
                    "mech_core",
                    "src/core",
                    [] as [&str; 0],
                )
                .unwrap(),
                GeneratedDependency::workspace(
                    "mech-gpu",
                    "mech_gpu",
                    "hosts/gpu",
                    ["canonical-native-program-runtime"],
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let manifest_path = project.join("Cargo.toml");
        fs::write(
            &manifest_path,
            render_native_project_manifest(&manifest, project, Some(workspace)).unwrap(),
        )
        .unwrap();
        fs::copy(workspace.join("Cargo.lock"), project.join("Cargo.lock")).unwrap();
        fs::create_dir(project.join("src")).unwrap();
        fs::write(project.join("src/main.rs"), driver).unwrap();
        fs::write(
            project.join("src/compact_module_binding.rs"),
            include_str!("compact_module_binding.rs"),
        )
        .unwrap();
        fs::write(project.join("build.rs"), link).unwrap();

        let mut resolve = CargoInvocation::resolve_lockfile(&manifest_path, true)
            .with_current_dir(project)
            .command();
        capture(&mut resolve);
        let target = shared
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| project.join("target"));
        let mut build = CargoInvocation::build(&manifest_path, binary, None, target, true, true)
            .unwrap()
            .with_current_dir(project)
            .command();
        build
            .env("CARGO_BUILD_JOBS", "1")
            .env("RUSTFLAGS", "-D warnings")
            .env_remove("MECH_INLINE_OWNER_RECORDS");

        Self {
            binary: binary.into(),
            project: temporary,
            build,
        }
    }
    pub(super) fn library_transport(&mut self) {
        self.build.env("MECH_INLINE_OWNER_RECORDS", "12");
    }
    pub(super) fn project(&self) -> &Path {
        self.project.path()
    }
    pub(super) fn write_driver_with_constants(&self, driver: &str, constants: &str) {
        fs::write(
            self.project().join("src/main.rs"),
            format!("{driver}\n{constants}"),
        )
        .unwrap();
    }
    pub(super) fn run(&mut self, form: &str) {
        let messages = capture(&mut self.build);
        let mut libraries = std::collections::BTreeSet::new();
        let mut runtime = None;
        for line in messages.split(|&b| b == b'\n').filter(|l| !l.is_empty()) {
            let msg: serde_json::Value = serde_json::from_slice(line).unwrap();
            if msg["reason"] != "compiler-artifact" {
                continue;
            }
            let name = msg["target"]["name"].as_str().unwrap();
            if msg["target"]["kind"]
                .as_array()
                .unwrap()
                .iter()
                .any(|k| k == "lib" || k == "rlib")
            {
                libraries.insert(name.to_owned());
            }
            if name == "mech_gpu" {
                let file = msg["filenames"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|v| v.as_str())
                    .find(|s| s.ends_with(".rlib"))
                    .unwrap();
                runtime = Some(digest(&fs::read(file).unwrap()));
                let features = msg["features"].as_array().unwrap();
                assert!(
                    features
                        .iter()
                        .any(|v| v == "canonical-native-program-runtime")
                );
                assert!(
                    !features
                        .iter()
                        .any(|v| v == "canonical-native" || v == "canonical-native-program")
                );
            }
        }
        assert!(
            !libraries
                .iter()
                .any(|n| n == "mech_syntax" || n.starts_with("cranelift_"))
        );
        println!(
            "input={form} runtime_rlib_sha256={} parser_crates=0 cranelift_crates=0",
            runtime.unwrap()
        );
        let linked = parse_cargo_build_messages(Cursor::new(messages))
            .unwrap()
            .select_binary(&self.binary)
            .unwrap()
            .executable;
        println!(
            "input={form} runtime_host_sha256={}",
            digest(&fs::read(&linked).unwrap())
        );
        let stdout = capture(&mut Command::new(linked));
        print!("{}", String::from_utf8(stdout).unwrap());
    }
}
/// Validate the imported link inputs before building or executing the retained object.
pub(super) fn check_retained(dir: &Path, names: impl IntoIterator<Item = String>) {
    let root = std::env::var_os("MECH_PARENT_RECORD")
        .expect("export MECH_PARENT_RECORD when importing retained compact objects");
    let root = Path::new(&root);
    let receipt: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("receipts.json")).unwrap()).unwrap();
    for name in names {
        let path = dir.join(name);
        let relative = path.strip_prefix(root).unwrap().to_str().unwrap();
        let expected = receipt["artifacts_sha256"][relative]
            .as_str()
            .expect("retained hash");
        assert_eq!(digest(&fs::read(&path).unwrap()), expected, "{relative}");
        println!("retained-input file={relative} sha256={expected}");
    }
}

pub(super) fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn capture(command: &mut Command) -> Vec<u8> {
    println!("{command:?}");
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{command:?} exited {}\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    println!("exit=0");
    output.stdout
}
