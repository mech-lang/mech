//! Compile-time binding and packaging for the standalone Cranelift host.
use super::*;
use mech_gpu::native_artifact::ThinByteEntry;
use mech_runtime::{MechConfigDocument, run_resource_grant_path_allows};
use sha2::{Digest, Sha256};

const MAIN: &str = include_str!("templates/thin_main.rs.in");
const FLOW: &str = include_str!("templates/thin_flow.rs.in");
const MATRIX: &str = include_str!("templates/thin_matrix.rs.in");
const SPARSE_MATRIX: &str = include_str!("templates/thin_sparse_matrix.rs.in");
const DENSE_SOLVE: &str = include_str!("../../engine/src/resident/numeric/dense_solve.rs");
const STRING_MAP: &str = include_str!("templates/thin_string_map.rs.in");
const SMALL_TABLE: &str = include_str!("templates/thin_small_table.rs.in");
const LINE_PREFIX: &str = include_str!("templates/thin_line_prefix.rs.in");
const TEXT: &str = include_str!("templates/thin_text.rs.in");
const TEXT_ROW: &str = include_str!("templates/thin_text_row.rs.in");
const TEXT_NUMBER: &str = include_str!("../../core/src/type_system/text_number.rs");
const PROCESS: &str = include_str!("templates/thin_process.rs.in");
const PACKED_TEXT_ROWS: &str = include_str!("../../engine/src/resident/packed_text_rows.rs");
const JOINED_ASCII_NEON: &str = include_str!("../../engine/src/intrinsics/joined_ascii_neon.rs");
const POSITIONAL: &str = include_str!("../../core/src/selector/positional.rs");
const TEXT_RADIX: &str = include_str!("../../engine/src/intrinsics/text_radix.rs");
const BUILD: &str = include_str!("templates/thin_build.rs.in");

fn bind_requirement(
    requirement: &ApplicationRequirement,
    grants: &[RunResourceGrantConfig],
) -> MResult<Json> {
    let ApplicationRequirement::Resource(resource) = requirement else {
        return build_error(format!(
            "thin host cannot bind host function {requirement:?}"
        ));
    };
    let target = match (
        resource.base_uri.as_str(),
        resource.context_name.as_str(),
        resource.path.as_str(),
        resource.operation.as_str(),
        resource.intent,
        resource.delivery,
    ) {
        (
            "cli://cli/stdin",
            "stdin",
            "text",
            "read",
            ResourceIntent::Read,
            ResourceDelivery::Live,
        ) => "cli/stdin",
        (
            "cli://cli/stdout",
            "stdout",
            "line",
            "write",
            ResourceIntent::Send,
            ResourceDelivery::Snapshot,
        ) => "cli/stdout",
        _ => return build_error(format!("unsupported thin host resource {resource:?}")),
    };
    for grant in grants
        .iter()
        .filter(|g| g.target == target && g.operations.contains(&resource.operation))
    {
        for path in &grant.paths {
            if run_resource_grant_path_allows(path, &resource.path)? {
                return Ok(
                    json!({"target":target,"operation":resource.operation,"path":resource.path}),
                );
            }
        }
    }
    build_error(format!(
        "missing build-time grant for {} on {}/{}",
        resource.operation, target, resource.path
    ))
}

fn validate_config(config: &MechConfigDocument) -> MResult<()> {
    let limits = &config.runtime.limits;
    let runtime_only = [
        limits.max_steps_per_turn,
        limits.max_output_elements,
        limits.max_retained_nodes,
        limits.max_output_bytes,
        limits.max_cloned_bytes,
        limits.max_temporary_bytes,
        limits.max_compute_work,
        limits.max_comparison_work,
        limits.max_turn_duration_ms,
        limits.max_memory_bytes,
        limits.max_tasks,
        limits.max_actors,
        limits.max_actor_mailbox_len,
        limits.max_in_memory_events,
    ];
    if runtime_only
        .iter()
        .flatten()
        .any(|limit| *limit != u64::MAX)
    {
        return build_error("finite runtime budgets require the managed host");
    }
    if config.runtime.resident_durability.is_some()
        || config.runtime.diagnostics != Default::default()
    {
        return build_error("resident durability and runtime diagnostics require the managed host");
    }
    for host in &config.hosts {
        if host.name == "cli"
            && (host.provider != "cli"
                || !matches!(&host.settings, mech_runtime::ConfigValue::Map(settings) if settings.is_empty()))
        {
            return build_error(
                "thin host requires the built-in cli provider and its default settings",
            );
        }
    }
    Ok(())
}

pub(super) fn generate(
    directory: &Path,
    name: &str,
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    provenance: &[u8],
    config: &MechConfigDocument,
    limits: NativeCompileLimits,
) -> MResult<()> {
    validate_config(config)?;
    let grants = config
        .run
        .as_ref()
        .map_or(&[][..], |run| run.grants.as_slice());
    let bindings = artifact
        .requirements()
        .iter()
        .map(|(_, requirement)| bind_requirement(requirement, grants))
        .collect::<MResult<Vec<_>>>()?;
    let object =
        mech_gpu::native_artifact::emit_thin_program_object_with_limits(artifact, catalog, limits)
            .map_err(native_error)?;
    // The Darwin host enters through libc and links core and alloc. Aborting
    // on a panic avoids an unwinder in that standalone process.
    let (platform, panic) = if cfg!(target_os = "macos") {
        (
            r#"[target.'cfg(target_os = "macos")'.dependencies]
libc = { version = "=0.2.189", default-features = false }

"#,
            "panic = \"abort\"\n",
        )
    } else {
        ("", "")
    };
    // Apple Silicon release hosts fit their support code in fewer executable
    // pages at opt-level 2. The linked Cranelift program is already compiled.
    let host_optimization = if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "opt-level = 2\n"
    } else {
        ""
    };
    let manifest = format!(
        r#"[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
unicode-segmentation = "=1.13.3"
hashbrown = "=0.15.5"
memchr = {{ version = "=2.8.3", default-features = false }}

[build-dependencies]
sha2 = "0.10"

{platform}[profile.release]
{panic}strip = "symbols"
lto = "fat"
codegen-units = 1
{host_optimization}"#
    );
    let main = format!(
        "{MAIN}\nconst VALUE_SLOTS: usize = {};\nconst OUTPUT_LINES: usize = {};\nconst INLINE_TEXT_SLOTS: usize = {};\nconst INLINE_TEXT_BYTES: usize = {};\nconst ASCII_SPAN_OWNER: u64 = {};\n",
        object.value_slots, object.output_lines, object.inline_text_slots,
        mech_gpu::native_artifact::ThinProgramObject::INLINE_TEXT_BYTES,
        mech_gpu::native_artifact::ThinProgramObject::ASCII_SPAN_OWNER
    );
    let entry = if object.byte_entry.is_some() {
        "mech_standalone_byte_entry"
    } else if object.direct_line {
        "mech_standalone_line_entry"
    } else {
        "mech_standalone_entry"
    };
    // A small one-shot context can lend its validated stdin buffer
    // directly to a native entry. Larger streams continue into owned storage.
    let inline_input = object.inline_ranked_input
        || (object.byte_entry.is_none()
            && object.value_slots <= 16
            && bindings.iter().any(|binding| binding["target"] == "cli/stdin"));
    let binding_record = serde_json::to_vec_pretty(&json!({
        "schema":"mech.canonical-thin-host-bindings.v1",
        "entry":entry, "program_revision":revision(artifact), "resources":bindings,
        "memory_layout":{"value_slots":object.value_slots, "output_lines":object.output_lines},
    })).map_err(native_error)?;
    let inputs = [
        ("program.o", object.object.as_slice()),
        ("src/main.rs", main.as_bytes()),
        ("src/text.rs", TEXT.as_bytes()),
        ("src/text_row.rs", TEXT_ROW.as_bytes()),
        ("src/text_number.rs", TEXT_NUMBER.as_bytes()),
        ("src/flow.rs", FLOW.as_bytes()),
        ("src/matrix.rs", MATRIX.as_bytes()),
        ("src/sparse_matrix.rs", SPARSE_MATRIX.as_bytes()),
        ("src/dense_solve.rs", DENSE_SOLVE.as_bytes()),
        ("src/string_map.rs", STRING_MAP.as_bytes()),
        ("src/small_table.rs", SMALL_TABLE.as_bytes()),
        ("src/line_prefix.rs", LINE_PREFIX.as_bytes()),
        ("src/process.rs", PROCESS.as_bytes()),
        ("src/positional.rs", POSITIONAL.as_bytes()),
        ("src/text_radix.rs", TEXT_RADIX.as_bytes()),
        ("src/packed_text_rows.rs", PACKED_TEXT_ROWS.as_bytes()),
        ("src/joined_ascii_neon.rs", JOINED_ASCII_NEON.as_bytes()),
        ("Cargo.toml", manifest.as_bytes()),
        ("thin-bindings.json", binding_record.as_slice()),
        ("source-provenance.json", provenance),
    ];
    let mut pins = String::new();
    for (path, bytes) in inputs {
        use std::fmt::Write;
        writeln!(pins, "    ({path:?}, \"{:x}\"),", Sha256::digest(bytes))
            .expect("string writes succeed");
    }
    fs::create_dir(directory)?;
    fs::create_dir(directory.join("src"))?;
    for (path, bytes) in inputs {
        fs::write(directory.join(path), bytes)?;
    }
    fs::write(
        directory.join("build.rs"),
        BUILD
            .replace("@INPUT_PINS@", &pins)
            .replace("@BYTE_ENTRY@", if object.byte_entry.is_some() { "true" } else { "false" })
            .replace("@DIRECT_LINE@", if object.direct_line { "true" } else { "false" })
            .replace("@BYTE_FALLBACK@", if object.byte_entry == Some(ThinByteEntry::CanMiss) { "true" } else { "false" })
            .replace("@INLINE_INPUT@", if inline_input { "true" } else { "false" })
            .replace("@INLINE_RANKED_INPUT@", if object.inline_ranked_input { "true" } else { "false" }),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ApplicationRequirement {
        ApplicationRequirement::Resource(ExecutionResourceRequest {
            base_uri: "cli://cli/stdin".into(),
            context_name: "stdin".into(),
            path: "text".into(),
            operation: "read".into(),
            intent: ResourceIntent::Read,
            delivery: ResourceDelivery::Live,
        })
    }

    #[test]
    fn thin_grants_bind_exact_resource_and_match_canonical_scope() {
        let grant = RunResourceGrantConfig {
            target: "cli/stdin".into(),
            operations: vec!["read".into()],
            paths: vec!["*".into()],
        };
        let request = input();
        assert!(bind_requirement(&request, &[]).is_err());
        assert_eq!(
            bind_requirement(&request, std::slice::from_ref(&grant)).unwrap()["path"],
            "text"
        );
        let wrong_path = RunResourceGrantConfig {
            paths: vec!["other".into()],
            ..grant.clone()
        };
        assert!(bind_requirement(&request, &[wrong_path]).is_err());
        let mut other = input();
        if let ApplicationRequirement::Resource(resource) = &mut other {
            resource.base_uri = "other://cli/stdin".into();
        }
        assert!(bind_requirement(&other, &[grant]).is_err());
    }
}
