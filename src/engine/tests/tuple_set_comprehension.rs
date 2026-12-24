#![cfg(all(feature = "source_default", feature = "resident-artifact"))]

use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId, ResidentValueRef, ValueDataDraft};
use mech_engine::{
    CanonicalSourceFrontend,
    __resident::{ActivationFacts, CapturedSignalInput, activate},
};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};

#[test]
fn live_tuple_set_comprehensions_deduplicate_and_preserve_key_order() {
    let source = r#"enabled := signal<bool>
edges := [(2u64, 1u64), (1u64, 3u64), (1u64, 2u64), (1u64, 3u64)]
{(a, b) | (a, b) <- edges, enabled}
"#;
    let document = TextSnapshot::new(DocumentId(0x553), Revision(1), source).unwrap();
    let parsed = parse_canonical_document(document, ParseConfig::default());
    assert!(parsed.is_strictly_clean());
    let original = CanonicalSourceFrontend
        .compile_document(&DocumentSyntax::cast(parsed.syntax()).unwrap())
        .unwrap()
        .compile_artifact()
        .unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();

    let expected = [(1, 2), (1, 3), (2, 1)].map(|(a, b)| {
        ValueDataDraft::Tuple(Box::new([ValueDataDraft::U64(a), ValueDataDraft::U64(b)]))
    });
    for (index, artifact) in [&original, &decoded].into_iter().enumerate() {
        let mut instance = activate(
            ReactiveInstanceId::new(0x553, index as u32),
            artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        let slot = instance.plan.inputs[0].slot;
        for enabled in [1, 0, 1] {
            instance
                .turn(&[CapturedSignalInput {
                    slot,
                    value: ResidentValueRef::Bool(&[enabled]),
                }])
                .unwrap();
            let wanted = if enabled == 1 {
                expected.to_vec().into_boxed_slice()
            } else {
                Box::new([])
            };
            assert_eq!(
                instance.copied_output(0).unwrap().canonical_data_draft().unwrap(),
                ValueDataDraft::Set(wanted)
            );
        }
    }
}
