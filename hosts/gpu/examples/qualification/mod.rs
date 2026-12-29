//! Single-document frontend shared by the array qualification drivers.
use mech_engine::{CanonicalSourceFrontend, ProgramArtifact};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};

// Follow the runtime's choice of type environment. Check and link with the
// same catalog used for lowering, and propagate checker errors before codegen.
pub(super) fn source_artifact(
    id: DocumentId,
    source: &str,
    catalog: std::sync::Arc<mech_core::FunctionCatalog>,
) -> Result<ProgramArtifact, String> {
    let parsed = parse_canonical_document(
        TextSnapshot::new(id, Revision(1), source).map_err(|e| format!("source: {e:?}"))?,
        ParseConfig::default(),
    );
    if !parsed.is_strictly_clean() {
        return Err(format!("parse: {:?}", parsed.diagnostics));
    }
    let syntax = DocumentSyntax::cast(parsed.syntax()).ok_or("expected document syntax")?;
    let frontend = CanonicalSourceFrontend;
    let product = if frontend.needs_type_environment(&syntax) {
        let module = frontend.check_module(&syntax, "main", &[], Some(catalog.clone()))?;
        let mut program = mech_engine::draft16::Program::default();
        program.link(module)?;
        frontend.compile_checked_calls(&syntax, &program, "main", catalog)
    } else {
        frontend.compile_document_with_catalog(&syntax, catalog)
    }
    .map_err(|e| format!("frontend: {e:?}"))?;
    product
        .compile_artifact()
        .map_err(|e| format!("artifact: {e:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structural_fields_do_not_authorize_implicit_nominal_construction() {
        let source = "<factors> := <{gain<f64>}>\nread(x<factors>) => <f64> := x.gain.\nvalue := read({gain: 2.0})\n";
        let catalog = mech_stdlib::source_catalog();
        source_artifact(DocumentId(1), source, catalog.clone()).unwrap();
        let nominal = source.replacen(":=", "::=", 1);
        let error = source_artifact(DocumentId(1), &nominal, catalog)
            .err()
            .expect("nominal check");
        assert!(error.contains("explicit constructor"), "{error}");
    }

    #[test]
    fn symbolic_extents_are_checked_before_artifact_generation() {
        let catalog = mech_stdlib::source_catalog();
        let valid = "scale(x<[f64]:1,*n>) => <[f64]:1,n> := x * 2.\nrow := scale([1 2 3])\n";
        source_artifact(DocumentId(1), valid, catalog.clone()).unwrap();
        let bad =
            "pair(x<[f64]:1,*n>, y<[f64]:1,n>) => <f64> := 0.\ntotal := pair([1 2 3], [1 2])\n";
        let error = source_artifact(DocumentId(1), bad, catalog)
            .err()
            .expect("shape check");
        assert!(error.contains("shape mismatch"), "{error}");
    }

    #[test]
    fn unit_conversion_uses_the_linked_frontend() {
        let catalog = mech_stdlib::source_catalog();
        let source = "x<ft> := 3\ny<m> := x";
        source_artifact(DocumentId(1), source, catalog).unwrap();
    }

    #[test]
    fn plain_fp32_arrays_keep_their_input() {
        let artifact = source_artifact(
            DocumentId(130),
            "a := A<[f32]:1,_>\na",
            mech_stdlib::source_catalog(),
        )
        .unwrap();
        let [port] = artifact.inputs() else {
            panic!("expected one matrix input")
        };
        let ty = artifact.schemas().get(port.schema).unwrap();
        assert!(matches!(
            ty.body(),
            mech_core::SchemaBody::Matrix { element, .. }
                if element.as_ref() == &mech_core::SchemaBody::FloatingPoint(mech_core::FloatWidth::W32)
        ));
    }
}
