use mech_core::{MResult, MechError, MechErrorKind};

use crate::{
    CapabilityRequest, ModuleVersionId, ResolvedSource, RuntimeModuleRecord, module_id,
    module_version_id,
};

#[derive(Clone, Debug, Default)]
pub struct ModuleBuilder;

#[derive(Clone, Copy, Debug)]
pub struct ModuleBuildOptions<'a> {
    pub compiler_version: &'a str,
    pub language_edition: &'a str,
    pub target: &'a str,
    pub feature_flags: &'a [&'a str],
    pub capability_requirements: &'a [&'a str],
}

impl<'a> ModuleBuildOptions<'a> {
    pub fn new(
        compiler_version: &'a str,
        language_edition: &'a str,
        target: &'a str,
        feature_flags: &'a [&'a str],
        capability_requirements: &'a [&'a str],
    ) -> Self {
        Self {
            compiler_version,
            language_edition,
            target,
            feature_flags,
            capability_requirements,
        }
    }
}

impl ModuleBuilder {
    pub fn new() -> Self {
        Self
    }

    pub fn build_resolved_source(
        &mut self,
        resolved: ResolvedSource,
        compiler_version: impl Into<String>,
        language_edition: impl Into<String>,
        target: impl Into<String>,
        feature_flags: &[String],
        dependency_versions: &[ModuleVersionId],
        capability_requirements: &[CapabilityRequest],
    ) -> MResult<RuntimeModuleRecord> {
        resolved.validate()?;

        if !resolved.is_executable_mech_source() {
            return Err(MechError::new(
                NonExecutableModuleSource {
                    canonical_uri: resolved.canonical_uri.clone(),
                },
                None,
            ));
        }

        let compiler_version = compiler_version.into();
        let language_edition = language_edition.into();
        let target = target.into();

        let feature_flag_refs = feature_flags
            .iter()
            .map(|flag| flag.as_str())
            .collect::<Vec<_>>();

        let capability_requirement_keys = capability_requirements
            .iter()
            .map(|request| {
                format!(
                    "{}:{}:{}",
                    request.subject, request.operation, request.resource,
                )
            })
            .collect::<Vec<_>>();

        let capability_refs = capability_requirement_keys
            .iter()
            .map(|capability| capability.as_str())
            .collect::<Vec<_>>();

        let module_id = module_id(&resolved.canonical_uri);

        let module_version = module_version_id(
            module_id,
            &source_version_input(&resolved),
            &compiler_version,
            &language_edition,
            &target,
            &feature_flag_refs,
            dependency_versions,
            &capability_refs,
        );

        Ok(RuntimeModuleRecord::new(
            module_id,
            module_version,
            resolved.name,
            resolved.canonical_uri,
            resolved.kind,
            resolved.source,
            #[cfg(feature = "source")]
            resolved.source_document,
            compiler_version,
            language_edition,
            target,
            feature_flags.to_vec(),
            resolved.exports,
            resolved.imports,
            resolved.contexts,
            resolved.address_references,
            resolved.scopes,
            dependency_versions.to_vec(),
            capability_requirements.to_vec(),
            capability_requirement_keys,
        ))
    }
}

fn source_version_input(resolved: &ResolvedSource) -> String {
    let input = format!(
        "{:?}\nimports={:?}\nexports={:?}\ncontexts={:?}\naddress_references={:?}\nnominal_origin={:?}\nnominal_package_id={:?}",
        resolved.source,
        resolved.imports,
        resolved.exports,
        resolved.contexts,
        resolved.address_references,
        resolved.nominal_origin,
        resolved.nominal_package_id,
    );
    // Retained revisions own distinct node/result associations even when source
    // bytes repeat. A stored version must identify that revision as well as text.
    #[cfg(feature = "source")]
    if let Some(document) = resolved.source_document() {
        let mut version = format!(
            "{input}\nsource_document={:?}\nsource_revision={:?}",
            document.source().document(),
            document.source().revision(),
        );
        // Keep existing checked identities while distinguishing an IEEE
        // compilation of the exact same retained source revision.
        if document.ieee_intermediates() {
            version.push_str("\nfloat_intermediates=ieee");
        }
        return version;
    }
    input
}

#[derive(Debug, Clone)]
pub struct NonExecutableModuleSource {
    pub canonical_uri: String,
}

impl MechErrorKind for NonExecutableModuleSource {
    fn name(&self) -> &str {
        "NonExecutableModuleSource"
    }

    fn message(&self) -> String {
        format!(
            "Resolved source `{}` is not an executable Mech module source",
            self.canonical_uri,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_core::MechSourceCode;

    fn build(resolved: ResolvedSource) -> MResult<RuntimeModuleRecord> {
        ModuleBuilder::new().build_resolved_source(
            resolved,
            "test",
            "v0.3",
            "native",
            &[],
            &[],
            &[],
        )
    }

    #[test]
    fn rejects_non_executable_source_kind() {
        let error = build(
            ResolvedSource::new(
                "style.css",
                "memory://style.css",
                MechSourceCode::String("body { color: red; }".to_string()),
            )
            .with_kind(crate::SourceKind::Css),
        )
        .unwrap_err();

        assert!(error.kind_as::<NonExecutableModuleSource>().is_some());
    }

    #[test]
    fn rejects_non_executable_source_representation() {
        let error = build(
            ResolvedSource::new(
                "main.mec",
                "memory://main.mec",
                MechSourceCode::Html("<p>not Mech code</p>".to_string()),
            )
            .with_kind(crate::SourceKind::Mech),
        )
        .unwrap_err();

        assert!(error.kind_as::<NonExecutableModuleSource>().is_some());
    }

    #[test]
    fn identical_builds_for_one_uri_reuse_version_identity() {
        let source = MechSourceCode::String("value := 41".to_string());
        let first = build(
            ResolvedSource::new("lib.mec", "memory://lib.mec", source.clone())
                .with_kind(crate::SourceKind::Mech),
        )
        .unwrap();
        let second = build(
            ResolvedSource::new("lib.mec", "memory://lib.mec", source)
                .with_kind(crate::SourceKind::Mech),
        )
        .unwrap();

        assert_eq!(first.module_id, second.module_id);
        assert_eq!(first.module_version, second.module_version);
    }

    #[cfg(feature = "source")]
    #[test]
    fn float_intermediates_distinguish_versions_of_a_shared_revision() {
        let checked = ResolvedSource::new(
            "main.mec",
            "memory://main.mec",
            MechSourceCode::String("value := 1.0".to_owned()),
        )
        .with_kind(crate::SourceKind::Mech)
        .retain_source_document(mech_syntax::document::Revision(0), Default::default())
        .unwrap();
        let document = checked.source_document().unwrap().clone();
        let compile = |enabled| {
            build(
                checked
                    .clone()
                    .with_source_document(document.clone().with_ieee_intermediates(enabled))
                    .unwrap(),
            )
            .unwrap()
            .module_version
        };
        let original = build(checked.clone()).unwrap().module_version;
        assert_eq!(original, compile(false));
        assert_ne!(original, compile(true));
    }

    #[test]
    fn nominal_provenance_changes_module_version_identity() {
        let source = || {
            ResolvedSource::new(
                "event.mec",
                "memory://event.mec",
                MechSourceCode::String("value := 1".to_owned()),
            )
            .with_kind(crate::SourceKind::Mech)
        };
        let origin =
            |package: &str| mech_core::CanonicalNominalPath::new(vec![package.to_owned()]).unwrap();
        let first = build(
            source()
                .with_nominal_origin(origin("first"))
                .with_nominal_package_id("package-a"),
        )
        .unwrap();
        let renamed = build(
            source()
                .with_nominal_origin(origin("second"))
                .with_nominal_package_id("package-a"),
        )
        .unwrap();
        let reassigned = build(
            source()
                .with_nominal_origin(origin("first"))
                .with_nominal_package_id("package-b"),
        )
        .unwrap();
        assert_ne!(first.module_version, renamed.module_version);
        assert_ne!(first.module_version, reassigned.module_version);
    }

    #[test]
    fn identical_source_at_distinct_uris_has_distinct_version_identity() {
        let source = MechSourceCode::String("value := 41".to_string());
        let first = build(
            ResolvedSource::new("lib.mec", "memory://first/lib.mec", source.clone())
                .with_kind(crate::SourceKind::Mech),
        )
        .unwrap();
        let second = build(
            ResolvedSource::new("lib.mec", "memory://second/lib.mec", source)
                .with_kind(crate::SourceKind::Mech),
        )
        .unwrap();

        assert_ne!(first.module_id, second.module_id);
        assert_ne!(first.module_version, second.module_version);
    }
}
