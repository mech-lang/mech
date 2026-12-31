use super::*;
use crate::native_artifact::program::compact::{flow::Flow, recipes};
use cranelift_codegen::ir::Function;
use cranelift_frontend::FunctionBuilderContext;
use mech_engine::{CanonicalSourceFrontend, ProgramArtifact};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};

fn selected(artifact: &ProgramArtifact) -> (usize, Vec<u64>) {
    let catalog = mech_stdlib::source_catalog();
    let plan =
        mech_engine::native_artifact::lower_native_program_artifact_with_definition_table_limit(
            artifact,
            &catalog,
            u64::MAX,
        )
        .unwrap();
    let prepared = PreparedNativeProgram::prepare(artifact, &catalog, plan).unwrap();
    let plan = prepared.plan();
    let layout = Layout::derive(plan).unwrap();
    let flow = Flow::derive(plan).unwrap();
    let actions = (0..plan.blocks().len())
        .map(|site| recipes::derive(plan, &layout, site))
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let owners = OwnerFlow::derive(plan, &layout, &flow, &actions).unwrap();
    let mut function = Function::new();
    let mut context = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut function, &mut context);
    let entry = b.create_block();
    b.switch_to_block(entry);
    let zero = b.ins().iconst(types::I64, 0);
    let proved = prepared
        .metadata()
        .numeric_maps
        .regions
        .iter()
        .filter_map(|region| Overwrite::derive(&mut b, plan, &layout, &owners, region, zero))
        .collect::<Vec<_>>();
    let fills = proved
        .iter()
        .filter_map(|proof| {
            let (producer, _) = proof.literal_product_fill?;
            proof.gram_fill(producer as usize)
        })
        .collect();
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    (proved.len(), fills)
}

#[test]
fn diagonal_overwrite_requires_a_fresh_sole_use_same_cell_and_immutable_fill() {
    let source = "base := data<[f64]> * factor<f64>\n\
        patched := [[((i == j)? | true => fill<f64> | false => base[i,j]) | i <- 1u64..=nr<u64>]' | j <- 1u64..=nc<u64>]\n\
        patched\n";
    let gram = format!(
        "input := data<[f64]>\n{}",
        source.replace("data<[f64]> * factor<f64>", "input' ** input")
    );
    let literal = gram.replace("fill<f64>", "2.5");
    for (source, expected, fill) in [
        (source.to_owned(), 1, None),
        (source.replace("base[i,j]", "base[j,i]"), 0, None),
        (source.replace(" * factor<f64>", ""), 0, None),
        (
            source.replace("\npatched\n", "\n(base, patched)\n"),
            0,
            None,
        ),
        (
            source.replace("true => fill<f64>", "true => base[i,j] + fill<f64>"),
            0,
            None,
        ),
        (source.replace("i <- 1u64", "i <- 2u64"), 0, None),
        (gram, 1, None),
        // The update can reuse the checked view, but must not skip a
        // diagonal product that can fail the preceding finite check.
        (literal.clone(), 1, None::<u64>),
        (
            literal.replace("\npatched\n", "\n(base, patched)\n"),
            0,
            None,
        ),
        (literal.replace("base[i,j]", "base[j,i]"), 0, None),
    ] {
        let parsed = parse_canonical_document(
            TextSnapshot::new(DocumentId(349), Revision(1), source.as_str()).unwrap(),
            ParseConfig::default(),
        );
        assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
        let artifact = CanonicalSourceFrontend
            .compile_document_with_catalog(
                &DocumentSyntax::cast(parsed.syntax()).unwrap(),
                mech_stdlib::source_catalog(),
            )
            .unwrap()
            .compile_artifact()
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for form in [artifact, decoded] {
            assert_eq!(
                selected(&form),
                (expected, fill.into_iter().collect()),
                "{source}"
            );
        }
    }
}
