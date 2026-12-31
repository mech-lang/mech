use std::collections::{BTreeMap, btree_map::Entry};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use mech_core::MResult;
use serde_json::{Value as Json, json};
use sha2::{Digest, Sha256};

use super::super::build_error;
use super::Emission;
use super::config::{ProfilePins, SavedConfig};

const MANIFEST: &str = "manifest.json";

pub(super) struct SelectedProfile<'a> {
    bytes: Vec<u8>,
    compiler_sha256: &'a str,
    packaged_sha256: String,
}

pub(super) fn preflight(output: &Path) -> MResult<()> {
    match fs::symlink_metadata(output) {
        Ok(_) => {
            return build_error(format!(
                "refusing existing compact artifact destination {}",
                output.display()
            ));
        }
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => {
            return build_error(format!(
                "checking compact artifact destination {}: {err}",
                output.display()
            ));
        }
    }
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if !parent.is_dir() {
        return build_error(format!(
            "compact artifact output parent {} must be an existing directory",
            parent.display()
        ));
    }
    Ok(())
}

pub(super) fn write(
    output: &Path,
    bytecode: &[u8],
    config: &SavedConfig,
    emission: &Emission,
) -> MResult<()> {
    let selected = verify_selected_profiles(&config.pins, &emission.report)?;
    let descriptor = serialize(
        serde_json::to_vec(&emission.descriptor),
        "compact descriptor",
    )?;
    let report = serialize(
        serde_json::to_vec_pretty(&emission.report),
        "compact compiler report",
    )?;
    let mut files: BTreeMap<&str, &[u8]> = [
        ("program.o", emission.object.as_slice()),
        ("metadata.json", descriptor.as_slice()),
        ("program.mecb", bytecode),
        ("compiler.mcfg", config.text.as_bytes()),
        ("host-report.json", report.as_slice()),
        ("source-provenance.json", emission.provenance.as_slice()),
    ]
    .into_iter()
    .collect();
    files.extend(
        selected
            .iter()
            .map(|(&path, profile)| (path, profile.bytes.as_slice())),
    );
    let manifest = manifest(config, emission, &files, &selected)?;
    publish(output, &files, &manifest)
}

pub(super) fn serialize(result: serde_json::Result<Vec<u8>>, product: &str) -> MResult<Vec<u8>> {
    result
        .map_err(|err| format!("serializing {product}: {err}"))
        .or_else(build_error)
}

fn report_string<'a>(value: &'a Json, field: &str) -> MResult<&'a str> {
    value
        .get(field)
        .and_then(Json::as_str)
        .ok_or_else(|| format!("completed compiler report is missing `{field}`"))
        .or_else(build_error)
}

pub(super) fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub(super) fn compiler_sha256() -> MResult<String> {
    let path = std::env::current_exe()?;
    let mut hash = Sha256::new();
    File::open(&path)
        .and_then(|mut file| io::copy(&mut file, &mut hash))
        .map_err(|err| format!("hashing compiler executable {}: {err}", path.display()))
        .or_else(build_error)?;
    Ok(format!("{:x}", hash.finalize()))
}

pub(super) fn verify_selected_profiles<'a>(
    pins: &'a ProfilePins,
    report: &'a Json,
) -> MResult<BTreeMap<&'a str, SelectedProfile<'a>>> {
    let Some(rows) = report["configuration"]["resolved_profiles"].as_array() else {
        return build_error("completed compiler report is missing resolved profiles");
    };
    let mut selected = BTreeMap::new();
    for row in rows {
        let path = report_string(row, "path")?;
        let Some(pin) = pins.get(path) else {
            return build_error(format!("compiler selected undeclared profile `{path}`"));
        };
        let encoded: String = Path::new(path)
            .as_os_str()
            .as_encoded_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if report_string(row, "path_os_bytes_hex")? != encoded {
            return build_error(format!(
                "compiler selected undeclared OS path for profile `{}`",
                pin.relative
            ));
        }
        if let Some(kind) = row.get("error_kind") {
            return build_error(format!(
                "compiler could not read selected profile `{}` ({kind})",
                pin.relative
            ));
        }
        let observed = report_string(row, "sha256")?;
        if observed != pin.sha256 {
            return build_error(format!(
                "compiler-observed digest does not match the SHA-256 pin for `{}`",
                pin.relative
            ));
        }
        if let Entry::Vacant(entry) = selected.entry(pin.relative.as_str()) {
            let bytes = fs::read(path)
                .map_err(|err| {
                    format!(
                        "reading selected profile `{}` for packaging: {err}",
                        pin.relative
                    )
                })
                .or_else(build_error)?;
            let packaged = sha256(&bytes);
            if packaged != observed {
                return build_error(format!(
                    "selected profile `{}` changed after compilation",
                    pin.relative
                ));
            }
            entry.insert(SelectedProfile {
                bytes,
                compiler_sha256: observed,
                packaged_sha256: packaged,
            });
        }
    }
    Ok(selected)
}

fn manifest(
    config: &SavedConfig,
    emission: &Emission,
    files: &BTreeMap<&str, &[u8]>,
    selected: &BTreeMap<&str, SelectedProfile<'_>>,
) -> MResult<Vec<u8>> {
    let mut profiles = BTreeMap::new();
    for pin in config.pins.values() {
        let path = pin.relative.as_str();
        let mut row = json!({
            "path": path,
            "expected_sha256": pin.sha256,
            "status": "not_selected",
        });
        if let Some(profile) = selected.get(path) {
            row["status"] = json!("selected");
            row["compiler_sha256"] = json!(profile.compiler_sha256);
            row["packaged_sha256"] = json!(profile.packaged_sha256);
        }
        profiles.insert(path, row);
    }
    let files = files
        .iter()
        .map(|(path, contents)| {
            json!({
                "path": path,
                "bytes": contents.len(),
                "sha256": sha256(contents),
            })
        })
        .collect::<Vec<_>>();
    let configuration = &emission.report["configuration"];
    serialize(
        serde_json::to_vec_pretty(&json!({
            "schema": "mech.compact-artifact-package.v1",
            "kind": "experimental_compact_object",
            "scope": "experimental compact compiler diagnostic",
            "backend": "cranelift",
            "target_triple": report_string(&emission.report, "target_triple")?,
            "producer": {
                "package_version": env!("CARGO_PKG_VERSION"),
                "compiler_sha256": compiler_sha256()?,
            },
            "input": {
                "kind": emission.input_kind,
                "program_revision": emission.program_revision,
                "source_pairing": emission.source_pairing,
            },
            "compiler_config_sha256": sha256(config.text.as_bytes()),
            "configuration": {
                "raw_settings_sha256": report_string(configuration, "raw_settings_sha256")?,
                "typed_policy_sha256": report_string(configuration, "typed_policy_sha256")?,
                "resolved_profiles_sha256": report_string(configuration, "resolved_profiles_sha256")?,
                "sha256": report_string(configuration, "sha256")?,
            },
            "files": files,
            "profiles": profiles.into_values().collect::<Vec<_>>(),
        })),
        "compact artifact manifest",
    )
}

pub(super) fn publish(
    output: &Path,
    files: &BTreeMap<&str, &[u8]>,
    manifest: &[u8],
) -> MResult<()> {
    fs::create_dir(output)
        .map_err(|err| {
            format!(
                "creating new compact artifact directory {}: {err}",
                output.display()
            )
        })
        .or_else(build_error)?;
    let result = (|| {
        for (path, bytes) in files {
            write_new(output, path, bytes)?;
        }
        write_new(output, MANIFEST, manifest)
    })();
    if let Err(err) = result {
        let message = format!(
            "publishing compact artifact package {}: {err}",
            output.display()
        );
        return match fs::remove_dir_all(output) {
            Ok(()) => build_error(message),
            Err(cleanup) => build_error(format!("{message}. Cleanup also failed with {cleanup}")),
        };
    }
    Ok(())
}

fn write_new(output: &Path, relative: &str, contents: &[u8]) -> io::Result<()> {
    let path = output.join(relative);
    let result = (|| {
        let mut directory = output.to_path_buf();
        for part in Path::new(relative)
            .parent()
            .into_iter()
            .flat_map(Path::components)
        {
            directory.push(part);
            match fs::create_dir(&directory) {
                Ok(()) => {}
                Err(err)
                    if err.kind() == ErrorKind::AlreadyExists
                        && fs::symlink_metadata(&directory)?.file_type().is_dir() => {}
                Err(err) => return Err(err),
            }
        }
        File::create_new(&path)?.write_all(contents)
    })();
    result.map_err(|err| io::Error::new(err.kind(), format!("writing `{relative}`: {err}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_failure_removes_only_the_directory_created_for_this_invocation() {
        let root = tempfile::tempdir().unwrap();
        let keep = root.path().join("keep");
        fs::create_dir(&keep).unwrap();
        fs::write(keep.join("data"), b"existing").unwrap();
        let output = root.path().join("package");
        let files = BTreeMap::from([
            ("compiler.mcfg", b"profile".as_slice()),
            ("profiles/alias", b"first".as_slice()),
            ("profiles/alias/file", b"collision".as_slice()),
        ]);
        let error = publish(&output, &files, b"manifest").unwrap_err();
        assert!(error.display_message().contains("profiles/alias/file"));
        assert!(!output.exists());
        assert!(preflight(&keep).is_err());
        assert!(publish(&keep, &files, b"manifest").is_err());
        assert_eq!(fs::read(keep.join("data")).unwrap(), b"existing");
        assert!(preflight(&root.path().join("missing/package")).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn existing_output_symlinks_are_rejected_without_opening_the_target() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("package");
        let target = root.path().join("unrelated");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        assert!(preflight(&path).is_err());
        assert!(publish(&path, &BTreeMap::new(), b"manifest").is_err());
        assert!(!target.exists());
        fs::create_dir(&target).unwrap();
        fs::write(target.join("data"), b"existing").unwrap();
        assert!(preflight(&path).is_err());
        assert_eq!(fs::read(target.join("data")).unwrap(), b"existing");
        assert!(fs::symlink_metadata(path).unwrap().file_type().is_symlink());
    }
}
