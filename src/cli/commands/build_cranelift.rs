//! Public canonical AOT adapter; no source-native frontend or execution fallback.
use super::*;
#[path = "build_thin.rs"]
mod thin;
use mech_build::{CargoProjectPaths, build_linked_native_host, generate_cargo_project_lockfile};
use mech_engine::{ProgramArtifact, decode_program_artifact_bytecode_v1};
use mech_gpu::native_artifact::{
    GeneratedLinkedApplication, NativeCompileLimits,
    generate_linked_hosted_program_application_with_limits,
    validate_linked_application_binary_name,
};
use serde_json::{Value as Json, json};

fn native_error(error: impl std::fmt::Debug) -> MechError {
    MechError::new(
        GenericError {
            msg: format!("canonical native build: {error:?}"),
        },
        None,
    )
}
fn validate_options(options: &BuildOptions) -> MResult<()> {
    if options.emit != BuildEmit::Native || options.target.is_some() {
        return build_error(
            "canonical Cranelift emits native applications for the current host only; use --emit native without --target",
        );
    }
    if options.native_scalar || options.native_loop_fma {
        return build_error(
            "--scalar and --fp-contract-loop are unsupported by canonical Cranelift builds",
        );
    }
    if options.backend == BuildBackend::Thin && (options.config_path.is_none() || options.no_config) {
        return build_error(
            "--host thin requires explicit build-time permissions in --config FILE",
        );
    }
    if options.debug || options.trace {
        return build_error("canonical Cranelift builds do not support --debug or --trace");
    }
    if options.backend == BuildBackend::Cranelift && options.config_path.is_some() {
        return build_error(
            "the managed Cranelift host accepts runtime configuration through its launch JSON",
        );
    }
    Ok(())
}
pub(super) const RETAINED_SOURCE_PAIRING: &str = "retained-canonical-compilation";
pub(super) const UNPAIRED_BYTECODE: &str = "source-unpaired-bytecode";

pub(super) fn revision(artifact: &ProgramArtifact) -> String {
    artifact
        .revision()
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn source_record(source: &mech_runtime::CanonicalCompilationSource) -> Json {
    let document = source.document();
    json!({
        "canonical_uri": source.canonical_uri(),
        "document_revision": document.source().revision().0,
        "nominal_origin_canonical_bytes": document.nominal_origin().map(|origin| origin.canonical_bytes()),
        "nominal_package_id": document.nominal_package_id(),
        "source_utf8_bytes": document.source().to_contiguous_string().into_bytes(),
    })
}
pub(super) fn provenance(
    artifact: &ProgramArtifact,
    sources: Option<&mech_runtime::CanonicalCompilationSources>,
) -> MResult<Vec<u8>> {
    let (pairing, roots, dependencies) = match sources {
        Some(sources) => (
            RETAINED_SOURCE_PAIRING,
            sources
                .roots()
                .iter()
                .map(source_record)
                .collect::<Vec<_>>(),
            sources
                .dependencies()
                .iter()
                .map(source_record)
                .collect::<Vec<_>>(),
        ),
        None => (UNPAIRED_BYTECODE, Vec::new(), Vec::new()),
    };
    serde_json::to_vec_pretty(&json!({
        "schema": "mech.canonical-native-build-provenance.v1",
        "provenance_only": true,
        "source_pairing": pairing,
        "program_revision": revision(artifact),
        "roots": roots,
        "dependencies": dependencies,
    }))
    .map_err(native_error)
}
pub(super) fn compile_limits(path: Option<&Path>) -> MResult<NativeCompileLimits> {
    match path {
        None => Ok(NativeCompileLimits::default()),
        Some(path) => parse_compile_limits(&fs::read(path)?),
    }
}
pub(super) fn parse_compile_limits(bytes: &[u8]) -> MResult<NativeCompileLimits> {
    serde_json::from_slice(bytes).map_err(native_error)
}

pub(super) fn with_prepared_artifact<T>(
    prepared: &PreparedBuildInput,
    generate: impl FnOnce(
        &ProgramArtifact,
        &FunctionCatalog,
        Option<&mech_runtime::CanonicalCompilationSources>,
    ) -> MResult<T>,
) -> MResult<T> {
    match &prepared.origin {
        PreparedBuildOrigin::CanonicalSource {
            _artifact: artifact,
            _sources: sources,
            ..
        } => generate(
            artifact,
            sources.function_catalog(),
            Some(sources),
        ),
        PreparedBuildOrigin::SourceUnpairedBytecode => {
            let artifact =
                decode_program_artifact_bytecode_v1(&prepared.bytecode).map_err(native_error)?;
            generate(
                &artifact,
                &mech_stdlib::source_catalog(),
                None,
            )
        }
    }
}

fn generate(
    prepared: &PreparedBuildInput,
    workspace: &Path,
    directory: &Path,
    name: &str,
    limits: NativeCompileLimits,
) -> MResult<GeneratedLinkedApplication> {
    with_prepared_artifact(prepared, |artifact, catalog, sources| {
        generate_linked_hosted_program_application_with_limits(
            workspace, directory, name, artifact, catalog, &provenance(artifact, sources)?, limits,
        )
        .map_err(native_error)
    })
}
fn copy_project(source: &Path, destination: &Path) -> MResult<()> {
    fs::create_dir(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_project(&entry.path(), &destination.join(entry.file_name()))?;
        } else if kind.is_file() {
            copy_exact_file(&entry.path(), &destination.join(entry.file_name()))?;
        } else {
            return build_error("refusing nonregular entry in generated canonical Cargo project");
        }
    }
    Ok(())
}
#[path = "build_numeric_host.rs"]
mod numeric_host;

pub(super) fn run(options: BuildOptions) -> MResult<CliOutcome> {
    validate_options(&options)?;
    let bytecode_count = validate_build_bytecode_inputs(&options.paths)?;
    let name = options
        .name
        .clone()
        .unwrap_or_else(|| inferred_binary_name(&options.paths[0]));
    validate_linked_application_binary_name(&name).map_err(|error| native_error(format!(
        "canonical linked binary names must be 1..64 ASCII letters/digits/hyphens, starting with a letter: {error}"
    )))?;
    let release = options.profile == BuildProfile::Release;
    let prebuilt = cfg!(mech_prebuilt_thin) && options.backend == BuildBackend::Thin && release;
    // A distributed compiler need not have its original checkout on disk.
    let workspace = match &options.workspace_root {
        Some(dir) => dir.canonicalize()?,
        None if prebuilt => PathBuf::new(),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).canonicalize()?,
    };
    let output = options
        .output_path
        .clone()
        .unwrap_or_else(|| default_output_path(NativeEmit::Native, &name));
    let kept_project = if options.keep_project {
        let destination = project_output_path(&output);
        refuse_existing_project_output(&destination)?;
        Some(destination)
    } else {
        None
    };
    // Preserve collision rejection before compilation, Object emission or writes.
    let limits = compile_limits(options.native_compile_limits.as_deref())?;
    if options.backend == BuildBackend::Compact {
        return numeric_host::build(options, &name, bytecode_count, &output, kept_project, limits);
    }
    let (prepared, configuration) = prepare_build_input(&options, &name, bytecode_count, true)?;
    let temporary = tempfile::Builder::new()
        .prefix("mech-canonical-aot-")
        .tempdir()?;
    let project = temporary.path().join("app");
    let linked = if options.backend == BuildBackend::Thin {
        let config = configuration
            .as_ref()
            .ok_or_else(|| native_error("missing explicit thin host config"))?;
        with_prepared_artifact(&prepared, |artifact, catalog, sources| {
            thin::generate(
                thin::Target {
                    directory: &project,
                    name: &name,
                    #[cfg(mech_prebuilt_thin)]
                    prebuilt,
                    #[cfg(mech_prebuilt_thin)]
                    keep: kept_project.is_some(),
                    #[cfg(mech_prebuilt_thin)]
                    workspace: options.workspace_root.as_ref().map(|_| workspace.as_path()),
                },
                artifact,
                catalog,
                sources,
                &config.document,
                limits,
            )
        })?
    } else {
        generate(&prepared, &workspace, &project, &name, limits)?;
        None
    };
    let executable = if let Some(path) = linked {
        path
    } else {
        let paths = CargoProjectPaths::new(&project);
        let seed = fs::read(workspace.join("Cargo.lock"))?;
        generate_cargo_project_lockfile(&paths, &seed, options.offline)?;
        build_linked_native_host(
            &paths,
            &name,
            None,
            &temporary.path().join("cargo-target"),
            release,
            options.offline,
        )?
        .executable
    };
    copy_exact_file(&executable, &output)?;
    if let Some(destination) = kept_project {
        copy_project(&project, &destination)?;
    }
    println!(
        "[Output] Canonical Cranelift AOT Mech application written to: {}",
        output.display()
    );
    if options.backend == BuildBackend::Thin {
        println!("[Launch] {}", output.display());
    } else {
        println!(
            "[Launch] {} LAUNCH_JSON REPORT_OR_DASH -- [PAYLOAD_ARGUMENTS...]",
            output.display()
        );
    }
    Ok(CliOutcome::success())
}

#[cfg(test)]
#[path = "build_cranelift_tests.rs"]
mod tests;
