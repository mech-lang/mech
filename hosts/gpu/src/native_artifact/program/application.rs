//! Managed canonical Object application over the existing pinned generator.
use crate::native_artifact::application::{
    GeneratedLinkedApplication, LinkedApplicationInputs, LinkedApplicationProfile,
    NativeApplicationError, prepare_destination, render_main, write_linked_application,
};
use mech_core::FunctionCatalog;
use mech_engine::{ProgramArtifact, encode_program_artifact_bytecode_v1};
use std::path::Path;

/// Generates a runtime-only linked application using the exact same checked
/// CFG and managed-value boundary as JIT execution. The shell accepts typed
/// input drafts and emits canonical snapshots for qualification; it does not
/// implement program semantics or claim native resource-host integration.
/// Generation neither links nor executes the result.
pub fn generate_linked_program_application(
    workspace: &Path,
    directory: &Path,
    binary_name: &str,
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    source_provenance: &[u8],
) -> Result<GeneratedLinkedApplication, NativeApplicationError> {
    generate_linked_program_application_with_limits(
        workspace,
        directory,
        binary_name,
        artifact,
        catalog,
        source_provenance,
        Default::default(),
    )
}

/// Caller-supplied compilation policy for the same checked application path.
/// These limits neither enter the runtime image nor grant launch authority.
pub fn generate_linked_program_application_with_limits(
    workspace: &Path,
    directory: &Path,
    binary_name: &str,
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    source_provenance: &[u8],
    limits: crate::native_artifact::NativeCompileLimits,
) -> Result<GeneratedLinkedApplication, NativeApplicationError> {
    let workspace = prepare_destination(workspace, directory, binary_name)?;
    let object = crate::native_artifact::emit_program_object_with_limits(artifact, catalog, limits)
        .map_err(NativeApplicationError::Compile)?;
    write_program_application(
        &workspace,
        directory,
        binary_name,
        artifact,
        catalog,
        source_provenance,
        object,
    )
}

fn write_program_application(
    workspace: &Path,
    directory: &Path,
    binary_name: &str,
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    source_provenance: &[u8],
    object: crate::native_artifact::NativeProgramObject,
) -> Result<GeneratedLinkedApplication, NativeApplicationError> {
    let bytecode = encode_program_artifact_bytecode_v1(artifact)
        .map_err(|error| NativeApplicationError::Encoding(format!("{error:?}")))?;
    let main = render_main(
        include_str!("../templates/linked_program_main.rs.in"),
        object.identity().symbol(),
        &bytecode,
    );
    let main = compiled_module_main(main, &object);
    write_linked_application(
        &workspace,
        directory,
        binary_name,
        LinkedApplicationInputs {
            profile: LinkedApplicationProfile::ManagedProgram,
            schemas: artifact.schemas(),
            factory_linkage:
                mech_engine::linked_factories::NativeFactoryLinkageProfile::derive_native_image(
                    object.descriptor().plan(),
                    catalog,
                ),
            source_provenance,
            bytecode,
            object: object.bytes(),
            identity: object.identity().bytes(),
            main,
            revision: artifact.revision().as_bytes(),
            typed_ir_sha256: object.descriptor().typed_ir_sha256(),
            object_metadata: object.metadata(),
            descriptor_image: Some(
                object
                    .descriptor()
                    .encode_build_owned_image()
                    .map_err(|error| NativeApplicationError::Encoding(error.to_string()))?,
            ),
            manifest_schema: "mech.canonical-linked-program-application.v1",
            resource_image: None,
            route: "canonical-artifact-program-cranelift-object",
        },
    )
}

/// Generate a real capability-secured application for the complete original
/// canonical artifact. Source is pinned provenance only; the linked shell has
/// no parser, JIT, source-native frontend or resident body execution.
/// Generation emits files only, not a build, execution or timing result.
#[cfg(feature = "canonical-native-program-host")]
pub fn generate_linked_hosted_program_application(
    workspace: &Path,
    directory: &Path,
    binary_name: &str,
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    source_provenance: &[u8],
) -> Result<GeneratedLinkedApplication, NativeApplicationError> {
    generate_hosted(
        workspace,
        directory,
        binary_name,
        artifact,
        catalog,
        source_provenance,
        false,
        Default::default(),
    )
}

/// Explicit finite compilation policy for the ordinary resource-hosted path.
/// Runtime resources and budgets remain separately supplied at launch.
#[cfg(feature = "canonical-native-program-host")]
pub fn generate_linked_hosted_program_application_with_limits(
    workspace: &Path,
    directory: &Path,
    binary_name: &str,
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    source_provenance: &[u8],
    limits: crate::native_artifact::NativeCompileLimits,
) -> Result<GeneratedLinkedApplication, NativeApplicationError> {
    generate_hosted(
        workspace,
        directory,
        binary_name,
        artifact,
        catalog,
        source_provenance,
        false,
        limits,
    )
}

/// Explicit experiment using the SAME Object, provider and phased launcher.
/// The generated binary requires a launch-time `benchmark_policy` of secured
/// or trusted; no environment switch or production default enables it.
/// Trusted bypasses resource/operation decisions for live in-scope unlimited
/// launch grants, not memory/work/schema/transaction/provider/lifecycle checks.
/// Do not distribute this benchmark binary as a secured production executable.
#[cfg(feature = "canonical-native-benchmark-policy")]
pub fn generate_linked_benchmark_program_application(
    workspace: &Path,
    directory: &Path,
    binary_name: &str,
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    source_provenance: &[u8],
) -> Result<GeneratedLinkedApplication, NativeApplicationError> {
    generate_hosted(
        workspace,
        directory,
        binary_name,
        artifact,
        catalog,
        source_provenance,
        true,
        Default::default(),
    )
}

#[cfg(feature = "canonical-native-program-host")]
fn generate_hosted(
    workspace: &Path,
    directory: &Path,
    binary_name: &str,
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    source_provenance: &[u8],
    benchmark_policy: bool,
    limits: crate::native_artifact::NativeCompileLimits,
) -> Result<GeneratedLinkedApplication, NativeApplicationError> {
    let workspace = prepare_destination(workspace, directory, binary_name)?;
    if !artifact.inputs().is_empty() {
        return Err(NativeApplicationError::Invalid(
            "hosted application must bind its application inputs through resources",
        ));
    }
    // Metadata only: exact contracts, original Live observations, Snapshot sends
    // and shared canonical effect order. No provider/input is observed here.
    let resources = mech_runtime::CanonicalNativeResourceMetadata::prepare(artifact, usize::MAX)
        .map_err(|error| NativeApplicationError::Encoding(format!("{error:?}")))?;
    let object = super::compiler::emit_hosted_program_object(artifact, catalog, limits)
        .map_err(NativeApplicationError::Compile)?;
    if object.has_packed_grid() {
        // The linked packed host restores only resource schemas and this
        // compiler-approved capture/effect plan, not generic CFG metadata.
        super::runtime::verify_hosted_plan(object.descriptor(), artifact.revision(), resources.plan())
            .map_err(|error| NativeApplicationError::Encoding(error.to_string()))?;
    }
    let bytecode = encode_program_artifact_bytecode_v1(artifact)
        .map_err(|error| NativeApplicationError::Encoding(format!("{error:?}")))?;
    let route = if benchmark_policy {
        "canonical-artifact-program-object-benchmark-cli"
    } else {
        "canonical-artifact-program-object-secured-cli"
    };
    let factory_linkage =
        mech_engine::linked_factories::NativeFactoryLinkageProfile::derive_native_image(
            object.descriptor().plan(),
            catalog,
        );
    let main = render_hosted_main(
        &object,
        &bytecode,
        route,
        benchmark_policy,
        factory_linkage.factories().is_some(),
    );
    write_linked_application(
        &workspace,
        directory,
        binary_name,
        LinkedApplicationInputs {
            profile: LinkedApplicationProfile::HostedManagedProgram { benchmark_policy },
            schemas: artifact.schemas(),
            factory_linkage,
            source_provenance,
            bytecode,
            object: object.bytes(),
            identity: object.identity().bytes(),
            main,
            revision: artifact.revision().as_bytes(),
            typed_ir_sha256: object.descriptor().typed_ir_sha256(),
            object_metadata: object.metadata(),
            descriptor_image: Some(
                object
                    .descriptor()
                    .encode_build_owned_image()
                    .map_err(|error| NativeApplicationError::Encoding(error.to_string()))?,
            ),
            resource_image: Some(
                resources
                    .encode_build_owned_image()
                    .map_err(|error| NativeApplicationError::Encoding(error.to_string()))?,
            ),
            manifest_schema: if benchmark_policy {
                "mech.canonical-linked-benchmark-program-application.v1"
            } else {
                "mech.canonical-linked-hosted-program-application.v1"
            },
            route,
        },
    )
}

#[cfg(feature = "canonical-native-program-host")]
fn render_hosted_main(
    object: &crate::native_artifact::NativeProgramObject,
    bytecode: &[u8],
    route: &str,
    benchmark: bool,
    linked_factories: bool,
) -> String {
    const CATALOG_FN: &str = r#"fn catalog() -> Result<mech_core::FunctionCatalog, String> {
    let mut builder = mech_core::FunctionCatalogBuilder::new();
@INSTALL_CANONICAL_FACTORIES@
    builder.build().map_err(|error| format!("{error:?}"))
}
"#;
    let (declaration, binding, argument) = if linked_factories {
        (
            "",
            "from_compiled_module_with_factories",
            "&[
@INSTALL_CANONICAL_FACTORIES@
        ]",
        )
    } else {
        (CATALOG_FN, "from_compiled_module", "catalog")
    };
    let main = render_main(
        include_str!("../templates/linked_hosted_program_main.rs.in"),
        object.identity().symbol(),
        bytecode,
    );
    let main = compiled_module_main(main, object);
    main.replace("@HOSTED_CATALOG_DECLARATION@", declaration)
        .replace("@HOSTED_MODULE_BINDING@", binding)
        .replace("@HOSTED_CATALOG_ARGUMENT@", argument)
        .replace(
            "@HOSTED_ROUTE_LITERAL@",
            &serde_json::to_string(route).unwrap(),
        )
        .replace(
            "@HOSTED_LAUNCHER@",
            if benchmark {
                "run_benchmark_program_application"
            } else {
                "run_hosted_program_application"
            },
        )
}

fn compiled_module_main(
    main: String,
    object: &crate::native_artifact::NativeProgramObject,
) -> String {
    main.replace("@COMPILED_MODULE_SYMBOL@", object.compiled_module_symbol())
}
