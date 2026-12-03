use mech_engine::{CanonicalSourceFrontend, native_artifact::lower_native_program_artifact};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};

fn main() {
    let path = std::env::args_os().nth(1).expect("Mech source path");
    let source = std::fs::read_to_string(path).unwrap();
    let catalog = mech_stdlib::source_catalog();
    let snapshot = TextSnapshot::new(DocumentId(1), Revision(1), source.as_str()).unwrap();
    let parsed = parse_canonical_document(snapshot, ParseConfig::default());
    assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
    let doc = DocumentSyntax::cast(parsed.syntax()).unwrap();
    let artifact = CanonicalSourceFrontend
        .compile_document_with_catalog(&doc, catalog.clone()).unwrap()
        .compile_artifact().unwrap();
    let plan = lower_native_program_artifact(&artifact, &catalog).unwrap();
    println!("{}", serde_json::to_string_pretty(&plan).unwrap());
}
