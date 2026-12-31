use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
#[cfg(windows)]
use std::path::Prefix;
use std::path::{Component, Path, PathBuf};
#[cfg(feature = "source")]
use std::sync::{Arc, Mutex};

use mech_core::{MResult, MechError, MechErrorKind, MechSourceCode};

use crate::resolver::{ResolvedSource, SourceRequest, SourceResolver};
use crate::{FS_IMPORT, FS_READ, FS_RESOLVE, SharedCapabilityKernel, check_fs_capability};

use super::{
    SourceExtensionDecodeFailed, SourceFileOpenFailed, SourceFileReadFailed, SourceIncludeCycle,
    SourceIncludeReadFailed, SourceKind, SourceUnknownFileExtension,
};

impl SourceRequest {
    /// Creates a source request from a filesystem path.
    ///
    /// Unix path bytes are percent-encoded without UTF-8 conversion. The
    /// Windows drive, UNC, verbatim-drive, and verbatim-UNC paths are normalized
    /// to standard local or UNC file URIs. The returned request is suitable for
    /// `FileSourceResolver`.
    pub fn from_filesystem_path(path: impl AsRef<Path>) -> MResult<Self> {
        Ok(Self::new(path_to_file_uri(path.as_ref())?))
    }
}

#[derive(Debug, Clone)]
pub struct SourceFilesystemSpecifierInvalid {
    pub specifier: String,
    pub reason: String,
}

impl MechErrorKind for SourceFilesystemSpecifierInvalid {
    fn name(&self) -> &str {
        "SourceFilesystemSpecifierInvalid"
    }

    fn message(&self) -> String {
        format!(
            "Invalid filesystem source specifier `{}`: {}",
            self.specifier, self.reason
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum FilesystemSourceSpecifier {
    Ordinary(PathBuf),
    RootRelative(PathBuf),
    Absolute(PathBuf),
    OtherScheme,
}

#[cfg(feature = "source")]
#[derive(Clone, Debug)]
struct RetainedFileSource {
    text: String,
    document: super::SourceDocument,
}

#[derive(Clone, Debug)]
pub struct FileSourceResolver {
    roots: Vec<PathBuf>,
    nominal_origins: HashMap<String, (mech_core::CanonicalNominalPath, Option<String>)>,
    capability_kernel: Option<SharedCapabilityKernel>,
    capability_subject: Option<String>,
    #[cfg(feature = "source")]
    bundled_modules: &'static [(&'static str, &'static str)],
    #[cfg(feature = "source")]
    source_revisions: Arc<Mutex<HashMap<String, RetainedFileSource>>>,
}

impl FileSourceResolver {
    /// Register the manifest-derived defining package and module path for one
    /// canonical source URI. The resolver will attach it before admission.
    pub fn with_nominal_origin(
        mut self,
        canonical_uri: impl Into<String>,
        origin: mech_core::CanonicalNominalPath,
    ) -> Self {
        self.nominal_origins
            .insert(canonical_uri.into(), (origin, None));
        self
    }

    /// Register package-aware provenance supplied by a package resolver.
    /// `package_id` is a collision discriminator and does not enter NominalKey.
    pub fn with_nominal_provenance(
        mut self,
        canonical_uri: impl Into<String>,
        origin: mech_core::CanonicalNominalPath,
        package_id: impl Into<String>,
    ) -> Self {
        let package_id = package_id.into();
        self.nominal_origins.insert(
            canonical_uri.into(),
            (origin, (!package_id.is_empty()).then_some(package_id)),
        );
        self
    }

    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            roots: vec![root.into()],
            nominal_origins: HashMap::new(),
            capability_kernel: None,
            capability_subject: None,
            #[cfg(feature = "source")]
            bundled_modules: &[],
            #[cfg(feature = "source")]
            source_revisions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn empty() -> Self {
        Self {
            roots: Vec::new(),
            nominal_origins: HashMap::new(),
            capability_kernel: None,
            capability_subject: None,
            #[cfg(feature = "source")]
            bundled_modules: &[],
            #[cfg(feature = "source")]
            source_revisions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn with_capabilities(
        mut self,
        kernel: SharedCapabilityKernel,
        subject: impl Into<String>,
    ) -> Self {
        self.capability_kernel = Some(kernel);
        self.capability_subject = Some(subject.into());
        self
    }

    fn check(&self, operation: &str, path: &Path) -> MResult<()> {
        if let (Some(kernel), Some(subject)) = (&self.capability_kernel, &self.capability_subject) {
            check_fs_capability(&mut kernel.clone(), subject, operation, path)?;
        }
        Ok(())
    }

    pub fn with_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.roots.push(root.into());
        self
    }

    pub fn add_root(&mut self, root: impl Into<PathBuf>) {
        self.roots.push(root.into());
    }

    /// Configure immutable module sources shipped with the compiler.
    #[cfg(feature = "source")]
    pub fn with_bundled_modules(mut self, modules: &'static [(&'static str, &'static str)]) -> Self {
        self.bundled_modules = modules;
        self
    }

    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    /// Return the defining package and module before a caller remaps a file
    /// to another transport URI, as static browser bundles do.
    pub fn nominal_provenance_for_path(
        &self,
        path: &Path,
    ) -> MResult<Option<(mech_core::CanonicalNominalPath, String)>> {
        self.manifest_nominal_origin(path)
    }

    /// Resolve a file's defining package and module from its nearest Cargo
    /// package manifest. A workspace-only manifest does not define a package.
    fn manifest_nominal_origin(
        &self,
        path: &Path,
    ) -> MResult<Option<(mech_core::CanonicalNominalPath, String)>> {
        for directory in path.ancestors().skip(1) {
            let manifest_path = directory.join("Cargo.toml");
            if !manifest_path.is_file() {
                continue;
            }
            // A source grant need not include its ancestor manifest. Origin
            // discovery is optional; nominal declarations will require an
            // explicit origin at compilation if one cannot be read here.
            if self.check(FS_READ, &manifest_path).is_err() {
                return Ok(None);
            }
            let manifest_source = std::fs::read_to_string(&manifest_path).map_err(|error| {
                filesystem_specifier_error(
                    manifest_path.to_string_lossy().as_ref(),
                    &format!("cannot read package manifest: {error}"),
                )
            })?;
            let manifest = manifest_source
                .parse::<toml_edit::DocumentMut>()
                .map_err(|error| {
                    filesystem_specifier_error(
                        manifest_path.to_string_lossy().as_ref(),
                        &format!("invalid package manifest: {error}"),
                    )
                })?;
            let Some(package_name) = manifest
                .as_table()
                .get("package")
                .and_then(toml_edit::Item::as_table)
                .and_then(|package| package.get("name"))
                .and_then(toml_edit::Item::as_str)
            else {
                return Ok(None);
            };
            let relative = path.strip_prefix(directory).map_err(|error| {
                filesystem_specifier_error(
                    path.to_string_lossy().as_ref(),
                    &format!("source is outside its package: {error}"),
                )
            })?;
            let mut segments = vec![package_name.to_owned()];
            let module = relative.with_extension("");
            for component in module.components() {
                let Component::Normal(segment) = component else {
                    return Ok(None);
                };
                let Some(segment) = segment.to_str() else {
                    return Ok(None);
                };
                segments.push(segment.to_owned());
            }
            // Directory imports resolve through `index.mec`; its defining
            // module is the directory, not a child namespace named `index`.
            if segments.last().is_some_and(|segment| segment == "index") {
                segments.pop();
            }
            let origin = mech_core::CanonicalNominalPath::new(segments).map_err(|error| {
                filesystem_specifier_error(
                    path.to_string_lossy().as_ref(),
                    &format!("invalid defining package or module: {error:?}"),
                )
            })?;
            let package_id = if let Some(version) = manifest
                .as_table()
                .get("package")
                .and_then(toml_edit::Item::as_table)
                .and_then(|package| package.get("version"))
                .and_then(toml_edit::Item::as_str)
            {
                format!(
                    "path+{}#{package_name}@{version}",
                    path_to_file_uri(directory)?
                )
            } else {
                // An inherited version needs the package graph to supply its
                // Cargo ID. The manifest remains a unique local discriminator.
                format!("manifest:{}", path_to_file_uri(&manifest_path)?)
            };
            return Ok(Some((origin, package_id)));
        }
        Ok(None)
    }

    fn attach_nominal_provenance(
        &self,
        path: &Path,
        canonical_uri: &str,
        mut resolved: ResolvedSource,
    ) -> MResult<ResolvedSource> {
        if resolved.kind != SourceKind::Mech {
            return Ok(resolved);
        }
        if let Some((origin, package_id)) = self.nominal_origins.get(canonical_uri) {
            resolved = resolved.with_nominal_origin(origin.clone());
            if let Some(package_id) = package_id {
                resolved = resolved.with_nominal_package_id(package_id.clone());
            }
        } else if let Some((origin, package_id)) = self.manifest_nominal_origin(path)? {
            resolved = resolved
                .with_nominal_origin(origin)
                .with_nominal_package_id(package_id);
        }
        Ok(resolved)
    }

    /// Resolve a source through the prepared canonical authority only. This
    /// path never invokes or consults the legacy parser and publishes no
    /// resolver facts unless strict document admission succeeds.
    #[cfg(feature = "source")]
    pub fn resolve_canonical(&self, request: &SourceRequest) -> MResult<Option<ResolvedSource>> {
        request.validate()?;
        if request.is_import()
            && let Some((name, body)) = self
                .bundled_modules
                .iter()
                .find(|(name, _)| *name == request.specifier)
        {
            let uri = format!("mech:std/{name}");
            let resolved =
                ResolvedSource::new(*name, uri, MechSourceCode::String((*body).to_owned()))
                    .with_kind(SourceKind::Mech);
            return self
                .with_source_revision(resolved, ResolvedSource::admit_canonical_document)
                .map(Some);
        }
        let Some(path) = self.resolve_filesystem_path(request)? else {
            return Ok(None);
        };
        let kind = SourceKind::from_path(&path);
        let source = read_runtime_source_file_with_capabilities_and_import_checks(
            &path,
            self.capability_kernel.as_ref(),
            self.capability_subject.as_deref(),
            request.is_import(),
        )?;
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("source")
            .to_owned();
        let canonical_uri = path_to_file_uri(&path)?;
        let resolved = ResolvedSource::new(name, canonical_uri.clone(), source).with_kind(kind);
        let mut resolved = self.attach_nominal_provenance(&path, &canonical_uri, resolved)?;
        if resolved.kind == SourceKind::Mech
            && matches!(&resolved.source, MechSourceCode::String(_))
        {
            resolved =
                self.with_source_revision(resolved, ResolvedSource::admit_canonical_document)?;
        }
        Ok(Some(resolved))
    }

    /// Revision selection and successful admission form one transaction across
    /// resolver clones. Rejected candidates leave the accepted history untouched.
    #[cfg(feature = "source")]
    fn with_source_revision(
        &self,
        resolved: ResolvedSource,
        admit: impl FnOnce(ResolvedSource) -> MResult<ResolvedSource>,
    ) -> MResult<ResolvedSource> {
        let canonical_uri = resolved.canonical_uri.clone();
        let MechSourceCode::String(source) = &resolved.source else {
            return Err(filesystem_specifier_error(
                &canonical_uri,
                "requires textual source",
            ));
        };
        let source = source.clone();
        let mut revisions = self.source_revisions.lock().map_err(|_| {
            filesystem_specifier_error(&canonical_uri, "source revision owner is poisoned")
        })?;
        let revision = match revisions.get(&canonical_uri) {
            None => mech_syntax::document::Revision(0),
            Some(previous) if previous.text == source => previous.document.source().revision(),
            Some(previous) => previous
                .document
                .source()
                .revision()
                .0
                .checked_add(1)
                .map(mech_syntax::document::Revision)
                .ok_or_else(|| {
                    filesystem_specifier_error(
                        &canonical_uri,
                        "source revision identity is exhausted",
                    )
                })?,
        };
        // Resolution still reads and authorizes the current file on every call.
        // Only the immutable syntax of the exact accepted revision is reusable;
        // changes to source or package provenance require a fresh document.
        let retained = revisions.get(&canonical_uri).filter(|previous| {
            previous.text == source
                && previous.document.nominal_origin() == resolved.nominal_origin.as_ref()
                && previous.document.nominal_package_id() == resolved.nominal_package_id.as_deref()
        });
        let resolved = if let Some(previous) = retained {
            resolved.with_source_document(previous.document.clone())?
        } else {
            resolved
                .retain_source_document(revision, mech_syntax::document::ParseConfig::default())?
        };
        let resolved = admit(resolved)?;
        revisions.insert(
            canonical_uri,
            RetainedFileSource {
                text: source,
                document: resolved
                    .source_document()
                    .expect("admitted textual source retains its document")
                    .clone(),
            },
        );
        Ok(resolved)
    }

    /// Resolve a request to its canonical filesystem path without reading it.
    ///
    /// This is the shared filesystem-specifier boundary for consumers that
    /// need the resolver's `fs://`, `file://`, referrer-relative, extension,
    /// and directory-index rules before deciding how to load the target.
    pub fn resolve_filesystem_path(&self, request: &SourceRequest) -> MResult<Option<PathBuf>> {
        request.validate()?;
        match parse_filesystem_source_specifier(&request.specifier)? {
            FilesystemSourceSpecifier::OtherScheme => Ok(None),
            FilesystemSourceSpecifier::Absolute(specifier) => {
                for candidate in absolute_source_path_candidates(&specifier) {
                    if candidate.is_file() {
                        return self
                            .authorize_resolved(request, canonicalize_source_path(&candidate)?);
                    }
                }
                Ok(None)
            }
            FilesystemSourceSpecifier::RootRelative(specifier) => {
                for root in &self.roots {
                    for candidate in source_path_candidates(root, &specifier) {
                        if candidate.is_file() {
                            return self.authorize_resolved(
                                request,
                                canonicalize_source_path(&candidate)?,
                            );
                        }
                    }
                }
                Ok(None)
            }
            FilesystemSourceSpecifier::Ordinary(specifier) => {
                if specifier.is_absolute() {
                    for candidate in absolute_source_path_candidates(&specifier) {
                        if candidate.is_file() {
                            return self.authorize_resolved(
                                request,
                                canonicalize_source_path(&candidate)?,
                            );
                        }
                    }
                    return Ok(None);
                }

                if let Some(referrer) = &request.referrer {
                    if let Some(referrer_path) = self.normalize_referrer_path(referrer)? {
                        let parent = if referrer_path.is_dir() {
                            Some(referrer_path.as_path())
                        } else {
                            referrer_path.parent()
                        };

                        if let Some(parent) = parent {
                            for candidate in source_path_candidates(parent, &specifier) {
                                if candidate.is_file() {
                                    return self.authorize_resolved(
                                        request,
                                        canonicalize_source_path(&candidate)?,
                                    );
                                }
                            }
                        }
                    }
                }

                for root in &self.roots {
                    for candidate in source_path_candidates(root, &specifier) {
                        if candidate.is_file() {
                            return self.authorize_resolved(
                                request,
                                canonicalize_source_path(&candidate)?,
                            );
                        }
                    }
                }

                Ok(None)
            }
        }
    }

    fn normalize_referrer_path(&self, referrer: &str) -> MResult<Option<PathBuf>> {
        // Opaque document URIs such as runtime:program-compiler are useful to
        // other resolvers. They are not paths relative to the process cwd.
        if let Some((scheme, rest)) = referrer.split_once(':')
            && valid_uri_scheme(scheme)
            && !rest.starts_with("//")
            && !(cfg!(windows) && scheme.len() == 1)
        {
            return Ok(None);
        }
        match parse_filesystem_source_specifier(referrer)? {
            FilesystemSourceSpecifier::OtherScheme => Ok(None),
            FilesystemSourceSpecifier::Ordinary(path)
            | FilesystemSourceSpecifier::Absolute(path) => Ok(Some(path)),
            FilesystemSourceSpecifier::RootRelative(path) => {
                for root in &self.roots {
                    for candidate in source_path_candidates(root, &path) {
                        if candidate.is_file() {
                            return Ok(Some(canonicalize_source_path(&candidate)?));
                        }
                    }
                }
                Ok(None)
            }
        }
    }

    fn authorize_resolved(
        &self,
        request: &SourceRequest,
        path: PathBuf,
    ) -> MResult<Option<PathBuf>> {
        self.check(FS_RESOLVE, &path)?;
        if request.is_import() {
            self.check(FS_IMPORT, &path)?;
        }
        Ok(Some(path))
    }
}

impl SourceResolver for FileSourceResolver {
    fn resolve(&self, request: &SourceRequest) -> MResult<Option<ResolvedSource>> {
        #[cfg(feature = "source")]
        {
            return self.resolve_canonical(request);
        }

        #[cfg(not(feature = "source"))]
        {
            request.validate()?;

            let Some(path) = self.resolve_filesystem_path(request)? else {
                return Ok(None);
            };

            let kind = SourceKind::from_path(&path);
            let source = read_runtime_source_file_with_capabilities_and_import_checks(
                &path,
                self.capability_kernel.as_ref(),
                self.capability_subject.as_deref(),
                request.is_import(),
            )?;
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("source")
                .to_string();

            let canonical_uri = path_to_file_uri(&path)?;
            let resolved = ResolvedSource::new(name, canonical_uri.clone(), source).with_kind(kind);
            Ok(Some(self.attach_nominal_provenance(
                &path,
                &canonical_uri,
                resolved,
            )?))
        }
    }
}

fn parse_filesystem_source_specifier(specifier: &str) -> MResult<FilesystemSourceSpecifier> {
    let Some((scheme, rest)) = split_uri_scheme(specifier) else {
        return Ok(FilesystemSourceSpecifier::Ordinary(PathBuf::from(
            specifier,
        )));
    };
    match scheme {
        "fs" => parse_fs_uri(specifier, rest),
        "file" => file_uri_to_path(specifier).map(FilesystemSourceSpecifier::Absolute),
        _ => Ok(FilesystemSourceSpecifier::OtherScheme),
    }
}

fn split_uri_scheme(specifier: &str) -> Option<(&str, &str)> {
    let (prefix, rest) = specifier.split_once("://")?;
    if valid_uri_scheme(prefix) {
        Some((prefix, rest))
    } else {
        None
    }
}

fn valid_uri_scheme(prefix: &str) -> bool {
    let mut chars = prefix.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_alphabetic()
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '+' || ch == '.' || ch == '-')
}

fn filesystem_specifier_error(
    specifier: impl Into<String>,
    reason: impl Into<String>,
) -> MechError {
    MechError::new(
        SourceFilesystemSpecifierInvalid {
            specifier: specifier.into(),
            reason: reason.into(),
        },
        None,
    )
}

fn parse_fs_uri(specifier: &str, rest: &str) -> MResult<FilesystemSourceSpecifier> {
    reject_query_or_fragment(specifier, rest)?;
    let raw_path = rest.trim_start_matches('/');
    if raw_path.is_empty() {
        return Err(filesystem_specifier_error(
            specifier,
            "fs:// path must not be empty",
        ));
    }
    let decoded = percent_decode_to_string(specifier, raw_path)?;
    Ok(FilesystemSourceSpecifier::RootRelative(
        normalize_root_relative_path(specifier, &decoded)?,
    ))
}

fn reject_query_or_fragment(specifier: &str, rest: &str) -> MResult<()> {
    if rest.contains('?') {
        return Err(filesystem_specifier_error(
            specifier,
            "query strings are not supported",
        ));
    }
    if rest.contains('#') {
        return Err(filesystem_specifier_error(
            specifier,
            "fragments are not supported",
        ));
    }
    Ok(())
}

fn normalize_root_relative_path(specifier: &str, decoded: &str) -> MResult<PathBuf> {
    if decoded.trim().is_empty() {
        return Err(filesystem_specifier_error(
            specifier,
            "path must not be empty",
        ));
    }
    if looks_like_windows_drive_path(decoded) {
        return Err(filesystem_specifier_error(
            specifier,
            "Windows drive prefixes are not permitted in fs:// paths",
        ));
    }
    let path = Path::new(decoded);
    if path.is_absolute() {
        return Err(filesystem_specifier_error(
            specifier,
            "absolute paths are not permitted in fs:// paths",
        ));
    }

    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => normalized.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                return Err(filesystem_specifier_error(
                    specifier,
                    "parent traversal is not permitted in fs:// paths",
                ));
            }
            Component::RootDir => {
                return Err(filesystem_specifier_error(
                    specifier,
                    "root components are not permitted in fs:// paths",
                ));
            }
            Component::Prefix(_) => {
                return Err(filesystem_specifier_error(
                    specifier,
                    "path prefixes are not permitted in fs:// paths",
                ));
            }
        }
    }
    if normalized.as_os_str().is_empty() {
        return Err(filesystem_specifier_error(
            specifier,
            "path must not be empty",
        ));
    }
    Ok(normalized)
}

fn looks_like_windows_drive_path(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// Decodes a canonical `file://` source URI into its native filesystem path.
///
/// This is the inverse of [`SourceRequest::from_filesystem_path`].  In
/// particular, Unix path bytes are restored without a lossy UTF-8 conversion.
pub fn file_uri_to_path(uri: &str) -> MResult<PathBuf> {
    let Some(rest) = uri.strip_prefix("file://") else {
        return Err(filesystem_specifier_error(
            uri,
            "file URI must start with file://",
        ));
    };
    reject_query_or_fragment(uri, rest)?;
    let (authority, raw_path) = if rest.starts_with('/') {
        ("", rest)
    } else if let Some(path_start) = rest.find('/') {
        (&rest[..path_start], &rest[path_start..])
    } else {
        return Err(filesystem_specifier_error(
            uri,
            "file URI must include an absolute path",
        ));
    };
    local_file_uri_to_path(uri, authority, raw_path)
}

#[cfg(unix)]
fn local_file_uri_to_path(uri: &str, authority: &str, raw_path: &str) -> MResult<PathBuf> {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    if !(authority.is_empty() || authority.eq_ignore_ascii_case("localhost")) {
        return Err(filesystem_specifier_error(
            uri,
            "non-local file URI authorities are not supported on this platform",
        ));
    }
    let decoded_path = percent_decode_to_bytes(uri, raw_path)?;
    if decoded_path.first() != Some(&b'/') {
        return Err(filesystem_specifier_error(
            uri,
            "file URI path must be absolute",
        ));
    }
    Ok(PathBuf::from(OsString::from_vec(decoded_path)))
}

#[cfg(windows)]
fn local_file_uri_to_path(uri: &str, authority: &str, raw_path: &str) -> MResult<PathBuf> {
    let decoded_path = percent_decode_to_string(uri, raw_path)?;
    if authority.is_empty() || authority.eq_ignore_ascii_case("localhost") {
        let local_path = if decoded_path.len() >= 4
            && decoded_path.as_bytes()[0] == b'/'
            && decoded_path.as_bytes()[1].is_ascii_alphabetic()
            && decoded_path.as_bytes()[2] == b':'
            && decoded_path.as_bytes()[3] == b'/'
        {
            decoded_path[1..].replace('/', "\\")
        } else {
            return Err(filesystem_specifier_error(
                uri,
                "local Windows file URI path must include a drive prefix",
            ));
        };
        return Ok(PathBuf::from(local_path));
    }
    let path = decoded_path.trim_start_matches('/').replace('/', "\\");
    if path.is_empty() {
        return Err(filesystem_specifier_error(
            uri,
            "UNC file URI must include a share path",
        ));
    }
    Ok(PathBuf::from(format!("\\\\{}\\{}", authority, path)))
}

#[cfg(not(any(unix, windows)))]
fn local_file_uri_to_path(uri: &str, authority: &str, raw_path: &str) -> MResult<PathBuf> {
    if !(authority.is_empty() || authority.eq_ignore_ascii_case("localhost")) {
        return Err(filesystem_specifier_error(
            uri,
            "non-local file URI authorities are not supported on this platform",
        ));
    }
    let decoded_path = percent_decode_to_string(uri, raw_path)?;
    if !decoded_path.starts_with('/') {
        return Err(filesystem_specifier_error(
            uri,
            "file URI path must be absolute",
        ));
    }
    Ok(PathBuf::from(decoded_path))
}

fn percent_decode_to_bytes(specifier: &str, text: &str) -> MResult<Vec<u8>> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return Err(filesystem_specifier_error(
                    specifier,
                    "malformed percent escape",
                ));
            }
            let high = hex_value(bytes[index + 1])
                .ok_or_else(|| filesystem_specifier_error(specifier, "malformed percent escape"))?;
            let low = hex_value(bytes[index + 2])
                .ok_or_else(|| filesystem_specifier_error(specifier, "malformed percent escape"))?;
            out.push((high << 4) | low);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    Ok(out)
}

fn percent_decode_to_string(specifier: &str, text: &str) -> MResult<String> {
    String::from_utf8(percent_decode_to_bytes(specifier, text)?).map_err(|error| {
        filesystem_specifier_error(
            specifier,
            format!("percent-decoded path is not valid UTF-8: {}", error),
        )
    })
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Encode a native filesystem path as the canonical `file://` spelling used
/// by [`SourceRequest`] and [`FileSourceResolver`].
pub fn path_to_file_uri(path: &Path) -> MResult<String> {
    #[cfg(windows)]
    {
        return windows_path_to_file_uri(path);
    }

    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        if !path.is_absolute() {
            return Err(filesystem_specifier_error(
                path.display().to_string(),
                "file URI source path must be absolute",
            ));
        }
        Ok(format!(
            "file://{}",
            percent_encode_path(path.as_os_str().as_bytes())
        ))
    }

    #[cfg(not(any(unix, windows)))]
    {
        if !path.is_absolute() {
            return Err(filesystem_specifier_error(
                path.display().to_string(),
                "file URI source path must be absolute",
            ));
        }
        let text = path.to_str().ok_or_else(|| {
            filesystem_specifier_error(
                path.display().to_string(),
                "file URI source path must be valid UTF-8 on this target",
            )
        })?;
        Ok(format!("file://{}", percent_encode_path(text.as_bytes())))
    }
}

#[cfg(windows)]
fn windows_path_to_file_uri(path: &Path) -> MResult<String> {
    let path_label = format!("{path:?}");
    let mut components = path.components();
    let prefix = match components.next() {
        Some(Component::Prefix(prefix)) => prefix.kind(),
        _ => {
            return Err(filesystem_specifier_error(
                path_label,
                "Windows file URI source path must include a supported absolute prefix",
            ));
        }
    };

    let mut uri = match prefix {
        Prefix::Disk(drive) | Prefix::VerbatimDisk(drive) => {
            if !path.is_absolute() {
                return Err(filesystem_specifier_error(
                    path_label,
                    "file URI source path must be absolute",
                ));
            }
            format!("file:///{}:", (drive as char).to_ascii_uppercase())
        }
        Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => {
            if !path.is_absolute() {
                return Err(filesystem_specifier_error(
                    path_label,
                    "file URI source path must be absolute",
                ));
            }
            let server = windows_file_uri_component(path, server)?;
            let share = windows_file_uri_component(path, share)?;
            if server.is_empty() || share.is_empty() {
                return Err(filesystem_specifier_error(
                    path_label,
                    "UNC file URI source path must include server and share names",
                ));
            }
            format!("file://{server}/{share}")
        }
        Prefix::DeviceNS(_) => {
            return Err(filesystem_specifier_error(
                path_label,
                "Windows device namespace paths are not supported as file URI sources",
            ));
        }
        Prefix::Verbatim(_) => {
            return Err(filesystem_specifier_error(
                path_label,
                "unsupported Windows verbatim namespace path",
            ));
        }
    };

    for component in components {
        match component {
            Component::Prefix(_) => {
                return Err(filesystem_specifier_error(
                    path_label,
                    "Windows source path contained more than one prefix",
                ));
            }
            Component::RootDir | Component::CurDir => {}
            Component::ParentDir => uri.push_str("/.."),
            Component::Normal(part) => {
                uri.push('/');
                uri.push_str(&windows_file_uri_component(path, part)?);
            }
        }
    }
    Ok(uri)
}

#[cfg(windows)]
fn windows_file_uri_component(path: &Path, component: &std::ffi::OsStr) -> MResult<String> {
    let text = component.to_str().ok_or_else(|| {
        filesystem_specifier_error(
            format!("{path:?}"),
            "file URI source path must be valid UTF-8 on this target",
        )
    })?;
    Ok(percent_encode_path_segment(text.as_bytes()))
}

#[cfg(not(windows))]
fn percent_encode_path(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &byte in bytes {
        if is_file_uri_path_byte_unreserved(byte) {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(hex_char(byte >> 4));
            out.push(hex_char(byte & 0x0f));
        }
    }
    out
}

#[cfg(windows)]
fn percent_encode_path_segment(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(hex_char(byte >> 4));
            out.push(hex_char(byte & 0x0f));
        }
    }
    out
}

#[cfg(not(windows))]
fn is_file_uri_path_byte_unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/' | b':')
}

fn hex_char(value: u8) -> char {
    match value {
        0..=9 => (b'0' + value) as char,
        10..=15 => (b'A' + value - 10) as char,
        _ => unreachable!(),
    }
}

/// Ordered filesystem candidates shared by source resolution and retained bundle linking.
pub fn source_path_candidates(base: &Path, specifier: &Path) -> Vec<PathBuf> {
    absolute_source_path_candidates(&base.join(specifier))
}

fn absolute_source_path_candidates(specifier: &Path) -> Vec<PathBuf> {
    let mut appended = specifier.as_os_str().to_os_string();
    appended.push(".mec");
    vec![
        specifier.to_path_buf(),
        PathBuf::from(appended),
        specifier.join("index.mec"),
    ]
}

pub fn read_runtime_source_file(path: &Path) -> MResult<MechSourceCode> {
    read_runtime_source_file_with_capabilities(path, None, None)
}

pub fn read_runtime_source_file_with_capabilities(
    path: &Path,
    kernel: Option<&SharedCapabilityKernel>,
    subject: Option<&str>,
) -> MResult<MechSourceCode> {
    read_runtime_source_file_with_capabilities_and_import_checks(path, kernel, subject, false)
}

fn read_runtime_source_file_with_capabilities_and_import_checks(
    path: &Path,
    kernel: Option<&SharedCapabilityKernel>,
    subject: Option<&str>,
    require_import_for_includes: bool,
) -> MResult<MechSourceCode> {
    check_optional_fs(kernel, subject, FS_READ, path)?;
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .ok_or_else(|| {
            MechError::new(
                SourceExtensionDecodeFailed {
                    path: path.display().to_string(),
                },
                None,
            )
        })?
        .to_ascii_lowercase();

    match extension.as_str() {
        "mec" | "🤖" => {
            let expanded = expand_mechdown_includes_with_capabilities_and_import_checks(
                path,
                kernel,
                subject,
                require_import_for_includes,
            )?;
            Ok(MechSourceCode::String(expanded))
        }

        "mecb" => {
            // Keep this as raw bytecode source for now only if your MechSourceCode
            // supports ByteCode(Vec<u8>). If your current loader needs
            // `load_program_from_file`, wire that in module builder later.
            let bytes = read_file_bytes_with_capabilities(path, kernel, subject)?;
            Ok(MechSourceCode::ByteCode(bytes))
        }

        "html" | "htm" | "md" | "css" => Ok(MechSourceCode::Html(
            read_file_string_with_capabilities(path, kernel, subject)?,
        )),

        "mdoc" | "mpkg" | "m" | "csv" | "js" => Ok(MechSourceCode::String(
            read_file_string_with_capabilities(path, kernel, subject)?,
        )),

        "png" | "jpg" | "jpeg" | "gif" | "svg" => Ok(MechSourceCode::Image(
            extension,
            read_file_bytes_with_capabilities(path, kernel, subject)?,
        )),

        other => Err(MechError::new(
            SourceUnknownFileExtension {
                path: path.display().to_string(),
                extension: other.to_string(),
            },
            None,
        )),
    }
}

fn check_optional_fs(
    kernel: Option<&SharedCapabilityKernel>,
    subject: Option<&str>,
    operation: &str,
    path: &Path,
) -> MResult<()> {
    if let (Some(kernel), Some(subject)) = (kernel, subject) {
        check_fs_capability(&mut kernel.clone(), subject, operation, path)?;
    }
    Ok(())
}

pub fn read_file_string_with_capabilities(
    path: &Path,
    kernel: Option<&SharedCapabilityKernel>,
    subject: Option<&str>,
) -> MResult<String> {
    check_optional_fs(kernel, subject, FS_READ, path)?;
    read_file_string(path)
}

pub fn read_file_string(path: &Path) -> MResult<String> {
    let mut file = File::open(path).map_err(|error| {
        MechError::new(
            SourceFileOpenFailed {
                path: path.display().to_string(),
                source: error.to_string(),
            },
            None,
        )
    })?;

    let mut buffer = String::new();

    file.read_to_string(&mut buffer).map_err(|error| {
        MechError::new(
            SourceFileReadFailed {
                path: path.display().to_string(),
                source: error.to_string(),
            },
            None,
        )
    })?;

    Ok(buffer)
}

pub fn read_file_bytes_with_capabilities(
    path: &Path,
    kernel: Option<&SharedCapabilityKernel>,
    subject: Option<&str>,
) -> MResult<Vec<u8>> {
    check_optional_fs(kernel, subject, FS_READ, path)?;
    read_file_bytes(path)
}

pub fn read_file_bytes(path: &Path) -> MResult<Vec<u8>> {
    std::fs::read(path).map_err(|error| {
        MechError::new(
            SourceFileReadFailed {
                path: path.display().to_string(),
                source: error.to_string(),
            },
            None,
        )
    })
}

pub fn expand_mechdown_includes(path: &Path) -> MResult<String> {
    expand_mechdown_includes_with_capabilities(path, None, None)
}

pub fn expand_mechdown_includes_with_capabilities(
    path: &Path,
    kernel: Option<&SharedCapabilityKernel>,
    subject: Option<&str>,
) -> MResult<String> {
    expand_mechdown_includes_with_capabilities_and_import_checks(path, kernel, subject, false)
}

fn expand_mechdown_includes_with_capabilities_and_import_checks(
    path: &Path,
    kernel: Option<&SharedCapabilityKernel>,
    subject: Option<&str>,
    require_import_for_includes: bool,
) -> MResult<String> {
    let canonical = canonicalize_source_path(path)?;
    let mut active = HashSet::new();
    expand_mechdown_includes_inner(
        &canonical,
        &mut active,
        kernel,
        subject,
        require_import_for_includes,
    )
}

fn expand_mechdown_includes_inner(
    path: &Path,
    active: &mut HashSet<PathBuf>,
    kernel: Option<&SharedCapabilityKernel>,
    subject: Option<&str>,
    require_import_for_includes: bool,
) -> MResult<String> {
    let canonical = canonicalize_source_path(path)?;

    if active.contains(&canonical) {
        return Err(MechError::new(
            SourceIncludeCycle {
                path: canonical.display().to_string(),
            },
            None,
        ));
    }

    active.insert(canonical.clone());

    let source = read_file_string_with_capabilities(&canonical, kernel, subject)?;
    let expanded = expand_mechdown_include_tokens(
        &source,
        &canonical,
        active,
        kernel,
        subject,
        require_import_for_includes,
    )?;

    active.remove(&canonical);

    Ok(expanded)
}

fn expand_mechdown_include_tokens(
    source: &str,
    canonical_path: &Path,
    active: &mut HashSet<PathBuf>,
    kernel: Option<&SharedCapabilityKernel>,
    subject: Option<&str>,
    require_import_for_includes: bool,
) -> MResult<String> {
    let mut result = String::new();

    for line in source.split_inclusive('\n') {
        let (line_without_newline, newline) = match line.strip_suffix('\n') {
            Some(prefix) => (prefix, "\n"),
            None => (line, ""),
        };

        if let Some(inner) = standalone_braced_content(line_without_newline) {
            if looks_like_mech_include(inner) {
                let include_raw = inner.trim();
                let parent = canonical_path.parent().unwrap_or(Path::new("."));
                let include_path = parent.join(include_raw);

                let include_canonical =
                    canonicalize_source_path(&include_path).map_err(|error| {
                        MechError::new(
                            SourceIncludeReadFailed {
                                path: canonical_path.display().to_string(),
                                include: include_raw.to_string(),
                                source: format!("{:?}", error),
                            },
                            None,
                        )
                    })?;

                if require_import_for_includes {
                    check_optional_fs(kernel, subject, FS_IMPORT, &include_canonical)?;
                }

                let include_source = expand_mechdown_includes_inner(
                    &include_canonical,
                    active,
                    kernel,
                    subject,
                    require_import_for_includes,
                )?;

                result.push_str(&include_source);

                if !include_source.ends_with('\n') {
                    result.push('\n');
                }

                result.push_str(newline);

                continue;
            }
        }

        result.push_str(line);
    }

    Ok(result)
}

fn looks_like_mech_include(content: &str) -> bool {
    let trimmed = content.trim();

    trimmed.ends_with(".mec") || trimmed.ends_with(".🤖")
}

fn standalone_braced_content(line_without_newline: &str) -> Option<&str> {
    let trimmed = line_without_newline.trim();

    if !(trimmed.starts_with('{') && trimmed.ends_with('}')) {
        return None;
    }

    Some(&trimmed[1..trimmed.len() - 1])
}

fn canonicalize_source_path(path: &Path) -> MResult<PathBuf> {
    path.canonicalize().map_err(|error| {
        MechError::new(
            SourceFileReadFailed {
                path: path.display().to_string(),
                source: error.to_string(),
            },
            None,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("{}-{}", name, nanos))
    }

    #[test]
    fn source_kind_classifies_mech_files() {
        assert_eq!(SourceKind::from_extension("mec"), SourceKind::Mech,);

        assert_eq!(SourceKind::from_extension("mecb"), SourceKind::MechBytecode,);
    }

    #[test]
    fn package_manifest_supplies_exact_nominal_source_origin() {
        let root = temp_root("nominal-package-origin");
        std::fs::create_dir_all(root.join("src/events")).unwrap();
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = 'sample-package'\nversion = '1.0.0'\n",
        )
        .unwrap();
        let source = root.join("src/events/state.mec");
        std::fs::write(
            &source,
            "<event> := :idle | :busy\nvalue<event> := :idle\nvalue\n",
        )
        .unwrap();
        let resolved = FileSourceResolver::new(&root)
            .resolve(&SourceRequest::new(source.to_string_lossy().to_string()))
            .unwrap()
            .unwrap();
        assert!(
            resolved
                .nominal_package_id
                .as_deref()
                .is_some_and(|id| id.ends_with("#sample-package@1.0.0"))
        );
        assert_eq!(
            resolved.nominal_origin.unwrap().segments(),
            &["sample-package", "src", "events", "state"]
        );
        let explicit = mech_core::CanonicalNominalPath::new(vec![
            "dependency".to_owned(),
            "events".to_owned(),
        ])
        .unwrap();
        let resolved = FileSourceResolver::new(&root)
            .with_nominal_provenance(
                path_to_file_uri(&source.canonicalize().unwrap()).unwrap(),
                explicit.clone(),
                "registry+source#dependency@1.0.0",
            )
            .resolve(&SourceRequest::new(source.to_string_lossy().to_string()))
            .unwrap()
            .unwrap();
        assert_eq!(resolved.nominal_origin.as_ref(), Some(&explicit));
        assert_eq!(
            resolved.nominal_package_id.as_deref(),
            Some("registry+source#dependency@1.0.0")
        );
        let index = root.join("src/events/index.mec");
        std::fs::write(&index, "value := 1\n").unwrap();
        let resolved = FileSourceResolver::new(&root)
            .resolve(&SourceRequest::new(index.to_string_lossy().to_string()))
            .unwrap()
            .unwrap();
        assert_eq!(
            resolved.nominal_origin.unwrap().segments(),
            &["sample-package", "src", "events"]
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn file_resolver_resolves_mec_file() {
        let root = temp_root("mech-runtime-file-resolver-test");
        drop(std::fs::remove_dir_all(&root));
        std::fs::create_dir_all(&root).unwrap();

        let path = root.join("index.mec");
        std::fs::write(&path, "x := 1").unwrap();

        let resolver = FileSourceResolver::new(&root);
        let request = SourceRequest::new("index.mec");

        let resolved = resolver.resolve(&request).unwrap().unwrap();

        assert_eq!(resolved.name, "index.mec");
        assert_eq!(resolved.kind, SourceKind::Mech);
        assert!(resolved.canonical_uri.starts_with("file://"));
        assert!(resolved.is_executable_mech_source());
        #[cfg(feature = "source")]
        {
            let document = resolved
                .source_document()
                .expect("file resolver retains the canonical source revision");
            assert_eq!(document.source().to_contiguous_string(), "x := 1");
            assert_eq!(
                document.source().document().0,
                mech_core::hash_str(&resolved.canonical_uri)
            );
        }
    }

    #[cfg(feature = "source")]
    #[test]
    fn cloned_file_resolvers_assign_distinct_revisions_to_concurrent_candidates() {
        let resolver = FileSourceResolver::new(".");
        let start = Arc::new(std::sync::Barrier::new(8));
        let workers = (0..8)
            .map(|value| {
                let resolver = resolver.clone();
                let start = start.clone();
                std::thread::spawn(move || {
                    let source = format!("value := {value}\n");
                    let resolved = ResolvedSource::new(
                        "index.mec",
                        "file:///concurrent/index.mec",
                        MechSourceCode::String(source.clone()),
                    )
                    .with_kind(SourceKind::Mech);
                    start.wait();
                    let resolved = resolver
                        .with_source_revision(resolved, ResolvedSource::admit_canonical_document)
                        .unwrap();
                    let document = resolved.source_document().unwrap();
                    (
                        document.source().document(),
                        document.source().revision(),
                        source,
                    )
                })
            })
            .collect::<Vec<_>>();
        let mut accepted = std::collections::BTreeMap::new();
        for worker in workers {
            let (document, revision, text) = worker.join().unwrap();
            assert!(accepted.insert((document, revision), text).is_none());
        }
        assert_eq!(accepted.len(), 8);
        assert_eq!(
            accepted
                .keys()
                .map(|(_, revision)| revision.0)
                .collect::<Vec<_>>(),
            (0..8).collect::<Vec<_>>()
        );
    }

    #[cfg(feature = "source")]
    #[test]
    fn unchanged_file_reuses_admitted_syntax_but_rechecks_the_current_file() {
        let root = temp_root("mech-runtime-retained-file-test");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("index.mec");
        std::fs::write(&path, "value := 1\n").unwrap();
        let resolver = FileSourceResolver::new(&root);
        let request = SourceRequest::new("index.mec");
        let first = resolver.resolve_canonical(&request).unwrap().unwrap();
        let repeated = resolver
            .clone()
            .resolve_canonical(&request)
            .unwrap()
            .unwrap();
        assert!(std::ptr::eq(
            first.source_document().unwrap().snapshot(),
            repeated.source_document().unwrap().snapshot(),
        ));

        // A bad edit must not be hidden by the accepted revision. Restoring the
        // exact source can reuse that revision without losing its identities.
        std::fs::write(&path, "value := [\n").unwrap();
        assert!(resolver.resolve_canonical(&request).is_err());
        std::fs::write(&path, "value := 1\n").unwrap();
        let restored = resolver.resolve_canonical(&request).unwrap().unwrap();
        assert!(std::ptr::eq(
            first.source_document().unwrap().snapshot(),
            restored.source_document().unwrap().snapshot(),
        ));
        std::fs::remove_file(&path).unwrap();
        assert!(resolver.resolve_canonical(&request).unwrap().is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(feature = "source")]
    #[test]
    fn retained_file_syntax_does_not_reuse_previous_package_provenance() {
        let root = temp_root("mech-runtime-retained-file-provenance-test");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("index.mec");
        std::fs::write(&path, "value := 1\n").unwrap();
        let uri = path_to_file_uri(&path.canonicalize().unwrap()).unwrap();
        let origin = mech_core::CanonicalNominalPath::new(vec!["package".to_owned()]).unwrap();
        let resolver = FileSourceResolver::new(&root).with_nominal_provenance(
            &uri,
            origin.clone(),
            "package@1",
        );
        let request = SourceRequest::new("index.mec");
        let before = resolver.resolve_canonical(&request).unwrap().unwrap();
        let after = resolver
            .clone()
            .with_nominal_provenance(&uri, origin, "package@2")
            .resolve_canonical(&request)
            .unwrap()
            .unwrap();
        assert_eq!(
            before.source_document().unwrap().nominal_package_id(),
            Some("package@1")
        );
        assert_eq!(
            after.source_document().unwrap().nominal_package_id(),
            Some("package@2")
        );
        assert_eq!(
            before.source_document().unwrap().source().revision(),
            after.source_document().unwrap().source().revision()
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(feature = "source")]
    #[test]
    fn canonical_file_replacement_advances_revision_and_rejection_preserves_history() {
        let root = temp_root("mech-runtime-file-revision-test");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("index.mec");
        let resolver = FileSourceResolver::new(&root);
        let request = SourceRequest::new("index.mec");

        std::fs::write(&path, "value := 1\n").unwrap();
        let before = resolver.resolve_canonical(&request).unwrap().unwrap();
        std::fs::write(&path, "value := [\n").unwrap();
        assert!(resolver.resolve_canonical(&request).is_err());
        std::fs::write(&path, "value := 2\n").unwrap();
        let after = resolver.resolve_canonical(&request).unwrap().unwrap();

        let before = before.source_document().unwrap();
        let after = after.source_document().unwrap();
        assert_eq!(before.source().document(), after.source().document());
        assert_eq!(
            before.source().revision(),
            mech_syntax::document::Revision(0)
        );
        assert_eq!(
            after.source().revision(),
            mech_syntax::document::Revision(1)
        );
        assert_eq!(before.source().to_contiguous_string(), "value := 1\n");
        assert_eq!(after.source().to_contiguous_string(), "value := 2\n");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(feature = "source")]
    #[test]
    fn canonical_file_resolution_rejects_malformed_retained_source() {
        let root = temp_root("mech-runtime-canonical-file-admission-test");
        std::fs::create_dir_all(&root).unwrap();
        let source = "value := [\n";
        std::fs::write(root.join("index.mec"), source).unwrap();
        let resolver = FileSourceResolver::new(&root);
        let request = SourceRequest::new("index.mec");

        assert!(resolver.resolve_canonical(&request).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn resolves_math_to_math_mec() {
        let root = temp_root("resolve-math-mec");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("math.mec"), "x := 1").unwrap();
        let resolver = FileSourceResolver::new(&root);
        let resolved = resolver
            .resolve(&SourceRequest::new("math"))
            .unwrap()
            .unwrap();
        assert_eq!(resolved.name, "math.mec");
    }

    #[test]
    fn resolves_math_to_math_index_mec_when_no_math_mec() {
        let root = temp_root("resolve-math-index");
        std::fs::create_dir_all(root.join("math")).unwrap();
        std::fs::write(root.join("math/index.mec"), "x := 1").unwrap();
        let resolver = FileSourceResolver::new(&root);
        let resolved = resolver
            .resolve(&SourceRequest::new("math"))
            .unwrap()
            .unwrap();
        assert_eq!(resolved.name, "index.mec");
    }

    #[test]
    fn resolves_math_sin_to_math_sin_mec() {
        let root = temp_root("resolve-math-sin");
        std::fs::create_dir_all(root.join("math")).unwrap();
        std::fs::write(root.join("math/sin.mec"), "x := 1").unwrap();
        let resolver = FileSourceResolver::new(&root);
        let resolved = resolver
            .resolve(&SourceRequest::new("math/sin"))
            .unwrap()
            .unwrap();
        assert_eq!(resolved.name, "sin.mec");
    }

    #[test]
    fn resolves_relative_import_from_referrer_parent() {
        let root = temp_root("resolve-referrer-parent");
        std::fs::create_dir_all(root.join("sub")).unwrap();
        let referrer = root.join("sub/main.mec");
        std::fs::write(root.join("sub/math.mec"), "x := 1").unwrap();
        std::fs::write(&referrer, "+> ./math.mec").unwrap();
        let resolver = FileSourceResolver::new(&root);
        let request =
            SourceRequest::new("./math.mec").with_referrer(referrer.to_string_lossy().to_string());
        let resolved = resolver.resolve(&request).unwrap().unwrap();
        assert_eq!(resolved.name, "math.mec");
    }

    #[test]
    fn resolves_fs_uri_beneath_configured_root() {
        let root = temp_root("resolve-fs-root");
        std::fs::create_dir_all(root.join("lib")).unwrap();
        std::fs::write(root.join("lib/dep.mec"), "value := 1").unwrap();
        let resolver = FileSourceResolver::new(&root);
        let resolved = resolver
            .resolve(&SourceRequest::new("fs://lib/dep.mec"))
            .unwrap()
            .unwrap();
        assert_eq!(resolved.name, "dep.mec");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn resolves_fs_uri_with_empty_authority_beneath_configured_root() {
        let root = temp_root("resolve-fs-root-empty-authority");
        std::fs::create_dir_all(root.join("lib")).unwrap();
        std::fs::write(root.join("lib/dep.mec"), "value := 1").unwrap();
        let resolver = FileSourceResolver::new(&root);
        let resolved = resolver
            .resolve(&SourceRequest::new("fs:///lib/dep.mec"))
            .unwrap()
            .unwrap();
        assert_eq!(resolved.name, "dep.mec");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_fs_uri_parent_traversal_before_filesystem_probe() {
        let root = temp_root("reject-fs-parent");
        std::fs::create_dir_all(&root).unwrap();
        let resolver = FileSourceResolver::new(&root);
        let error = resolver
            .resolve(&SourceRequest::new("fs://../dep.mec"))
            .unwrap_err();
        assert!(
            error
                .kind_as::<SourceFilesystemSpecifierInvalid>()
                .is_some()
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn resolves_percent_encoded_fs_uri_path() {
        let root = temp_root("resolve-fs-percent");
        std::fs::create_dir_all(root.join("lib")).unwrap();
        std::fs::write(root.join("lib/space dep.mec"), "value := 1").unwrap();
        let resolver = FileSourceResolver::new(&root);
        let resolved = resolver
            .resolve(&SourceRequest::new("fs://lib/space%20dep.mec"))
            .unwrap()
            .unwrap();
        assert_eq!(resolved.name, "space dep.mec");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn resolves_file_uri_absolute_path() {
        let root = temp_root("resolve-file-absolute");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("main.mec");
        std::fs::write(&path, "value := 1").unwrap();
        let uri = path_to_file_uri(&path.canonicalize().unwrap()).unwrap();
        let resolver = FileSourceResolver::empty();
        let resolved = resolver.resolve(&SourceRequest::new(uri)).unwrap().unwrap();
        assert_eq!(resolved.name, "main.mec");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn resolves_file_uri_localhost_path() {
        let root = temp_root("resolve-file-localhost");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("main.mec");
        std::fs::write(&path, "value := 1").unwrap();
        let uri = path_to_file_uri(&path.canonicalize().unwrap())
            .unwrap()
            .replacen("file://", "file://localhost", 1);
        let resolver = FileSourceResolver::empty();
        let resolved = resolver.resolve(&SourceRequest::new(uri)).unwrap().unwrap();
        assert_eq!(resolved.name, "main.mec");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn resolves_percent_encoded_file_uri_path() {
        let root = temp_root("resolve-file-percent");
        std::fs::create_dir_all(root.join("space dir")).unwrap();
        let path = root.join("space dir/dep #1.mec");
        std::fs::write(&path, "value := 1").unwrap();
        let uri = path_to_file_uri(&path.canonicalize().unwrap()).unwrap();
        assert!(uri.contains("%20"));
        assert!(uri.contains("%23"));
        let resolver = FileSourceResolver::empty();
        let resolved = resolver.resolve(&SourceRequest::new(uri)).unwrap().unwrap();
        assert_eq!(resolved.name, "dep #1.mec");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn file_uri_referrer_resolves_relative_import_from_parent() {
        let root = temp_root("resolve-file-referrer");
        std::fs::create_dir_all(root.join("sub")).unwrap();
        let referrer = root.join("sub/main.mec");
        let dep = root.join("sub/dep.mec");
        std::fs::write(&referrer, "+> ./dep.mec").unwrap();
        std::fs::write(&dep, "value := 1").unwrap();
        let referrer_uri = path_to_file_uri(&referrer.canonicalize().unwrap()).unwrap();
        let resolver = FileSourceResolver::new(&root);
        let request = SourceRequest::new("./dep.mec").with_referrer(referrer_uri);
        let resolved = resolver.resolve(&request).unwrap().unwrap();
        assert_eq!(resolved.name, "dep.mec");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn other_uri_schemes_are_ignored_by_file_resolver() {
        let root = temp_root("resolve-other-schemes");
        std::fs::create_dir_all(&root).unwrap();
        let resolver = FileSourceResolver::new(&root);
        assert!(
            resolver
                .resolve(&SourceRequest::new("https://example.com/main.mec"))
                .unwrap()
                .is_none()
        );
        assert!(
            resolver
                .resolve(&SourceRequest::new("memory://main.mec"))
                .unwrap()
                .is_none()
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn file_uri_helpers_round_trip_supported_local_path() {
        let root = temp_root("file-uri-round-trip");
        std::fs::create_dir_all(root.join("space dir")).unwrap();
        let path = root.join("space dir/dep #1%.mec");
        std::fs::write(&path, "value := 1").unwrap();
        let canonical = path.canonicalize().unwrap();
        let uri = path_to_file_uri(&canonical).unwrap();
        assert_eq!(
            file_uri_to_path(&uri).unwrap().canonicalize().unwrap(),
            canonical.canonicalize().unwrap(),
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn filesystem_source_request_round_trips_non_utf8_path_bytes() {
        use std::ffi::OsString;
        use std::os::unix::ffi::{OsStrExt, OsStringExt};

        let path = temp_root("file-uri-non-utf8-round-trip")
            .join(OsString::from_vec(b"main-\xFF.mec".to_vec()));
        let request = SourceRequest::from_filesystem_path(&path).unwrap();

        assert!(request.specifier.starts_with("file://"));
        assert!(request.specifier.contains("%FF"));
        assert!(!request.specifier.contains('\u{FFFD}'));

        let decoded = file_uri_to_path(&request.specifier).unwrap();
        assert_eq!(decoded.as_os_str().as_bytes(), path.as_os_str().as_bytes(),);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn file_resolver_reads_non_utf8_source_path() {
        use std::ffi::OsString;
        use std::os::unix::ffi::{OsStrExt, OsStringExt};

        let root = temp_root("resolve-file-non-utf8");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join(OsString::from_vec(b"main-\xFF.mec".to_vec()));
        std::fs::write(&path, "answer := 42\n").unwrap();
        let canonical = path.canonicalize().unwrap();

        let resolver = FileSourceResolver::empty();
        let request = SourceRequest::from_filesystem_path(&canonical).unwrap();
        let resolved = resolver.resolve(&request).unwrap().unwrap();

        assert_eq!(resolved.kind, SourceKind::Mech);
        assert!(resolved.canonical_uri.starts_with("file://"));
        let round_trip = file_uri_to_path(&resolved.canonical_uri).unwrap();
        assert_eq!(
            round_trip.as_os_str().as_bytes(),
            canonical.as_os_str().as_bytes(),
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(not(windows))]
    #[test]
    fn rejects_nonlocal_file_uri_authority_on_non_windows() {
        let error = file_uri_to_path("file://server/share/project/main.mec").unwrap_err();
        assert!(
            error
                .kind_as::<SourceFilesystemSpecifierInvalid>()
                .is_some()
        );
    }

    #[cfg(windows)]
    #[test]
    fn supports_windows_drive_and_unc_file_uri_forms() {
        assert_eq!(
            file_uri_to_path("file:///C:/project/main.mec").unwrap(),
            PathBuf::from("C:\\project\\main.mec")
        );
        assert_eq!(
            file_uri_to_path("file://server/share/project/main.mec").unwrap(),
            PathBuf::from("\\\\server\\share\\project\\main.mec")
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_path_codec_normalizes_drive_and_verbatim_drive_prefixes() {
        let disk = path_to_file_uri(Path::new(r"C:\project dir\main.mec")).unwrap();
        let verbatim = path_to_file_uri(Path::new(r"\\?\C:\project dir\main.mec")).unwrap();

        assert_eq!(disk, "file:///C:/project%20dir/main.mec");
        assert_eq!(verbatim, disk);
        assert!(disk.starts_with("file:///"));
        assert!(!disk.contains("%3F"));
        assert!(!verbatim.contains("%3F"));
    }

    #[cfg(windows)]
    #[test]
    fn windows_path_codec_normalizes_unc_and_verbatim_unc_prefixes() {
        let unc = path_to_file_uri(Path::new(r"\\server\share\project dir\main.mec")).unwrap();
        let verbatim =
            path_to_file_uri(Path::new(r"\\?\UNC\server\share\project dir\main.mec")).unwrap();

        assert_eq!(unc, "file://server/share/project%20dir/main.mec");
        assert_eq!(verbatim, unc);
        assert!(!unc.contains("%3F"));
        assert!(!verbatim.contains("%3F"));
    }

    #[cfg(windows)]
    #[test]
    fn windows_path_codec_rejects_unsupported_namespaces() {
        for path in [Path::new(r"\\.\COM1"), Path::new(r"\\?\pictures")] {
            let error = path_to_file_uri(path).unwrap_err();
            assert_eq!(error.kind_name(), "SourceFilesystemSpecifierInvalid");
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_canonicalized_source_request_resolves_real_file() {
        let root = temp_root("windows-canonical-source");
        let source_dir = root
            .join("Mech Windows ü source path # % spaces")
            .join("nested source");
        std::fs::create_dir_all(&source_dir).unwrap();
        let source_path = source_dir.join("main # %.mec");
        std::fs::write(&source_path, "answer := 42\n").unwrap();
        let canonical = source_path.canonicalize().unwrap();

        let request = SourceRequest::from_filesystem_path(&canonical).unwrap();
        assert!(!request.specifier.contains("%3F"));
        assert!(request.specifier.contains("%20"));
        assert!(request.specifier.contains("%C3%BC"));
        assert!(request.specifier.contains("%23"));
        assert!(request.specifier.contains("%25"));

        let resolved = FileSourceResolver::empty()
            .resolve(&request)
            .unwrap()
            .unwrap();
        assert_eq!(resolved.kind, SourceKind::Mech);
        assert_eq!(
            file_uri_to_path(&resolved.canonical_uri)
                .unwrap()
                .canonicalize()
                .unwrap(),
            canonical.canonicalize().unwrap(),
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn resolves_absolute_file_directory_index_extensionless_and_missing() {
        let root = temp_root("resolve-absolute-candidates");
        std::fs::create_dir_all(root.join("module")).unwrap();
        std::fs::write(root.join("main.mec"), "x := 1").unwrap();
        std::fs::write(root.join("module/index.mec"), "x := 2").unwrap();
        std::fs::write(root.join("other.mec"), "x := 3").unwrap();
        let resolver = FileSourceResolver::new(&root);

        let main = resolver
            .resolve(&SourceRequest::new(
                root.join("main.mec").to_string_lossy().to_string(),
            ))
            .unwrap()
            .unwrap();
        assert_eq!(main.name, "main.mec");

        let module = resolver
            .resolve(&SourceRequest::new(
                root.join("module").to_string_lossy().to_string(),
            ))
            .unwrap()
            .unwrap();
        assert_eq!(module.name, "index.mec");

        let other = resolver
            .resolve(&SourceRequest::new(
                root.join("other").to_string_lossy().to_string(),
            ))
            .unwrap()
            .unwrap();
        assert_eq!(other.name, "other.mec");

        assert!(
            resolver
                .resolve(&SourceRequest::new(
                    root.join("missing").to_string_lossy().to_string()
                ))
                .unwrap()
                .is_none()
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
mod capability_tests {
    use super::*;
    use crate::{
        FS_IMPORT, FS_READ, FS_RESOLVE, HostFilesystemAuthority, MECH_TOOL_SUBJECT,
        SERVE_HOST_SUBJECT, SequentialIdGenerator,
    };

    fn temp_root(label: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "mech-resolver-capability-{}-{}",
            label,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        root.canonicalize().unwrap()
    }
    fn resolver(root: &Path, allowed: &Path) -> FileSourceResolver {
        restricted_resolver(root, allowed, [FS_READ, FS_RESOLVE, FS_IMPORT])
    }

    fn restricted_resolver<const N: usize>(
        root: &Path,
        allowed: &Path,
        operations: [&'static str; N],
    ) -> FileSourceResolver {
        let mut ids = SequentialIdGenerator::new();
        let mut authority =
            HostFilesystemAuthority::new(MECH_TOOL_SUBJECT, SharedCapabilityKernel::new());
        authority
            .grant_path(&mut ids, allowed, true, operations)
            .unwrap();
        authority
            .delegate_path_to(&mut ids, SERVE_HOST_SUBJECT, allowed, true, operations)
            .unwrap();
        FileSourceResolver::new(root)
            .with_capabilities(authority.kernel().clone(), SERVE_HOST_SUBJECT)
    }

    #[test]
    fn import_intent_requires_permission_without_a_referrer_even_for_cached_roots() {
        let root = temp_root("inline-import");
        std::fs::write(root.join("dep.mec"), "value := 1\n").unwrap();
        let restricted = restricted_resolver(&root, &root, [FS_RESOLVE, FS_READ]);
        let request = SourceRequest::new("./dep.mec");
        assert!(restricted.resolve(&request).unwrap().is_some());

        let import = crate::resolver::classify_import_specifier("./dep.mec");
        for request in [
            crate::resolver::source_request_for_import(&import, None),
            SourceRequest::import("./dep.mec", None),
            SourceRequest::import("./dep.mec", Some("runtime:program-compiler")),
            SourceRequest::new("./dep.mec").with_referrer("memory://host"),
        ] {
            assert!(request.is_import());
            assert!(restricted.resolve_filesystem_path(&request).is_err());
            let error = restricted.resolve(&request).unwrap_err();
            assert_eq!(error.kind_name(), "CapabilityDenied");
            assert!(error.kind_message().contains(FS_IMPORT), "{error:?}");
            assert!(resolver(&root, &root).resolve(&request).unwrap().is_some());
        }
        assert_eq!(
            restricted
                .normalize_referrer_path("runtime:program-compiler")
                .unwrap(),
            None
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(all(
        feature = "compiler",
        feature = "resident-routing-source",
        not(feature = "no_std")
    ))]
    #[test]
    fn resident_graph_checks_inline_imports_and_uses_the_retained_document_uri() {
        use crate::{RuntimeBuilder, SourceDocument};
        use mech_syntax::document::{DocumentId, Revision, TextSnapshot};

        let root = temp_root("resident-import");
        let sub = root.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        let client = "+> relay/{<quiet>}\nx<m_f64> := 1";
        let relay = include_str!("../../../../examples/draft16/relay.mec");
        std::fs::write(root.join("relay.mec"), relay).unwrap();

        let compiler = |resolver| {
            RuntimeBuilder::new()
                .source_resolver(resolver)
                .build_compiler()
                .unwrap()
        };
        let inline = SourceDocument::parse(
            TextSnapshot::new(DocumentId(1), Revision(0), client).unwrap(),
            Default::default(),
        );
        let restricted = restricted_resolver(&root, &root, [FS_RESOLVE, FS_READ]);
        let mut runtime = RuntimeBuilder::new()
            .source_resolver(restricted.clone())
            .build()
            .unwrap();
        let error = runtime
            .load_source_program(client, crate::ResidentDurabilityPolicy::Volatile)
            .unwrap_err();
        assert_eq!(error.kind_name(), "CapabilityDenied");
        assert!(error.kind_message().contains(FS_IMPORT), "{error:?}");

        let mut denied = compiler(restricted.clone());
        for result in [
            denied.compile_source(client),
            denied.compile_document(&inline),
            denied.compile_interactive_document(&inline),
        ] {
            let error = result.err().expect("product must enforce import admission");
            assert_eq!(error.kind_name(), "CapabilityDenied");
            assert!(error.kind_message().contains(FS_IMPORT), "{error:?}");
        }
        let error = compiler(restricted)
            .compile_executable(&inline, false)
            .err()
            .expect("import must be denied");
        assert_eq!(error.kind_name(), "CapabilityDenied");
        assert!(error.kind_message().contains(FS_IMPORT), "{error:?}");
        compiler(resolver(&root, &root))
            .compile_executable(&inline, false)
            .unwrap();

        // The caller retained the document but dropped its ResolvedSource.
        // Only the sibling under sub/ has a grant, not the root relay.mec.
        std::fs::write(sub.join("relay.mec"), relay).unwrap();
        std::fs::write(sub.join("main.mec"), client).unwrap();
        let local = resolver(&root, &sub);
        let retained = local
            .resolve(&SourceRequest::new("sub/main.mec"))
            .unwrap()
            .unwrap()
            .source_document()
            .unwrap()
            .clone();
        let authorized = compiler(local);
        authorized.compile_executable(&retained, false).unwrap();
        assert!(authorized.compile_executable(&inline, false).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn denies_source_outside_grant() {
        let root = temp_root("outside");
        let allowed = root.join("allowed");
        let outside = root.join("outside");
        std::fs::create_dir_all(&allowed).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(allowed.join("main.mec"), "x := 1\n").unwrap();
        std::fs::write(outside.join("secret.mec"), "x := 2\n").unwrap();
        let resolver = resolver(&root, &allowed);
        assert!(
            resolver
                .resolve(&SourceRequest::new("allowed/main.mec"))
                .unwrap()
                .is_some()
        );
        assert!(
            resolver
                .resolve(&SourceRequest::new("outside/secret.mec"))
                .is_err()
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn source_grant_does_not_require_ancestor_manifest_access() {
        let root = temp_root("manifest-outside-grant");
        let allowed = root.join("allowed");
        std::fs::create_dir_all(&allowed).unwrap();
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"sample\"\nversion = \"1.0.0\"\n",
        )
        .unwrap();
        std::fs::write(allowed.join("main.mec"), "value := 1\n").unwrap();
        let resolved = resolver(&root, &allowed)
            .resolve(&SourceRequest::new("allowed/main.mec"))
            .unwrap()
            .unwrap();
        assert!(resolved.nominal_origin.is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn denies_include_outside_grant() {
        let root = temp_root("include");
        let allowed = root.join("allowed");
        let outside = root.join("outside");
        std::fs::create_dir_all(&allowed).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(allowed.join("main.mec"), "{../outside/secret.mec}\n").unwrap();
        std::fs::write(outside.join("secret.mec"), "x := 2\n").unwrap();
        let resolver = resolver(&root, &allowed);
        assert!(
            resolver
                .resolve(&SourceRequest::new("allowed/main.mec"))
                .is_err()
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn imported_source_requires_import_capability_for_each_include() {
        let root = temp_root("nested-import-include");
        let allowed = root.join("allowed");
        std::fs::create_dir_all(&allowed).unwrap();

        let main = allowed.join("main.mec");
        let child = allowed.join("child.mec");
        let grandchild = allowed.join("grandchild.mec");
        std::fs::write(&main, "{child.mec}\n").unwrap();
        std::fs::write(&child, "{grandchild.mec}\n").unwrap();
        std::fs::write(&grandchild, "x := 1\n").unwrap();

        let mut ids = SequentialIdGenerator::new();
        let mut authority =
            HostFilesystemAuthority::new(MECH_TOOL_SUBJECT, SharedCapabilityKernel::new());
        authority
            .grant_path(&mut ids, &allowed, true, [FS_READ, FS_RESOLVE])
            .unwrap();
        authority
            .grant_path(&mut ids, &main, false, [FS_IMPORT])
            .unwrap();
        authority
            .grant_path(&mut ids, &child, false, [FS_IMPORT])
            .unwrap();
        authority
            .delegate_path_to(
                &mut ids,
                SERVE_HOST_SUBJECT,
                &allowed,
                true,
                [FS_READ, FS_RESOLVE],
            )
            .unwrap();
        authority
            .delegate_path_to(&mut ids, SERVE_HOST_SUBJECT, &main, false, [FS_IMPORT])
            .unwrap();
        authority
            .delegate_path_to(&mut ids, SERVE_HOST_SUBJECT, &child, false, [FS_IMPORT])
            .unwrap();
        let resolver = FileSourceResolver::new(&root)
            .with_capabilities(authority.kernel().clone(), SERVE_HOST_SUBJECT);

        assert!(
            resolver
                .resolve(&SourceRequest::new("allowed/main.mec"))
                .is_ok()
        );
        for referrer in [Some("memory://parent.mec"), None] {
            assert!(
                resolver
                    .resolve(&SourceRequest::import("allowed/main.mec", referrer))
                    .is_err()
            );
        }

        std::fs::remove_dir_all(root).unwrap();
    }
}
