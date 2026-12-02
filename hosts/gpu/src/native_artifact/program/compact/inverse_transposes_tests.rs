use super::*;
use crate::native_artifact::program::compact::recipes;
use cranelift_frontend::FunctionBuilderContext;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Module, default_libcall_names};
use mech_engine::{CanonicalSourceFrontend, ProgramArtifact};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};
fn selected(artifact: &ProgramArtifact) -> usize {
    let factory = mech_stdlib::source_catalog();
    let native =
        mech_engine::native_artifact::lower_native_program_artifact_with_definition_table_limit(
            artifact,
            &factory,
            u64::MAX,
        )
        .unwrap();
    let prepared = PreparedNativeProgram::prepare(artifact, &factory, native).unwrap();
    let p = prepared.plan();
    let layout = Layout::derive(p).unwrap();
    let flow = Flow::derive(p).unwrap();
    let actions = (0..p.blocks().len())
        .map(|site| recipes::derive(p, &layout, site))
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let owners = OwnerFlow::derive(p, &layout, &flow, &actions).unwrap();
    let mut module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
    let mut ctx = module.make_context();
    let mut fc = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
    let entry = b.create_block();
    b.switch_to_block(entry);
    let zero = b.ins().iconst(types::I64, 0);
    let pairs = Pairs::derive(
        &mut module,
        &mut b,
        zero,
        &prepared,
        &flow,
        &layout,
        &actions,
        &owners,
        &[],
        &BTreeMap::new(),
        true,
    )
    .unwrap();
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    pairs.sites.len()
}
#[test]
fn inverse_transposes_require_a_local_bank_and_sole_use_of_the_noncanonical_view() {
    let source = "base := data<[f64]> * scale<f64>\nturned := base'\nback := turned'\nback\n";
    for (text, expected) in [
        (source.to_owned(), 2),
        (
            source.replace(
                "data<[f64]> * scale<f64>",
                "[[data<[f64]:3,5>[i,j] * scale<f64> | i <- 1u64..=3u64]' | j <- 1u64..=5u64]",
            ),
            2,
        ),
        (
            include_str!("../../../../tests/fixtures/polybench/deriche.mec").to_owned(),
            4,
        ),
        (source.replace(" * scale<f64>", ""), 0),
        (source.replace("\nback\n", "\n(turned, back)\n"), 0),
        (source.replace("\nback\n", "\n(base, back)\n"), 0),
    ] {
        let ast = parse_canonical_document(
            TextSnapshot::new(DocumentId(357), Revision(1), text.as_str()).unwrap(),
            ParseConfig::default(),
        );
        assert!(ast.is_strictly_clean(), "{:?}", ast.diagnostics);
        let artifact = CanonicalSourceFrontend
            .compile_document_with_catalog(
                &DocumentSyntax::cast(ast.syntax()).unwrap(),
                mech_stdlib::source_catalog(),
            )
            .unwrap()
            .compile_artifact()
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for v in [artifact, decoded] {
            assert_eq!(selected(&v), expected, "{text}");
        }
    }
}
