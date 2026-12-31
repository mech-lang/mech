//! Static packaging for a checked two-loan module.
use super::{
    BuildOptions, CliOutcome, PreparedBuildInput, PreparedBuildOrigin, SavedConfig, build_error,
    package, prepare_build_input, provenance,
};
use mech_build::{
    CargoInvocation, GeneratedDependency, NativeProjectManifest,
    render_native_static_library_manifest,
};
use mech_core::MResult;
use mech_gpu::native_artifact::{
    CheckedCompactObject, NativeCompilationReport, emit_checked_compact_library_object,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const ALLOCATOR_SOURCE: &str = "vendor/mimalloc";
const OWNER_RECORDS: &str = "12";
const ALLOCATOR_FLAGS: &[&str] = &["-O3", "-DNDEBUG", "-DMI_STATIC_LIB"];
const LINK_FLAGS: &[&str] = &["-liconv", "-lresolv"];

const LIMITS_FILE: &str = "native-compile-limits.json";

struct LimitsSnapshot {
    bytes: Vec<u8>,
    parsed: mech_gpu::native_artifact::NativeCompileLimits,
}
impl LimitsSnapshot {
    fn read(path: &Path) -> MResult<Self> {
        let bytes = fs::read(path)?;
        let parsed = super::super::cranelift::parse_compile_limits(&bytes)?;
        Ok(Self { bytes, parsed })
    }
}

type PackageFiles<'a> = BTreeMap<&'a str, &'a [u8]>;

fn assemble_files<'a>(
    mut files: PackageFiles<'a>,
    limits: &'a LimitsSnapshot,
) -> (PackageFiles<'a>, BTreeMap<&'a str, String>) {
    files.insert(LIMITS_FILE, limits.bytes.as_slice());
    let digests = files
        .iter()
        .map(|(&path, bytes)| (path, package::sha256(bytes)))
        .collect();
    (files, digests)
}

fn emit_with_limits<T>(
    limits: &LimitsSnapshot,
    emit: impl FnOnce(mech_gpu::native_artifact::NativeCompileLimits) -> T,
) -> T {
    emit(limits.parsed)
}

struct CheckedModule {
    object: CheckedCompactObject,
    limits: LimitsSnapshot,
    source: String,
    provenance: Vec<u8>,
    report: Value,
    report_bytes: Vec<u8>,
    input_index: usize,
    ports: Vec<String>,
    profiles: BTreeMap<String, Value>,
    profile_files: BTreeMap<String, Vec<u8>>,
}

impl CheckedModule {
    fn binding(&self) -> Value {
        let c = self.object.contract();
        let runtime_abi: String = c.runtime_abi().iter().map(|b| format!("{b:02x}")).collect();
        json!({
            "symbol": self.object.module_symbol(), "sha256": package::sha256(self.object.object_bytes()),
            "transport_version": 2, "contract_version": c.format_version(),
            "work_policy": c.work_policy_version(), "runtime_abi_sha256": runtime_abi,
            "fixed_work": c.fixed_work(), "mutation_sites": c.append_site_count(),
            "native_stack_bytes": c.native_stack_bytes(), "source_ports": self.ports,
            "input_index": self.input_index, "prefix_index": 1 - self.input_index,
        })
    }

    fn inputs(&self, saved: &SavedConfig) -> Value {
        json!({
            "source_sha256": package::sha256(self.source.as_bytes()),
            "config_sha256": package::sha256(saved.text.as_bytes()),
            "limits_sha256": package::sha256(&self.limits.bytes),
            "profiles": self.profiles,
        })
    }
}

fn checked_module(
    prepared: &PreparedBuildInput,
    saved: &SavedConfig,
    limits_path: &Path,
    name: &str,
) -> MResult<CheckedModule> {
    let PreparedBuildOrigin::CanonicalSource {
        _artifact: artifact,
        _sources: sources,
        ..
    } = &prepared.origin
    else {
        return build_error("compact library builds require retained canonical source");
    };
    let limits = LimitsSnapshot::read(limits_path)?;
    let mut report = NativeCompilationReport::default();
    let object = emit_with_limits(&limits, |parsed| {
        emit_checked_compact_library_object(
            artifact,
            sources.function_catalog(),
            &saved.compiler,
            parsed,
            name,
            Some(&mut report),
        )
    });
    let report = report.json(&Value::Null);
    let object = match object {
        Ok(object) => object,
        Err(err) => {
            if !report["checked_admission_inventory"].is_null() {
                eprintln!(
                    "[Checked admission inventory] {}",
                    report["checked_admission_inventory"]
                );
            }
            return build_error(format!(
                "compiling checked compact library module {name}: {err}"
            ));
        }
    };
    let ports: Vec<_> = artifact
        .inputs()
        .iter()
        .map(|p| mech_engine::decode_source_input_name(&p.name).unwrap_or_else(|| p.name.clone()))
        .collect();
    let [a, b] = ports.as_slice() else {
        return build_error("compact library expects two source inputs");
    };
    let input_index = match (a.as_str(), b.as_str()) {
        ("input", "output") => 0,
        ("output", "input") => 1,
        _ => return build_error("compact library expects the input and output source ports"),
    };
    let selected = package::verify_selected_profiles(&saved.pins, &report)?;
    let mut profile_files = BTreeMap::new();
    let mut profiles = BTreeMap::new();
    for (path, pin) in &saved.pins {
        let bytes = fs::read(path)?;
        if package::sha256(&bytes) != pin.sha256 {
            return build_error(format!("unverified saved profile {}", pin.relative));
        }
        profile_files.insert(pin.relative.clone(), bytes);
        profiles.insert(pin.relative.clone(), json!({
            "sha256": pin.sha256,
            "status": if selected.contains_key(pin.relative.as_str()) { "resolved" } else { "not_selected" },
        }));
    }
    let source = sources
        .roots()
        .first()
        .expect("prepared source root")
        .document()
        .source()
        .to_contiguous_string();
    let provenance = provenance(artifact, Some(sources))?;
    let report_bytes = package::serialize(
        serde_json::to_vec_pretty(&report),
        "checked compiler report",
    )?;
    Ok(CheckedModule {
        object,
        limits,
        source,
        provenance,
        report,
        report_bytes,
        input_index,
        ports,
        profiles,
        profile_files,
    })
}

type Entries = BTreeMap<u32, (CheckedModule, SavedConfig)>;

fn render_binding(
    name: &str,
    default: &CheckedModule,
    primary: u32,
    entries: &Entries,
) -> (String, String) {
    let mut declarations = String::new();
    let mut cells = String::new();
    let mut arms = String::new();
    for (id, (module, _)) in entries {
        let symbol = module.object.module_symbol();
        let input = module.input_index;
        let prefix = 1 - input;
        declarations.push_str(&format!("static {symbol}: NativeCompactModule;\n"));
        cells.push_str(&format!("static ENTRY_{id}: OnceLock<Option<LinkedCompactProgram>> = OnceLock::new();\n"));
        arms.push_str(&format!("{id} => (&{symbol}, &ENTRY_{id}, [{input}, {prefix}]),\n"));
    }
    let runtime = include_str!("library_runtime.rs")
        .replace("PACKAGE_LEVELS", if entries.is_empty() { "any()" } else { "all()" })
        .replace("PACKAGE_DEFAULT_ID", &primary.to_string())
        .replace("// PACKAGE_EXTRA_MODULE", &declarations)
        .replace("// PACKAGE_EXTRA_CELLS", &cells)
        .replace("// PACKAGE_LEVEL_ARM", &arms)
        .replace("MODULE_SYMBOL", default.object.module_symbol())
        .replace("INPUT_INDEX", &default.input_index.to_string())
        .replace("PREFIX_INDEX", &(1 - default.input_index).to_string());
    let mut header = include_str!("library.h").to_owned();
    if !entries.is_empty() {
        header = header.replace("/* PACKAGE_LEVEL_CONSTRUCTOR */",
            "PACKAGE_NAME_status_v1 PACKAGE_NAME_context_create_level_v1(uint32_t level, uint64_t work_per_call,
    uint64_t live_memory_bytes, uint64_t native_stack_bytes, PACKAGE_NAME_context_v1 **out);");
    }
    (
        header
            .replace("PACKAGE_MACRO", &name.to_ascii_uppercase())
            .replace("PACKAGE_NAME", name),
        runtime.replace("PACKAGE_NAME", name),
    )
}

pub(super) fn build(
    options: &BuildOptions,
    prepared: &PreparedBuildInput,
    saved: &SavedConfig,
    output: &Path,
) -> MResult<CliOutcome> {
    if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return build_error("compact static-library packaging currently supports Apple arm64");
    }
    let name = Path::new(&options.paths[0])
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .enumerate()
            .all(|(i, b)| b.is_ascii_alphabetic() || b == b'_' || i != 0 && b.is_ascii_digit())
    {
        return build_error("compact library source basename must be a C identifier");
    }
    let limits_path = options
        .native_compile_limits
        .as_deref()
        .expect("validated library limits");
    let default = checked_module(prepared, saved, limits_path, name)?;
    let primary = options.library.default.unwrap_or_default();
    let mut entries = Entries::new();
    for (&id, [source, config, limits]) in &options.library.entries {
        let saved = SavedConfig::load(Path::new(config))?;
        let mut entry = options.clone();
        entry.paths = vec![source.clone()];
        entry.compiler_config = Some(config.into());
        entry.native_compile_limits = Some(limits.into());
        entry.library = Default::default();
        let mut symbol = format!("entry_{id}");
        if symbol == name {
            symbol.insert(0, '_');
        }
        let (prepared, _) = prepare_build_input(&entry, &symbol, 0, true)?;
        let module = checked_module(&prepared, &saved, Path::new(limits), &symbol)?;
        entries.insert(id, (module, saved));
    }
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let allocator = workspace.join(ALLOCATOR_SOURCE);
    let work = tempfile::tempdir()?;
    let (header, runtime) = render_binding(name, &default, primary, &entries);
    let linked = archive(
        work.path(),
        &workspace,
        &allocator,
        name,
        &runtime,
        &header,
        default.object.object_bytes(),
        primary,
        &entries,
    )?;
    let license = fs::read(allocator.join("LICENSE"))?;
    let docs = options.library.docs.as_ref().map(|[notices, guide]| {
        Ok::<_, std::io::Error>((fs::read(notices)?, fs::read(guide)?))
    }).transpose()?;
    let example = format!(
        "# Linking the {name} static library

cc -std=c11 -Iinclude consumer.c lib/lib{name}.a {} -o consumer

See the C header for the versioned entry points.
",
        LINK_FLAGS.join(" "),
    );
    let lib_name = format!("lib/lib{name}.a");
    let header_name = format!("include/{name}.h");
    let product_source = format!("source/{name}.mec");
    let mut files: BTreeMap<&str, &[u8]> = [
        (lib_name.as_str(), linked.bytes.as_slice()),
        (header_name.as_str(), header.as_bytes()),
        (product_source.as_str(), default.source.as_bytes()),
        ("compiler.mcfg", saved.text.as_bytes()),
        ("source-provenance.json", default.provenance.as_slice()),
        (
            "checked-compiler-report.json",
            default.report_bytes.as_slice(),
        ),
        ("licenses/mimalloc.txt", license.as_slice()),
        ("build/Cargo.toml", linked.manifest.as_bytes()),
        ("build/Cargo.lock", linked.lockfile.as_slice()),
        ("build/src/lib.rs", runtime.as_bytes()),
        ("build/binding-link-map.txt", linked.link_map.as_slice()),
        ("README.md", example.as_bytes()),
    ]
    .into_iter()
    .collect();
    if let Some((notices, guide)) = &docs {
        files.insert("licenses/source-notices.md", notices.as_slice());
        files.insert("CONSUMER.md", guide.as_slice());
    }
    files.extend(
        default
            .profile_files
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.as_slice())),
    );

    let mut entry_files = BTreeMap::new();
    if !entries.is_empty() {
        files.insert("build/program.o", default.object.object_bytes());
    }
    for (id, (module, config)) in &entries {
        for (path, bytes) in [
            ("program.o", module.object.object_bytes()),
            ("source.mec", module.source.as_bytes()),
            ("compiler.mcfg", config.text.as_bytes()),
            (LIMITS_FILE, module.limits.bytes.as_slice()),
            ("source-provenance.json", module.provenance.as_slice()),
            ("checked-compiler-report.json", module.report_bytes.as_slice()),
        ] {
            entry_files.insert(format!("levels/{id}/{path}"), bytes);
        }
        for (path, bytes) in &module.profile_files {
            entry_files.insert(format!("levels/{id}/{path}"), bytes.as_slice());
        }
    }
    files.extend(entry_files.iter().map(|(path, &bytes)| (path.as_str(), bytes)));
    let (files, hashes) = assemble_files(files, &default.limits);
    let mut manifest = json!({
        "schema": "mech.compact-library-package.v1",
        "library": name,
        "sources": {"program": product_source, "pairing": super::RETAINED_SOURCE_PAIRING},
        "compiler_sha256": package::compiler_sha256()?,
        "target": default.report["target_triple"],
        "module": default.binding(),
        "runtime": {"toolchain":mech_build::NATIVE_RUST_TOOLCHAIN, "features":["canonical-native-program-runtime"],
            "inline_owner_records":12, "unmerged_archive_sha256": linked.runtime_sha256,
            "allocator":{"name":"mimalloc", "version":"2.1.7", "revision":"8c532c32c3c96e5ba1f2283e032f69ead8add00f",
            "c_flags": ALLOCATOR_FLAGS, "c_compiler": linked.cc, "object_sha256": linked.allocator_sha256,
            "source_sha256": file_hashes(&allocator)?}},
        "link_flags": LINK_FLAGS,
        "profiles": default.profiles,
        "files_sha256": hashes,
    });
    if !entries.is_empty() {
        manifest["schema"] = "mech.compact-library-package.v2".into();
        manifest["archive_sha256"] = package::sha256(&linked.bytes).into();
        manifest["default_level"] = primary.into();
        let mut levels = serde_json::Map::new();
        levels.insert(primary.to_string(), json!({
            "module": default.binding(), "inputs": default.inputs(saved), "object": "build/program.o",
        }));
        for (id, (module, config)) in &entries {
            levels.insert(id.to_string(), json!({
                "module": module.binding(), "inputs": module.inputs(config),
                "object": format!("levels/{id}/program.o"),
            }));
        }
        manifest["levels"] = levels.into();
    }
    let bytes = package::serialize(
        serde_json::to_vec_pretty(&manifest),
        "compact library manifest",
    )?;
    package::publish(output, &files, &bytes)?;
    println!(
        "[Output] Checked compact library written to {}",
        output.display()
    );
    Ok(CliOutcome::success())
}

fn execute(command: &mut Command, purpose: &str) -> MResult<Output> {
    let result = command.output()?;
    if !result.status.success() {
        return build_error(format!(
            "{purpose} failed ({})\n{}\n{}",
            result.status,
            String::from_utf8_lossy(&result.stderr),
            String::from_utf8_lossy(&result.stdout)
        ));
    }
    Ok(result)
}

struct LibraryArchive {
    bytes: Vec<u8>,
    manifest: String,
    lockfile: Vec<u8>,
    link_map: Vec<u8>,
    runtime_sha256: String,
    allocator_sha256: String,
    cc: String,
}

fn archive(
    work: &Path,
    workspace: &Path,
    allocator: &Path,
    name: &str,
    runtime: &str,
    header: &str,
    object: &[u8],
    primary: u32,
    entries: &Entries,
) -> MResult<LibraryArchive> {
    let manifest_path = work.join("Cargo.toml");
    let package_name = "mech-compact-library-host";
    let manifest = render_native_static_library_manifest(
        &NativeProjectManifest::new(
            package_name,
            package_name,
            vec![
                GeneratedDependency::workspace(
                    "mech-core",
                    "mech_core",
                    "src/core",
                    [] as [&str; 0],
                )?,
                GeneratedDependency::workspace(
                    "mech-gpu",
                    "mech_gpu",
                    "hosts/gpu",
                    ["canonical-native-program-runtime"],
                )?,
            ],
        )?,
        work,
        workspace,
    )?;
    fs::create_dir(work.join("src"))?;
    fs::write(&manifest_path, &manifest)?;
    fs::copy(workspace.join("Cargo.lock"), work.join("Cargo.lock"))?;
    fs::write(work.join("src/lib.rs"), runtime)?;
    fs::write(work.join("program.o"), object)?;
    for (id, (module, _)) in entries {
        fs::write(work.join(format!("entry_{id}.o")), module.object.object_bytes())?;
    }
    fs::write(work.join(format!("{name}.h")), header)?;
    execute(
        &mut CargoInvocation::resolve_lockfile(&manifest_path, true)
            .with_current_dir(work)
            .command(),
        "resolving runtime lockfile",
    )?;
    let cargo =
        CargoInvocation::build_static_library(&manifest_path, package_name, work.join("target"))?
            .with_current_dir(work);
    let result = execute(
        cargo
            .command()
            .env("MECH_INLINE_OWNER_RECORDS", OWNER_RECORDS)
            .env("CARGO_BUILD_JOBS", "1"),
        "building runtime-only archive",
    )?;
    let mut runtime_seen = false;
    for row in result
        .stdout
        .split(|&b| b == b'\n')
        .filter(|line| !line.is_empty())
    {
        let message: Value = serde_json::from_slice(row).or_else(|e| build_error(e.to_string()))?;
        if message["reason"] != "compiler-artifact" {
            continue;
        }
        if let Some(crate_name) = message["target"]["name"].as_str() {
            if crate_name == "mech_syntax" || crate_name.starts_with("cranelift_") {
                return build_error(format!(
                    "compiler dependency {crate_name} in the library runtime"
                ));
            }
            if crate_name == "mech_gpu" {
                runtime_seen = message["features"].as_array().is_some_and(|v| {
                    v.iter()
                        .any(|feature| feature == "canonical-native-program-runtime")
                        && !v
                            .iter()
                            .any(|feature| feature == "canonical-native-program")
                });
            }
        }
    }
    if !runtime_seen {
        return build_error("runtime-only dependency was absent");
    }
    let cc = execute(
        Command::new("cc").arg("--version"),
        "identifying the C compiler",
    )?;
    execute(
        Command::new("cc")
            .current_dir(work)
            .args(ALLOCATOR_FLAGS)
            .arg("-I")
            .arg(allocator.join("include"))
            .arg("-c")
            .arg(allocator.join("src/static.c"))
            .args(["-o", "allocator.o"]),
        "building pinned allocator",
    )?;
    let archive = format!("lib{name}.a");
    let runtime_archive = "target/release/libmech_compact_library_host.a";
    let mut link = Command::new("libtool");
    link.current_dir(work).args([
        "-static",
        "-o",
        &archive,
        runtime_archive,
        "allocator.o",
        "program.o",
    ]);
    for id in entries.keys() {
        link.arg(format!("entry_{id}.o"));
    }
    execute(&mut link, "assembling checked library")?;
    let mut verify = format!(
        "#include \"{name}.h\"\nint main(void) {{ {name}_context_v1 *ctx; {name}_status_v1 status = {name}_context_create_v1(1, 1, 1, &ctx); if (status.class_code) return 1; {name}_context_destroy_v1(ctx);\n"
    );
    if !entries.is_empty() {
        for id in std::iter::once(&primary).chain(entries.keys()) {
            verify.push_str(&format!(
                "status = {name}_context_create_level_v1({id}u, 1, 1, 1, &ctx); if (status.class_code) return 2; {name}_context_destroy_v1(ctx);\n"
            ));
        }
    }
    verify.push_str("return 0; }\n");
    fs::write(work.join("verify.c"), verify)?;
    execute(
        Command::new("cc")
            .current_dir(work)
            .args(["-std=c11", "verify.c", &archive])
            .args(LINK_FLAGS)
            .args(["-Wl,-map,binding-link-map.txt", "-o", "verify"]),
        "linking the C binding check",
    )?;
    execute(
        &mut Command::new(work.join("verify")),
        "checking linked module identity",
    )?;
    Ok(LibraryArchive {
        bytes: fs::read(work.join(&archive))?,
        manifest,
        lockfile: fs::read(work.join("Cargo.lock"))?,
        link_map: fs::read(work.join("binding-link-map.txt"))?,
        runtime_sha256: package::sha256(&fs::read(work.join(runtime_archive))?),
        allocator_sha256: package::sha256(&fs::read(work.join("allocator.o"))?),
        cc: String::from_utf8_lossy(&cc.stdout).trim().to_owned(),
    })
}

fn file_hashes(root: &Path) -> MResult<BTreeMap<PathBuf, String>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file() {
                files.insert(
                    entry
                        .path()
                        .strip_prefix(root)
                        .expect("allocator tree")
                        .to_owned(),
                    package::sha256(&fs::read(entry.path())?),
                );
            } else {
                return build_error("non-regular input in the pinned allocator tree");
            }
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_used_for_emission_and_publication_share_one_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(LIMITS_FILE);
        let limits = include_bytes!("../../../../libraries/mechdeflate/native-compile-limits.json");
        fs::write(&path, limits).unwrap();
        let snapshot = LimitsSnapshot::read(&path).unwrap();
        let replacement = String::from_utf8(limits.to_vec())
            .unwrap()
            .replace("16384", "8192");
        fs::write(&path, replacement).unwrap();
        assert_eq!(
            emit_with_limits(&snapshot, |parsed| parsed.max_nodes),
            16384
        );
        assert_eq!(LimitsSnapshot::read(&path).unwrap().parsed.max_nodes, 8192);
        let (files, digests) = assemble_files(
            BTreeMap::from([("compiler.mcfg", b"saved policy".as_slice())]),
            &snapshot,
        );
        assert_eq!(files[LIMITS_FILE], limits);
        assert_eq!(files["compiler.mcfg"], b"saved policy");
        let manifest = serde_json::to_vec(&json!({"files_sha256":digests})).unwrap();
        let destination = dir.path().join("package");
        package::publish(&destination, &files, &manifest).unwrap();
        assert_eq!(fs::read(destination.join(LIMITS_FILE)).unwrap(), limits);
        let published: Value =
            serde_json::from_slice(&fs::read(destination.join("manifest.json")).unwrap()).unwrap();
        assert_eq!(
            published["files_sha256"][LIMITS_FILE],
            package::sha256(limits)
        );
        fs::write(&path, b"invalid").unwrap();
        assert!(LimitsSnapshot::read(&path).is_err());
    }
}
