//! Compile-time binding and packaging for the standalone Cranelift host.
use super::*;
use mech_gpu::native_artifact::ThinByteEntry;
use mech_runtime::{MechConfigDocument, run_resource_grant_path_allows};
use sha2::{Digest, Sha256};

#[path = "thin_sources.rs"]
mod sources;
use sources::MAIN;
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

#[cfg(mech_prebuilt_thin)]
#[path = "link_thin.rs"]
mod prebuilt;

pub(super) struct Target<'a> {
    pub directory: &'a Path,
    pub name: &'a str,
    #[cfg(mech_prebuilt_thin)]
    pub prebuilt: bool,
    #[cfg(mech_prebuilt_thin)]
    pub keep: bool,
    #[cfg(mech_prebuilt_thin)]
    pub workspace: Option<&'a Path>,
}

pub(super) fn generate(
    target: Target<'_>,
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    sources: Option<&mech_runtime::CanonicalCompilationSources>,
    config: &MechConfigDocument,
    limits: NativeCompileLimits,
) -> MResult<Option<PathBuf>> {
    let directory = target.directory;
    let name = target.name;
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
    // A small one-shot context can lend its validated stdin buffer
    // directly to a native entry. Larger streams continue into owned storage.
    let can_borrow = object.byte_entry.is_none()
        && bindings.iter().any(|binding| binding["target"] == "cli/stdin");
    let inline_input = can_borrow && object.value_slots <= sources::SMALL_SLOTS;
    fs::create_dir(directory)?;
    fs::write(directory.join("program.o"), &object.object)?;

    // The program object is immutable from here on. A retained project
    // needs the same object and grants, but the linker needs no Rust files.
    let export = |host: Option<&[u8]>| -> MResult<()> {
        let provenance = provenance(artifact, sources)?;
        let manifest = sources::manifest(name);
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
        let binding_record = serde_json::to_vec_pretty(&json!({
            "schema":"mech.canonical-thin-host-bindings.v1",
            "entry":entry, "program_revision":revision(artifact), "resources":bindings,
            "codegen": {
                "backend": "cranelift",
                "profile": if cfg!(feature = "thin-general") { "thin-general-indexed-v2" } else { "standard" },
                "object_sha256": format!("{:x}", Sha256::digest(&object.object)),
                "prebuilt_host_sha256": host.map(|bytes| format!("{:x}", Sha256::digest(bytes))),
            },
            "memory_layout":{"value_slots":object.value_slots, "output_lines":object.output_lines},
        })).map_err(native_error)?;
        let inputs = [
            ("src/main.rs", main.as_bytes()),
            ("Cargo.toml", manifest.as_bytes()),
            ("thin-bindings.json", binding_record.as_slice()),
            ("source-provenance.json", provenance.as_slice()),
        ];
        let mut pins = String::new();
        for (path, bytes) in std::iter::once(("program.o", object.object.as_slice()))
            .chain(inputs)
            .chain(sources::FILES.iter().copied())
        {
            use std::fmt::Write;
            writeln!(pins, "    ({path:?}, \"{:x}\"),", Sha256::digest(bytes))
                .expect("string writes succeed");
        }
        fs::create_dir(directory.join("src"))?;
        // program.o has already been written and pinned.
        for (path, bytes) in inputs.into_iter().chain(sources::FILES.iter().copied()) {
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
        )?;
        Ok(())
    };
    #[cfg(mech_prebuilt_thin)]
    if target.prebuilt {
        let try_frame = can_borrow && !inline_input
            && limits.max_stack_bytes >= NativeCompileLimits::default().max_stack_bytes;
        return prebuilt::link(directory, &object, inline_input, try_frame, |host| {
            if target.keep {
                export(Some(host))?;
                prebuilt::retain_lock(&CargoProjectPaths::new(directory), target.workspace, name)?;
            }
            Ok(())
        }).map(Some);
    }
    export(None)?;
    Ok(None)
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
