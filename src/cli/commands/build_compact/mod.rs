//! Saved configuration and publication for the experimental compact object route.
mod config;
mod library;
mod package;

#[cfg(test)]
mod tests;

use std::fs;
use std::path::Path;

use mech_core::{FunctionCatalog, MResult};
use mech_engine::{ProgramArtifact, decode_program_artifact_bytecode_v1};
use mech_gpu::native_artifact::{
    NativeCompilationReport, NativeCompilerConfiguration,
    emit_compact_closed_object_with_configuration_for_diagnostic,
};
use mech_runtime::CanonicalCompilationSources;
use serde_json::Value as Json;

use super::cranelift::{RETAINED_SOURCE_PAIRING, UNPAIRED_BYTECODE, provenance, revision};
use super::{
    BuildOptions, PreparedBuildInput, PreparedBuildOrigin, build_error, inferred_binary_name,
    is_bytecode_source_path, prepare_build_input,
};
use crate::cli::outcome::CliOutcome;
use config::SavedConfig;

struct Emission {
    object: Vec<u8>,
    descriptor: Json,
    report: Json,
    provenance: Vec<u8>,
    input_kind: &'static str,
    source_pairing: &'static str,
    program_revision: String,
}

pub(super) fn run(options: BuildOptions) -> MResult<CliOutcome> {
    let Some(output) = options.output_path.as_deref() else {
        return build_error("compact artifact output directory is required");
    };
    let Some(config_path) = options.compiler_config.as_deref() else {
        return build_error("compact artifact compiler configuration is required");
    };
    package::preflight(output)?;
    let input = &options.paths[0];
    let path = Path::new(input);
    let metadata = fs::metadata(path)
        .map_err(|err| format!("reading compact artifact input {}: {err}", path.display()))
        .or_else(build_error)?;
    if !metadata.is_file() {
        return build_error(format!(
            "compact artifact input {} must be a file",
            path.display()
        ));
    }
    let saved = SavedConfig::load(config_path)?;
    let (prepared, _) = prepare_build_input(
        &options,
        &inferred_binary_name(input),
        usize::from(is_bytecode_source_path(input)),
        true,
    )?;
    if options.emit == super::BuildEmit::CompactLibrary {
        return library::build(&options, &prepared, &saved, output);
    }
    let emission = compile(&prepared, &saved.compiler)?;
    package::write(output, &prepared.bytecode, &saved, &emission)?;
    println!(
        "[Output] Experimental compact artifact package written to {}",
        output.display()
    );
    Ok(CliOutcome::success())
}

fn compile(
    prepared: &PreparedBuildInput,
    configuration: &NativeCompilerConfiguration,
) -> MResult<Emission> {
    match &prepared.origin {
        PreparedBuildOrigin::CanonicalSource {
            _artifact: artifact,
            _sources: sources,
            ..
        } => emit(
            artifact,
            sources.function_catalog(),
            Some(sources),
            configuration,
        ),
        PreparedBuildOrigin::SourceUnpairedBytecode => {
            let artifact = decode_program_artifact_bytecode_v1(&prepared.bytecode)
                .map_err(|err| format!("decoding compact artifact bytecode: {err:?}"))
                .or_else(build_error)?;
            let catalog = mech_stdlib::source_catalog();
            emit(&artifact, &catalog, None, configuration)
        }
    }
}

fn emit(
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    sources: Option<&CanonicalCompilationSources>,
    configuration: &NativeCompilerConfiguration,
) -> MResult<Emission> {
    let mut report = NativeCompilationReport::default();
    let (object, descriptor) = emit_compact_closed_object_with_configuration_for_diagnostic(
        artifact,
        catalog,
        configuration,
        false,
        Some(&mut report),
    )
    .map_err(|err| format!("compiling compact object: {err}"))
    .or_else(build_error)?;
    let (input_kind, source_pairing) = if sources.is_some() {
        ("source", RETAINED_SOURCE_PAIRING)
    } else {
        ("bytecode", UNPAIRED_BYTECODE)
    };
    Ok(Emission {
        object,
        report: report.json(&descriptor),
        descriptor,
        provenance: provenance(artifact, sources)?,
        input_kind,
        source_pairing,
        program_revision: revision(artifact),
    })
}
