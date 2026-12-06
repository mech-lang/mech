use super::LibraryCallRoute as Route;
use crate::native_artifact::{JitProgramArtifact, NativeProgramDescriptor};
use mech_engine::CanonicalSourceFrontend;
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};

#[test]
fn prepared_selected_routes_are_rederived_from_actual_factories_on_image_restore() {
    for (source, expected) in [
        ("input<string> == peer<string>\n", Route::StringComparison),
        ("input<string> != peer<string>\n", Route::StringComparison),
        ("(input<[f64]>, peer<[f64]>)\n", Route::NumericComposite),
        (
            "{values: input<[f64]>, enabled: flag<bool>}\n",
            Route::NumericComposite,
        ),
        (
            "+> sequence\nsequence/clear(input<[u8]>)\n",
            Route::UnsignedBuffer,
        ),
        (
            "+> sequence\nsequence/length(input<[u32]>)\n",
            Route::UnsignedMatrixLength,
        ),
        (
            "+> sequence\nsequence/length(input<[string]>)\n",
            Route::MatrixLength,
        ),
        (
            "+> sequence\nsequence/length(input<[i64]>)\n",
            Route::MatrixLength,
        ),
        (
            "+> sequence\nsequence/length(input<[f64]>)\n",
            Route::MatrixLength,
        ),
        (
            "xs := input<[u16]>\nxs[at<u64>]\n",
            Route::UnsignedMatrixElement,
        ),
        (
            "xs := input<[f64]>\nxs[at<u64>]\n",
            Route::ScalarMatrixElement,
        ),
        (
            "xs := input<[f64]>\nxs[row<u64>,column<u64>]\n",
            Route::ScalarMatrixElement,
        ),
        (
            "xs := input<[i64]>\nxs[at<u64>]\n",
            Route::ScalarMatrixElement,
        ),
        (
            "xs := input<[bool]>\nxs[row<u64>,column<u64>]\n",
            Route::ScalarMatrixElement,
        ),
        (
            "xs := input<[u32]>\nxs[row<u64>,column<u64>]\n",
            Route::ScalarMatrixElement,
        ),
        (
            "xs := input<[string]>\nxs[at<u64>]\n",
            Route::StringMatrixElement,
        ),
        (
            "replace(xs<[u32]>, at<u64>, word<u32>) => (out<[u32]>) :=\n  ~next := xs\n  next[at] = word\n  out := next.\nreplace(input<[u32]>, at<u64>, word<u32>)\n",
            Route::UnsignedMatrixReplace,
        ),
        (
            "record := entry<{word<u32>}>\nrecord.word\n",
            Route::RecordScalarField,
        ),
        (
            "replace(xs<[f64]>, at<u64>, word<f64>) => (out<[f64]>) :=\n  ~next := xs\n  next[at] = word\n  out := next.\nreplace(input<[f64]>, at<u64>, word<f64>)\n",
            Route::ScalarMatrixReplace,
        ),
        (
            "replace(xs<[f64]>, row<u64>, column<u64>, word<f64>) => (out<[f64]>) :=\n  ~next := xs\n  next[row,column] = word\n  out := next.\nreplace(input<[f64]>, row<u64>, column<u64>, word<f64>)\n",
            Route::ScalarMatrixReplace,
        ),
        (
            "replace(xs<[i64]>, row<u64>, column<u64>, word<i64>) => (out<[i64]>) :=\n  ~next := xs\n  next[row,column] = word\n  out := next.\nreplace(input<[i64]>, row<u64>, column<u64>, word<i64>)\n",
            Route::ScalarMatrixReplace,
        ),
        (
            "replace(xs<[bool]>, at<u64>, word<bool>) => (out<[bool]>) :=\n  ~next := xs\n  next[at] = word\n  out := next.\nreplace(input<[bool]>, at<u64>, word<bool>)\n",
            Route::ScalarMatrixReplace,
        ),
        (
            "replace(xs<[u64]>, row<u64>, column<u64>, word<u64>) => (out<[u64]>) :=\n  ~next := xs\n  next[row,column] = word\n  out := next.\nreplace(input<[u64]>, row<u64>, column<u64>, word<u64>)\n",
            Route::ScalarMatrixReplace,
        ),
        (
            "+> sequence\nwalk(words<[u32]>, left<u64>) => <u64>\n  | (words, left) => ((left > 0u64)? | true => walk(words, left - 1u64) | false => sequence/length(words)).\nwalk(input<[u32]>, steps<u64>)\n",
            Route::BufferFrame,
        ),
        (
            "+> text\ntext/join(input<[string]>, \",\")\n",
            Route::Canonical,
        ),
    ] {
        let catalog = mech_stdlib::source_catalog();
        let parsed = parse_canonical_document(
            TextSnapshot::new(DocumentId(0x524f5554), Revision(1), source).unwrap(),
            ParseConfig::default(),
        );
        assert!(
            parsed.is_strictly_clean(),
            "{source}: {:?}",
            parsed.diagnostics
        );
        let original = CanonicalSourceFrontend
            .compile_document_with_catalog(
                &DocumentSyntax::cast(parsed.syntax()).unwrap(),
                catalog.clone(),
            )
            .unwrap()
            .compile_artifact()
            .unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(
            &mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap(),
        )
        .unwrap();
        for artifact in [original, decoded] {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let descriptor = jit.descriptor();
            assert!(
                descriptor.metadata().plan.blocks().iter().enumerate().any(
                    |(site, block)| matches!(
                        block.action(),
                        mech_engine::native_artifact::NativeIterationAction::LibraryCall { .. }
                    ) && descriptor.metadata().call_routes[site] == expected
                ),
                "{expected:?}: {source}"
            );
            let image = descriptor.encode_build_owned_image().unwrap();
            // SAFETY: this checked JIT build produced the unmodified image.
            // Restored metadata is inspected only and never executes a pointer.
            let restored =
                unsafe { NativeProgramDescriptor::decode_build_owned_image(&image, &catalog) }
                    .unwrap();
            assert_eq!(
                descriptor.metadata().call_routes,
                restored.metadata().call_routes
            );
            assert_eq!(restored.encode_build_owned_image().unwrap(), image);
        }
    }
}
