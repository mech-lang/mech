//! Retained source ownership prepared for the coordinated product cutover.

use std::sync::{Arc, OnceLock};

use mech_syntax::document::{
    AstNode, DiagnosticStore, DocumentScopeId, DocumentSession, DocumentStream, DocumentSyntax,
    GreenNode, ParseConfig, Revision, SourceError, StreamError, StreamState, SyntaxNode,
    SyntaxSnapshot, TextSnapshot,
    parser::{ParsedDocumentTree, parse_canonical_document_tree},
};

use super::{CanonicalDocumentIndex, CanonicalSourceIndexError};

/// One complete source revision and its canonical syntax, including diagnostics.
///
/// Parsing this record declares finite input. Streaming callers must keep their
/// `DocumentStream` until application submission; a provisional preview is not
/// an executable source record. No constructor accepts an arbitrary snapshot.
///
/// The coordinated cutover replaces product AST caches with this owner. It is
/// not a second tree field or a parser selector on the shipping source record.
#[derive(Clone, Debug)]
pub struct SourceDocument {
    syntax: SourceDocumentSyntax,
    // A DocumentId is a one-way hash. Retain the resolver's original spelling
    // so a document compiled without its ResolvedSource still owns its imports.
    canonical_uri: Option<Arc<str>>,
    // Nominal metadata can change on a shared revision. Resolver facts depend
    // only on its immutable syntax, including its source ranges and diagnostics.
    index: Arc<OnceLock<Result<Arc<CanonicalDocumentIndex>, SourceDocumentIndexError>>>,
    nominal_origin: Option<mech_core::CanonicalNominalPath>,
    nominal_package_id: Option<String>,
    ieee_intermediates: bool,
}

#[derive(Clone, Debug)]
enum SourceDocumentSyntax {
    Tree(Arc<ParsedSourceDocument>),
    Indexed(Arc<SyntaxSnapshot>),
}

#[derive(Debug)]
struct ParsedSourceDocument {
    tree: ParsedDocumentTree,
    snapshot: OnceLock<SyntaxSnapshot>,
}

impl PartialEq for SourceDocument {
    fn eq(&self, other: &Self) -> bool {
        self.nominal_origin == other.nominal_origin
            && self.nominal_package_id == other.nominal_package_id
            && self.ieee_intermediates == other.ieee_intermediates
            && (self.shares_parse_with(other)
                || (self.source().document() == other.source().document()
                    && self.source().revision() == other.source().revision()
                    && self.diagnostics() == other.diagnostics()
                    && same_syntax_identity(self.root(), other.root())
                    && self.source().to_contiguous_string()
                        == other.source().to_contiguous_string()))
    }
}

// Compare the complete ordered graph: scope/result ownership uses IDs, and a
// fresh parse may preserve every structural hash while changing those owners.
// An explicit stack also handles deeply nested retained input without recursion.
fn same_syntax_identity(left: &Arc<GreenNode>, right: &Arc<GreenNode>) -> bool {
    use mech_syntax::document::GreenElement;
    let mut pending = vec![(left, right)];
    while let Some((left, right)) = pending.pop() {
        if Arc::ptr_eq(left, right) {
            continue;
        }
        if left.id != right.id
            || left.kind != right.kind
            || left.flags != right.flags
            || left.text_len != right.text_len
            || left.structural_hash != right.structural_hash
            || left.children.len() != right.children.len()
        {
            return false;
        }
        for (left, right) in left.children.iter().zip(right.children.iter()) {
            match (left, right) {
                (GreenElement::Node(left), GreenElement::Node(right)) => {
                    pending.push((left, right))
                }
                (GreenElement::Token(left), GreenElement::Token(right)) => {
                    if left.id != right.id
                        || left.kind != right.kind
                        || left.flags != right.flags
                        || left.text_len != right.text_len
                        || left.text_hash != right.text_hash
                    {
                        return false;
                    }
                }
                _ => return false,
            }
        }
    }
    true
}

impl Eq for SourceDocument {}

/// Admission distinguishes invalid syntax from conflicts in a local resolver owner.
#[derive(Clone, Debug)]
pub enum SourceDocumentIndexError {
    Syntax(CanonicalSourceIndexError),
    AddressTargets {
        owner: DocumentScopeId,
        error: Box<mech_core::MechError>,
    },
}

impl std::fmt::Display for SourceDocumentIndexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Syntax(error) => error.fmt(f),
            Self::AddressTargets { owner, error } => {
                write!(f, "{} in {owner:?}", error.kind_message())
            }
        }
    }
}
impl std::error::Error for SourceDocumentIndexError {}

impl mech_core::MechErrorKind for SourceDocumentIndexError {
    fn name(&self) -> &str {
        "SourceDocumentIndexError"
    }

    fn message(&self) -> String {
        self.to_string()
    }
}

impl SourceDocument {
    /// Validate reserved standalone identities wherever source provenance enters
    /// a host. Package namespaces are authoritative resolver inputs.
    pub fn validate_nominal_provenance(
        origin: Option<&mech_core::CanonicalNominalPath>,
        package_id: Option<&str>,
    ) -> mech_core::MResult<()> {
        if origin.is_some_and(|origin| {
            origin
                .segments()
                .first()
                .is_some_and(|namespace| namespace == "mech:standalone")
                && (!matches!(origin.segments(), [_, owner] if uuid::Uuid::parse_str(owner)
                .is_ok_and(|uuid| uuid.get_variant() == uuid::Variant::RFC4122
                    && uuid.get_version_num() == 7 && uuid.to_string() == *owner))
                    || package_id.is_some())
        }) {
            return Err(mech_core::MechError::new(
                mech_core::GenericError {
                    msg: "standalone nominal provenance is invalid; regenerate the bundle"
                        .to_owned(),
                },
                None,
            )
            .with_compiler_loc());
        }
        Ok(())
    }

    /// Allocate a durable owner for one standalone document or interactive session.
    /// The reserved virtual package cannot collide with a Cargo package name.
    /// Hosts that save editable documents must retain this origin alongside the
    /// source; neither source text nor its transport URI defines nominal identity.
    pub fn new_standalone_origin() -> mech_core::CanonicalNominalPath {
        mech_core::CanonicalNominalPath::new(vec![
            "mech:standalone".to_owned(),
            uuid::Uuid::now_v7().to_string(),
        ])
        .expect("the reserved standalone namespace and UUID are valid path segments")
    }

    /// Admit an explicitly standalone document without replacing package provenance.
    /// Call once when creating its owner, then retain the origin across revisions.
    pub fn with_standalone_nominal_origin(mut self) -> Self {
        if self.nominal_origin.is_none() {
            self.nominal_origin = Some(Self::new_standalone_origin());
        }
        self
    }

    /// Allow IEEE binary64 intermediates in this source program.
    /// Checked arithmetic is the default. Published results must remain finite.
    /// This keeps the original parse and resolver index shared.
    pub fn with_ieee_intermediates(mut self, enabled: bool) -> Self {
        self.ieee_intermediates = enabled;
        self
    }

    pub fn ieee_intermediates(&self) -> bool {
        self.ieee_intermediates
    }

    /// Configure direct semantic compilation with this document's retained identity.
    /// Unowned resolver documents still require their defining package provenance.
    pub fn canonical_frontend(&self) -> mech_engine::CanonicalSourceFrontend {
        self.nominal_origin
            .as_ref()
            .map_or(mech_engine::CanonicalSourceFrontend, |origin| {
                mech_engine::CanonicalSourceFrontend.with_nominal_origin(origin.clone())
            })
            .with_ieee_intermediates(self.ieee_intermediates)
    }

    /// Attach the defining package and module namespace supplied by the
    /// resolver. Nominal declarations require this before compilation.
    pub fn with_nominal_origin(mut self, origin: mech_core::CanonicalNominalPath) -> Self {
        self.nominal_origin = Some(origin);
        self
    }

    /// Replace the defining origin and its optional package discriminator together.
    /// A new origin must not inherit a discriminator belonging to the old owner.
    pub fn with_nominal_provenance(
        mut self,
        origin: mech_core::CanonicalNominalPath,
        package_id: Option<String>,
    ) -> Self {
        self.nominal_origin = Some(origin);
        self.nominal_package_id = package_id;
        self
    }

    pub fn nominal_origin(&self) -> Option<&mech_core::CanonicalNominalPath> {
        self.nominal_origin.as_ref()
    }

    pub fn with_nominal_package_id(mut self, package_id: impl Into<String>) -> Self {
        self.nominal_package_id = Some(package_id.into());
        self
    }

    pub fn nominal_package_id(&self) -> Option<&str> {
        self.nominal_package_id.as_deref()
    }

    /// Parse the exact resolver-owned text under a stable document identity.
    /// The canonical URI selects the document owner; the caller supplies the
    /// revision so replacements can retain an explicit revision sequence.
    pub fn parse_resolved(
        canonical_uri: &str,
        revision: Revision,
        source: impl Into<Arc<str>>,
        config: ParseConfig,
    ) -> Result<Self, SourceError> {
        Ok(Self::parse(
            TextSnapshot::new(
                mech_syntax::document::DocumentId(mech_core::hash_str(canonical_uri)),
                revision,
                source,
            )?,
            config,
        )
        .with_canonical_uri(canonical_uri))
    }

    pub(super) fn with_canonical_uri(mut self, uri: &str) -> Self {
        if self.canonical_uri.is_none() {
            self.canonical_uri = Some(Arc::from(uri));
        }
        self
    }

    /// The base for resolving relative imports, if supplied by the owner.
    pub fn canonical_uri(&self) -> Option<&str> {
        self.canonical_uri.as_deref()
    }

    /// Retain exactly the supplied text and revision, without trimming. Malformed
    /// source is retained so infallible builders can report it at later admission.
    pub fn parse(source: TextSnapshot, config: ParseConfig) -> Self {
        Self {
            syntax: SourceDocumentSyntax::Tree(Arc::new(ParsedSourceDocument {
                tree: parse_canonical_document_tree(source, config),
                snapshot: OnceLock::new(),
            })),
            canonical_uri: None,
            index: Default::default(),
            nominal_origin: None,
            nominal_package_id: None,
            ieee_intermediates: false,
        }
    }

    /// Adopt the stream's finalized canonical result without parsing again.
    ///
    /// Submission and scheduling remain the caller's responsibility. This method
    /// neither finishes an open stream nor admits its finite preview. Limited and
    /// cancelled streams stay with their diagnostic owner. A finished malformed
    /// document can be retained, but still fails strict index/execution admission.
    pub fn from_finished_stream(stream: &mut DocumentStream) -> Result<Self, StreamError> {
        match stream.state() {
            StreamState::Finished => Ok(Self {
                syntax: SourceDocumentSyntax::Indexed(stream.materialize()?),
                canonical_uri: None,
                index: Default::default(),
                nominal_origin: None,
                nominal_package_id: None,
                ieee_intermediates: false,
            }),
            StreamState::Open | StreamState::Finishing => Err(StreamError::NotFinal),
            state => Err(StreamError::Closed(state)),
        }
    }

    /// Retain an explicitly finite editor revision, sharing its canonical tree
    /// and preserving node identities. Later session edits cannot mutate it.
    /// This does not accept a streaming preview or an arbitrary SyntaxSnapshot.
    pub fn from_session(session: &DocumentSession) -> Self {
        Self {
            syntax: SourceDocumentSyntax::Indexed(Arc::new(session.snapshot().clone())),
            canonical_uri: None,
            index: Default::default(),
            nominal_origin: None,
            nominal_package_id: None,
            ieee_intermediates: false,
        }
    }

    /// Materialize the node and restart indexes when the complete snapshot is needed.
    pub fn snapshot(&self) -> &SyntaxSnapshot {
        match &self.syntax {
            SourceDocumentSyntax::Tree(parsed) => parsed
                .snapshot
                .get_or_init(|| parsed.tree.clone().into_snapshot()),
            SourceDocumentSyntax::Indexed(snapshot) => snapshot,
        }
    }

    pub fn source(&self) -> &TextSnapshot {
        match &self.syntax {
            SourceDocumentSyntax::Tree(parsed) => parsed.tree.source(),
            SourceDocumentSyntax::Indexed(snapshot) => &snapshot.source,
        }
    }

    fn root(&self) -> &Arc<GreenNode> {
        match &self.syntax {
            SourceDocumentSyntax::Tree(parsed) => parsed.tree.root(),
            SourceDocumentSyntax::Indexed(snapshot) => &snapshot.root,
        }
    }

    fn diagnostics(&self) -> &DiagnosticStore {
        match &self.syntax {
            SourceDocumentSyntax::Tree(parsed) => parsed.tree.diagnostics(),
            SourceDocumentSyntax::Indexed(snapshot) => &snapshot.diagnostics,
        }
    }

    pub(crate) fn shares_parse_with(&self, other: &Self) -> bool {
        match (&self.syntax, &other.syntax) {
            (SourceDocumentSyntax::Tree(left), SourceDocumentSyntax::Tree(right)) => {
                Arc::ptr_eq(left, right)
            }
            (SourceDocumentSyntax::Indexed(left), SourceDocumentSyntax::Indexed(right)) => {
                Arc::ptr_eq(left, right)
            }
            _ => false,
        }
    }

    pub fn document(&self) -> DocumentSyntax {
        match &self.syntax {
            SourceDocumentSyntax::Tree(parsed) => parsed.tree.document(),
            SourceDocumentSyntax::Indexed(snapshot) => DocumentSyntax::cast(SyntaxNode::new_root(
                snapshot.root.clone(),
                snapshot.source.clone(),
            ))
            .expect("canonical document parser owns the document root"),
        }
    }

    pub fn is_strictly_clean(&self) -> bool {
        match &self.syntax {
            SourceDocumentSyntax::Tree(parsed) => parsed.tree.is_strictly_clean(),
            SourceDocumentSyntax::Indexed(snapshot) => snapshot.is_strictly_clean(),
        }
    }

    /// Project all local owners only after strict admission. A failed document
    /// cannot publish an index of the clean declarations preceding its error.
    /// Actual resolved binding compilation remains the semantic owner's job.
    pub fn index(&self) -> Result<CanonicalDocumentIndex, SourceDocumentIndexError> {
        self.shared_index().map(|index| (*index).clone())
    }

    fn shared_index(&self) -> Result<Arc<CanonicalDocumentIndex>, SourceDocumentIndexError> {
        self.index
            .get_or_init(|| self.build_index().map(Arc::new))
            .clone()
    }

    fn build_index(&self) -> Result<CanonicalDocumentIndex, SourceDocumentIndexError> {
        if !self.is_strictly_clean() {
            let snapshot = self.snapshot();
            return Err(SourceDocumentIndexError::Syntax(
                CanonicalSourceIndexError {
                    document: snapshot.document,
                    revision: snapshot.revision,
                    range: snapshot
                        .diagnostics
                        .iter()
                        .find_map(|diagnostic| {
                            diagnostic
                                .primary
                                .resolve(snapshot.revision, &snapshot.nodes)
                        })
                        .unwrap_or_else(|| self.source().full_range()),
                    message: "cannot index an invalid retained source document",
                },
            ));
        }
        let index = CanonicalDocumentIndex::from_document(&self.document())
            .map_err(SourceDocumentIndexError::Syntax)?;
        index.root.validate_address_targets().map_err(|error| {
            SourceDocumentIndexError::AddressTargets {
                owner: index.owner,
                error: Box::new(error),
            }
        })?;
        for local in &index.mika {
            local.index.validate_address_targets().map_err(|error| {
                SourceDocumentIndexError::AddressTargets {
                    owner: local.owner.section.scope_id(),
                    error: Box::new(error),
                }
            })?;
        }
        Ok(index)
    }

    /// Keep the retained diagnostic owner when projecting an index refusal into
    /// the runtime's existing error representation. File and inline admission
    /// use this boundary; neither reparses source nor publishes a partial index.
    pub(crate) fn index_with_diagnostics(&self) -> mech_core::MResult<Arc<CanonicalDocumentIndex>> {
        self.shared_index().map_err(|error| {
            let range = match &error {
                SourceDocumentIndexError::Syntax(error) => Some(error.range),
                SourceDocumentIndexError::AddressTargets { .. } => None,
            };
            let details = (!self.is_strictly_clean())
                .then(|| {
                    let snapshot = self.snapshot();
                    let mut details = String::new();
                    for diagnostic in snapshot.diagnostics.iter() {
                        details.push_str(&mech_syntax::document::render_plain(
                            diagnostic,
                            self.source(),
                            &snapshot.nodes,
                        ));
                        if let Some(range) = diagnostic
                            .primary
                            .resolve(snapshot.revision, &snapshot.nodes)
                        {
                            details.push_str(&format!(
                                "  source bytes {}..{}\n",
                                range.start.0, range.end.0
                            ));
                        }
                    }
                    details
                })
                .filter(|details| !details.is_empty());
            let mut error = mech_core::MechError::new(error, details);
            if let Some(range) = range {
                let location = |offset| {
                    let (line, column) = self.source().line_index().line_and_byte_column(offset);
                    mech_core::SourceLocation {
                        row: line + 1,
                        col: column.0 as usize + 1,
                    }
                };
                error.program_range = Some(mech_core::SourceRange {
                    start: location(range.start),
                    end: location(range.end),
                });
            }
            error
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_syntax::document::{GreenElement, parse_canonical_document};

    #[test]
    fn finite_sources_share_one_snapshot_built_on_demand() {
        let default_fuel = ParseConfig::default().limits.fuel;
        for (text, fuel, clean) in [
            ("answer := (1 + 2)
", default_fuel, true),
            ("answer := (1 + )
", default_fuel, false),
            ("answer := (1 + 2)
", 0, false),
        ] {
            let mut config = ParseConfig::default();
            config.limits.fuel = fuel;
            let document =
                SourceDocument::parse_resolved("memory:deferred", Revision(2), text, config)
                    .unwrap();
            let copy = document.clone();
            let SourceDocumentSyntax::Tree(parsed) = &document.syntax else {
                panic!("finite sources retain a deferred snapshot");
            };
            assert!(document.shares_parse_with(&copy));
            assert_eq!(document.is_strictly_clean(), clean);
            assert_eq!(
                document.document().syntax().source().revision(),
                Revision(2)
            );
            if clean {
                document.index().unwrap();
            }
            assert!(parsed.snapshot.get().is_none());

            let expected = parse_canonical_document(document.source().clone(), config);
            let snapshot = document.snapshot();
            assert!(std::ptr::eq(snapshot, copy.snapshot()));
            assert_eq!(snapshot.diagnostics, expected.diagnostics);
            assert_eq!(snapshot.stats, expected.stats);
            assert!(snapshot.nodes.nodes().eq(expected.nodes.nodes()));
            assert_eq!(snapshot.nodes.token_count(), expected.nodes.token_count());
            assert_eq!(snapshot.restarts.as_slice(), expected.restarts.as_slice());
            assert!(same_syntax_identity(&snapshot.root, &expected.root));
        }
    }

    #[test]
    fn index_belongs_to_one_immutable_revision() {
        let parse = |revision, source| {
            SourceDocument::parse_resolved(
                "memory:index",
                Revision(revision),
                source,
                ParseConfig::default(),
            )
            .unwrap()
        };
        let original = parse(1, "answer := @env/HOME\n");
        let copy = original.clone().with_nominal_package_id("other-package");
        assert!(copy.index.get().is_none());
        let first = original.index().unwrap();
        assert!(copy.index.get().is_some());
        assert_eq!(first.root.address_references[0].reference.name, "HOME");
        let mut owned = copy.index().unwrap();
        owned.root.address_references.clear();
        assert_eq!(original.index().unwrap().root.address_references.len(), 1);
        let next = parse(2, "answer := @env/USER\n");
        assert!(next.index.get().is_none());
        assert_eq!(
            next.index().unwrap().root.address_references[0]
                .reference
                .name,
            "USER"
        );
    }

    #[test]
    #[ignore = "manual source-admission phase profiler; no timing assertions"]
    fn profile_source_document_phases() {
        let path = std::env::var_os("MECH_PROFILE_SOURCE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../examples/ekf/localization.mec")
            });
        let source = std::fs::read_to_string(&path).unwrap();
        let bytes = source.len();
        let started = std::time::Instant::now();
        let document = SourceDocument::parse_resolved(
            "memory:source-phase-profile",
            Revision(0),
            source,
            ParseConfig::default(),
        )
        .unwrap();
        let parse = started.elapsed();
        let started = std::time::Instant::now();
        let first_index = document.index();
        let index = started.elapsed();
        let started = std::time::Instant::now();
        let second_index = document.index();
        let repeated_index = started.elapsed();
        eprintln!(
            "source_profile path={} bytes={} clean={} parse_ms={:.3} index_ms={:.3} repeated_index_ms={:.3} first_index_ok={} second_index_ok={} stats={:?}",
            path.display(),
            bytes,
            document.is_strictly_clean(),
            parse.as_secs_f64() * 1000.0,
            index.as_secs_f64() * 1000.0,
            repeated_index.as_secs_f64() * 1000.0,
            first_index.is_ok(),
            second_index.is_ok(),
            document.snapshot().stats,
        );
        assert!(document.is_strictly_clean());
        assert!(first_index.is_ok());
        assert!(second_index.is_ok());
    }

    fn change_descendant_identity(node: &mut GreenNode, token: bool) -> bool {
        let mut children = node.children.to_vec();
        let mut changed = false;
        for child in &mut children {
            match child {
                GreenElement::Node(child) if !token => {
                    Arc::make_mut(child).id.0 += 10_000;
                    changed = true;
                }
                GreenElement::Node(child) => {
                    changed = change_descendant_identity(Arc::make_mut(child), token);
                }
                GreenElement::Token(child) if token => {
                    child.id.0 += 10_000;
                    changed = true;
                }
                _ => {}
            }
            if changed {
                break;
            }
        }
        node.children = children.into();
        changed
    }

    #[test]
    fn equality_compares_descendant_node_and_token_ids_even_when_root_matches() {
        let original = SourceDocument::parse_resolved(
            "memory:ids",
            Revision(0),
            "answer := 1\n",
            ParseConfig::default(),
        )
        .unwrap();
        for token in [false, true] {
            let mut snapshot = original.snapshot().clone();
            assert!(change_descendant_identity(
                Arc::make_mut(&mut snapshot.root),
                token
            ));
            assert_eq!(original.root().id, snapshot.root.id);
            assert_eq!(
                original.root().structural_hash,
                snapshot.root.structural_hash
            );
            let changed = SourceDocument {
                syntax: SourceDocumentSyntax::Indexed(Arc::new(snapshot)),
                ..original.clone()
            };
            assert_ne!(original, changed);
        }
    }
}
