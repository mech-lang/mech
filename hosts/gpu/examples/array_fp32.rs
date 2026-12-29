use mech_engine::CanonicalSourceFrontend;
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};
fn err(e: impl std::fmt::Debug) -> String {
    format!("{e:?}")
}
fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    if a.len() != 5 {
        return Err("usage: array_fp32 source.mec output-dir shapes-json constants-json".into());
    }
    let src = std::fs::read_to_string(&a[1]).map_err(err)?;
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(130), Revision(1), src.as_str()).map_err(err)?,
        ParseConfig::default(),
    );
    if !parsed.is_strictly_clean() {
        return Err(err(parsed.diagnostics));
    }
    let syntax = DocumentSyntax::cast(parsed.syntax()).unwrap();
    let art = CanonicalSourceFrontend
        .compile_document_with_catalog(&syntax, mech_stdlib::source_catalog())
        .map_err(err)?
        .compile_artifact()
        .map_err(err)?;
    let plan = mech_gpu::ComputeLowerer.array_fp32(
        &art,
        &serde_json::from_str(&a[3]).map_err(err)?,
        &serde_json::from_str(&a[4]).map_err(err)?,
    )?;
    let dir = std::path::Path::new(&a[2]);
    std::fs::create_dir_all(dir).map_err(err)?;
    std::fs::write(
        dir.join("plan.json"),
        serde_json::to_vec_pretty(&plan).map_err(err)?,
    )
    .map_err(err)?;
    std::fs::write(dir.join("kernels.hpp"), plan.cpu).map_err(err)?;
    std::fs::write(dir.join("kernels.metal"), plan.metal).map_err(err)?;
    Ok(())
}
