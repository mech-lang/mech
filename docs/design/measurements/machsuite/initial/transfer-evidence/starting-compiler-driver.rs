//! Ask the historical compiler to emit its existing compact entry.
use mech_engine::{CanonicalSourceFrontend, decode_program_artifact_bytecode_v1, encode_program_artifact_bytecode_v1};
use mech_gpu::native_artifact::emit_compact_closed_object_for_diagnostic;
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};
use std::{fs, path::Path};
use serde_json::json;

fn error(message: impl std::fmt::Debug) -> String {
    format!("{message:?}")
}

fn emit() -> Result<(), String> {
    let arguments: Vec<_> = std::env::args().collect();
    let [_, source, _, _, mode] = arguments.as_slice() else {
        return Err("expected SOURCE INPUTS 0 emit-compact=OBJECT".into());
    };
    let (path, decoded) = mode
        .strip_prefix("emit-compact=")
        .map(|path| (path, false))
        .or_else(|| mode.strip_prefix("emit-compact-decoded=").map(|path| (path, true)))
        .ok_or("expected compact emission")?;
    let source = fs::read_to_string(source).map_err(error)?;
    let catalog = mech_stdlib::source_catalog();
    let text = TextSnapshot::new(DocumentId(0x504f4c59), Revision(1), source.as_str()).map_err(error)?;
    let parsed = parse_canonical_document(text, ParseConfig::default());
    if !parsed.is_strictly_clean() {
        return Err(format!("parse: {:?}", parsed.diagnostics));
    }
    let syntax = DocumentSyntax::cast(parsed.syntax()).ok_or("missing canonical document")?;
    let product = CanonicalSourceFrontend
        .compile_document_with_catalog(&syntax, catalog.clone()).map_err(error)?;
    let original = product.compile_artifact().map_err(error)?;
    let restored;
    let artifact = if decoded {
        let image = encode_program_artifact_bytecode_v1(&original).map_err(error)?;
        restored = decode_program_artifact_bytecode_v1(&image).map_err(error)?;
        &restored
    } else {
        &original
    };
    let (object, plan) = emit_compact_closed_object_for_diagnostic(artifact, &catalog).map_err(error)?;
    let object_path = Path::new(path);
    let metadata = object_path.with_extension("metadata.json");
    fs::write(object_path, object).map_err(error)?;
    fs::write(&metadata, serde_json::to_vec_pretty(&plan).map_err(error)?).map_err(error)?;
    println!("{}", json!({"status":"ok","mode":"emit-compact","path":object_path,"metadata":metadata}));
    Ok(())
}

fn main() {
    if let Err(problem) = emit() {
        eprintln!("{problem}");
        std::process::exit(1);
    }
}
