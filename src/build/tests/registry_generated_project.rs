#![cfg(feature = "standard-hosts")]

use std::fs;
use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use mech_build::{
    GeneratedDependencySource, MECH_COMPONENT_VERSION, NativeApplicationBuilder,
    NativeBuildEnvironment, NativeBuildProfile, NativeBuildRequest, NativeDependencySource,
    NativeEmit, NativeHostCatalog, NativeHostLinkage, NativeRuntimeConfig, NativeTargetFamily,
    generated_dependencies_from_plan, render_generated_native_project,
};
use mech_core::FunctionCatalogBuilder;
use mech_native_live_host_fixture::{
    TEST_LIVE_CONTEXT, TEST_LIVE_FAIL_AFTER_START_ENV, TEST_LIVE_INSTANCE,
    TEST_LIVE_OUTPUT_CONTEXT, TEST_LIVE_PATH, TEST_LIVE_PROVIDER, TEST_LIVE_RECORD_PATH,
    TEST_LIVE_START_MARKER_ENV, TEST_LIVE_STOP_MARKER_ENV, TEST_LIVE_TUPLE_PATH,
    TestLiveHostFactory, empty_settings, test_live_manifest, validate_settings,
};
use mech_runtime::{HostInstanceConfig, RunResourceGrantConfig, RuntimeConfig, RuntimeHostFactory};

const LITERAL_F64: &[u8] =
    include_bytes!("../../../tests/architecture/bytecode-v1/literal-f64.mecb");
const SYNTHETIC_LIVE_READ: &[u8] =
    include_bytes!("../../../tests/architecture/bytecode-v1/synthetic-live-read.mecb");

#[test]
fn registry_project_is_exact_unpatched_and_buildable_with_a_test_only_patch() {
    let temporary = tempfile::tempdir().unwrap();
    let workspace = workspace_root();
    let request = NativeBuildRequest {
        bytecode: LITERAL_F64.to_vec(),
        instruction_type_bindings: None,
        instruction_type_binding_requirements: None,
        runtime_config: None,
        target: None,
        profile: NativeBuildProfile::Debug,
        binary_name: "registry_component_literal".to_owned(),
        output: temporary.path().join("ignored-output"),
        emit: NativeEmit::CargoProject,
        keep_project: true,
        offline: true,
    };
    let builder = NativeApplicationBuilder::new(NativeBuildEnvironment {
        function_catalog: Arc::new(FunctionCatalogBuilder::new().build().unwrap()),
        host_catalog: mech_build::standard_native_host_catalog().unwrap(),
        dependency_source: NativeDependencySource::Registry {
            version: MECH_COMPONENT_VERSION.to_owned(),
        },
    });
    let plan = builder.plan(&request).unwrap();
    let original =
        render_generated_native_project(temporary.path().join("original"), &request, &plan, None)
            .unwrap();
    original.materialize().unwrap();

    for dependency in generated_dependencies_from_plan(&plan).unwrap() {
        assert!(matches!(
            &dependency.source,
            GeneratedDependencySource::Registry { exact_version }
                if !dependency.package.starts_with("mech-")
                    || *exact_version == format!("={MECH_COMPONENT_VERSION}")
        ));
    }
    let original_manifest = fs::read_to_string(original.manifest_path()).unwrap();
    assert!(!original_manifest.contains("[patch.crates-io]"));

    let target_dir = build_copied_project(&original.root, temporary.path(), &workspace);
    let executable = target_dir.join("debug/registry_component_literal");
    let output = Command::new(&executable).arg("--once").output().unwrap();
    assert!(
        output.status.success(),
        "literal --once project failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "42");
    let output = Command::new(executable)
        .arg("--unexpected")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("usage: generated-app [--once]"));
    assert_eq!(
        fs::read_to_string(original.manifest_path()).unwrap(),
        original_manifest
    );
    assert!(!original.lockfile_path().exists());
}

#[test]
fn live_registry_project_runs_once_handles_ctrlc_and_cleans_up_after_failure() {
    let temporary = tempfile::tempdir().unwrap();
    let workspace = workspace_root();
    let runtime_config = synthetic_live_runtime_config();
    let request = NativeBuildRequest {
        bytecode: SYNTHETIC_LIVE_READ.to_vec(),
        instruction_type_bindings: None,
        instruction_type_binding_requirements: None,
        runtime_config: Some(runtime_config),
        target: None,
        profile: NativeBuildProfile::Debug,
        binary_name: "registry_synthetic_live".to_owned(),
        output: temporary.path().join("ignored-output"),
        emit: NativeEmit::CargoProject,
        keep_project: true,
        offline: true,
    };
    let builder = NativeApplicationBuilder::new(NativeBuildEnvironment {
        function_catalog: mech_stdlib::source_native_plan_catalog(),
        host_catalog: synthetic_live_host_catalog(),
        dependency_source: NativeDependencySource::Registry {
            version: MECH_COMPONENT_VERSION.to_owned(),
        },
    });
    let plan = builder.plan(&request).unwrap();
    assert!(plan.live);
    let original = render_generated_native_project(
        temporary.path().join("original-live"),
        &request,
        &plan,
        None,
    )
    .unwrap();
    original.materialize().unwrap();
    assert!(original.cargo_manifest.contains("ctrlc = {"));
    assert!(original.cargo_manifest.contains("version = \"=3.5.2\""));

    let target_dir = build_copied_project(&original.root, temporary.path(), &workspace);
    let executable = target_dir.join("debug").join(format!(
        "registry_synthetic_live{}",
        std::env::consts::EXE_SUFFIX
    ));
    let output = Command::new(&executable)
        .args(["--once", "--print-result"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "live --once project failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "(0, 0)");

    let start_marker = temporary.path().join("ctrlc-started");
    let stop_marker = temporary.path().join("ctrlc-stopped");
    let stdout = temporary.path().join("ctrlc.stdout");
    let stderr = temporary.path().join("ctrlc.stderr");
    let mut child = spawn_live_process(
        &executable,
        &start_marker,
        &stop_marker,
        &stdout,
        &stderr,
        false,
    );
    wait_for_marker(&mut child, &start_marker, &stdout, &stderr);
    assert!(child.try_wait().unwrap().is_none());
    send_interrupt(&child).unwrap();
    let status = wait_for_exit(&mut child, &stdout, &stderr);
    assert!(status.success(), "Ctrl-C child exited with {status}");
    assert!(
        stop_marker.is_file(),
        "live driver was not stopped after Ctrl-C"
    );
    assert!(child.try_wait().unwrap().is_some());

    let failure_start = temporary.path().join("failure-started");
    let failure_stop = temporary.path().join("failure-stopped");
    let failure_stdout = temporary.path().join("failure.stdout");
    let failure_stderr = temporary.path().join("failure.stderr");
    let mut child = spawn_live_process(
        &executable,
        &failure_start,
        &failure_stop,
        &failure_stdout,
        &failure_stderr,
        true,
    );
    let status = wait_for_exit(&mut child, &failure_stdout, &failure_stderr);
    assert!(
        !status.success(),
        "invalid live input should fail execution"
    );
    assert!(
        failure_start.is_file(),
        "failure path never started its driver"
    );
    assert!(
        failure_stop.is_file(),
        "failure after driver start did not stop the driver"
    );
}

fn spawn_live_process(
    executable: &Path,
    start_marker: &Path,
    stop_marker: &Path,
    stdout: &Path,
    stderr: &Path,
    fail_after_start: bool,
) -> Child {
    let mut command = Command::new(executable);
    command
        .env(TEST_LIVE_START_MARKER_ENV, start_marker)
        .env(TEST_LIVE_STOP_MARKER_ENV, stop_marker)
        .stdout(Stdio::from(File::create(stdout).unwrap()))
        .stderr(Stdio::from(File::create(stderr).unwrap()));
    if fail_after_start {
        command.env(TEST_LIVE_FAIL_AFTER_START_ENV, "1");
    }
    configure_child_process_group(&mut command);
    command.spawn().unwrap()
}

fn wait_for_marker(child: &mut Child, marker: &Path, stdout: &Path, stderr: &Path) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if marker.is_file() {
            return;
        }
        if let Some(status) = child.try_wait().unwrap() {
            panic_with_process_output(
                stdout,
                stderr,
                format!("live child exited before driver start with {status}"),
            );
        }
        if Instant::now() >= deadline {
            drop(child.kill());
            drop(child.wait());
            panic_with_process_output(stdout, stderr, "timed out waiting for live driver start");
        }
        thread::sleep(Duration::from_millis(25));
    }
}

fn wait_for_exit(child: &mut Child, stdout: &Path, stderr: &Path) -> std::process::ExitStatus {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if Instant::now() >= deadline {
            drop(child.kill());
            drop(child.wait());
            panic_with_process_output(stdout, stderr, "timed out waiting for live child exit");
        }
        thread::sleep(Duration::from_millis(25));
    }
}

fn panic_with_process_output(stdout: &Path, stderr: &Path, message: impl AsRef<str>) -> ! {
    panic!(
        "{}\nstdout:\n{}\nstderr:\n{}",
        message.as_ref(),
        fs::read_to_string(stdout).unwrap_or_default(),
        fs::read_to_string(stderr).unwrap_or_default(),
    )
}

#[cfg(unix)]
fn configure_child_process_group(_command: &mut Command) {}

#[cfg(windows)]
fn configure_child_process_group(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(windows_sys::Win32::System::Threading::CREATE_NEW_PROCESS_GROUP);
}

#[cfg(unix)]
fn send_interrupt(child: &Child) -> std::io::Result<()> {
    let status = Command::new("kill")
        .arg("-INT")
        .arg(child.id().to_string())
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!(
            "kill -INT exited with {status}"
        )))
    }
}

#[cfg(windows)]
fn send_interrupt(child: &Child) -> std::io::Result<()> {
    let script = format!(
        r#"
$source = @'
using System;
using System.Runtime.InteropServices;
public static class ConsoleSignal {{
    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool GenerateConsoleCtrlEvent(
        uint ctrlEvent,
        uint processGroupId
    );
}}
'@
Add-Type -TypeDefinition $source
if (-not [ConsoleSignal]::GenerateConsoleCtrlEvent(1, {})) {{
    exit 1
}}
"#,
        child.id(),
    );
    let status = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!(
            "GenerateConsoleCtrlEvent helper exited with {status}"
        )))
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .unwrap()
        .to_path_buf()
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let target = destination.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn build_copied_project(original: &Path, temporary: &Path, workspace: &Path) -> PathBuf {
    let copied_root = temporary.join("copied");
    let target_dir = workspace.join("target/mech-native/registry-tests");
    copy_tree(original, &copied_root);
    let manifest = copied_root.join("Cargo.toml");
    append_test_only_workspace_patch(&manifest, workspace);
    // Only the patched fixture consumes the workspace's offline cache. Start
    // from the resolution used to populate it. A fresh solve can reject the
    // only cached version of a transitive dependency after a registry yank.
    // Reconcile the new root and the path patches before the locked build.
    let lock = copied_root.join("Cargo.lock");
    if !lock.exists() {
        fs::copy(workspace.join("Cargo.lock"), lock).unwrap();
    }
    let metadata = Command::new("cargo")
        .args([
            "+nightly-2026-03-03",
            "metadata",
            "--offline",
            "--format-version",
            "1",
        ])
        .arg("--manifest-path")
        .arg(&manifest)
        .stdout(Stdio::null())
        .output()
        .unwrap();
    assert!(
        metadata.status.success(),
        "test-patched registry resolution failed: {}",
        String::from_utf8_lossy(&metadata.stderr),
    );
    let output = Command::new("cargo")
        .arg("+nightly-2026-03-03")
        .arg("build")
        .arg("--locked")
        .arg("--offline")
        .arg("--manifest-path")
        .arg(manifest)
        .arg("--target-dir")
        .arg(&target_dir)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "test-patched registry project failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    target_dir
}

fn synthetic_live_host_catalog() -> Arc<NativeHostCatalog> {
    fn planning_factory() -> mech_core::MResult<Box<dyn RuntimeHostFactory>> {
        Ok(Box::new(TestLiveHostFactory::native()?))
    }

    let mut catalog = NativeHostCatalog::new();
    catalog
        .insert_provider(NativeHostLinkage {
            provider: TEST_LIVE_PROVIDER,
            package: "mech-native-live-host-fixture",
            crate_name: "mech_native_live_host_fixture",
            cargo_features: &[],
            factory_path: "mech_native_live_host_fixture::TestLiveHostFactory::native",
            supported_targets: &[NativeTargetFamily::Unix, NativeTargetFamily::Windows],
            manifest: test_live_manifest,
            validate_settings,
            planning_factory,
        })
        .unwrap();
    Arc::new(catalog)
}

fn synthetic_live_runtime_config() -> NativeRuntimeConfig {
    NativeRuntimeConfig {
        runtime: RuntimeConfig::new("registry-synthetic-live"),
        actor_bootstrap: None,
        hosts: vec![HostInstanceConfig {
            name: TEST_LIVE_INSTANCE.to_owned(),
            provider: TEST_LIVE_PROVIDER.to_owned(),
            settings: empty_settings(),
        }],
        run_grants: vec![
            RunResourceGrantConfig {
                target: format!("{TEST_LIVE_INSTANCE}/{TEST_LIVE_CONTEXT}"),
                operations: vec!["read".to_owned()],
                paths: vec![TEST_LIVE_PATH.to_owned()],
            },
            RunResourceGrantConfig {
                target: format!("{TEST_LIVE_INSTANCE}/{TEST_LIVE_OUTPUT_CONTEXT}"),
                operations: vec!["write".to_owned()],
                paths: vec![
                    TEST_LIVE_TUPLE_PATH.to_owned(),
                    TEST_LIVE_RECORD_PATH.to_owned(),
                ],
            },
        ],
    }
}

fn append_test_only_workspace_patch(manifest: &Path, workspace: &Path) {
    let manifest_document = fs::read_to_string(manifest)
        .unwrap()
        .parse::<toml_edit::DocumentMut>()
        .unwrap();
    let dependencies = manifest_document
        .get("dependencies")
        .and_then(|item| item.as_table_like())
        .unwrap();
    let selected_packages = dependencies
        .iter()
        .filter_map(|(_, item)| {
            item.as_inline_table()
                .and_then(|specification| specification.get("package"))
                .and_then(|package| package.as_str())
        })
        .collect::<std::collections::BTreeSet<_>>();
    let mut patch = String::from("\n[patch.crates-io]\n");
    for (package, relative_path) in [
        ("mech-core", "src/core"),
        ("mech-engine", "src/engine"),
        ("mech-runtime", "src/runtime"),
        ("mech-syntax", "src/syntax"),
        ("mech-bytecode", "src/bytecode"),
        ("mech-math", "machines/math"),
        ("mech-compare", "machines/compare"),
        ("mech-logic", "machines/logic"),
        ("mech-range", "machines/range"),
        ("mech-matrix", "machines/matrix"),
        ("mech-set", "machines/set"),
        ("mech-string", "machines/string"),
        ("mech-stats", "machines/stats"),
        ("mech-combinatorics", "machines/combinatorics"),
        ("mech-terminal", "hosts/terminal"),
        ("mech-console", "hosts/console"),
        ("mech-time", "hosts/time"),
        ("mech-timer", "hosts/timer"),
        ("mech-scene", "hosts/scene"),
        ("mech-robot-arm", "hosts/robot-arm"),
        (
            "mech-native-live-host-fixture",
            "tests/fixtures/native-live-host",
        ),
    ] {
        if !selected_packages.contains(package) {
            continue;
        }
        let path = workspace.join(relative_path).display().to_string();
        patch.push_str(&format!(
            "{package} = {{ path = \"{}\" }}\n",
            path.replace('\\', "\\\\").replace('\"', "\\\"")
        ));
    }
    fs::OpenOptions::new()
        .append(true)
        .open(manifest)
        .unwrap()
        .write_all(patch.as_bytes())
        .unwrap();
}
