//! The annotated and inferred controls go through the ordinary compiler,
//! including the public load transaction and its first publication.
use super::*;
use mech_core::ValueDataDraft as Data;

const IMPLICIT: &str = include_str!("../../../engine/tests/fixtures/temporal/01-implicit.mec");
const QUALIFIED: &str = include_str!("../../../engine/tests/fixtures/temporal/02-qualified.mec");
const FIXED: &str = include_str!("../../../engine/tests/fixtures/temporal/03-fixed-call.mec");
const LIVE: &str = include_str!("../../../engine/tests/fixtures/temporal/04-live-call.mec");

#[test]
fn temporal_controls_publish_identical_ticks_on_all_routes() {
    review_composition::cpu(|ex, opt| {
        for (source, seed) in [(IMPLICIT, 0), (QUALIFIED, 0), (FIXED, 1)] {
            on_routes(ex, opt, source, |rt| {
                for tick in 0..=60 {
                    if tick != 0 {
                        rt.step_active_program().unwrap();
                    }
                    assert_eq!(
                        output(rt),
                        Data::U64((seed + tick) / 60),
                        "{source} at tick {tick}"
                    );
                }
            });
        }
        for (source, reason) in [
            (
                LIVE,
                "requires :fixed, inferred :on(tick), tick writer at line 6",
            ),
            (
                include_str!("../../../engine/tests/fixtures/temporal/05-strong-output.mec"),
                "requires :fixed",
            ),
            (
                include_str!("../../../engine/tests/fixtures/temporal/12-constant-call.mec"),
                "requires :constant",
            ),
        ] {
            rejects(opt, source, reason);
        }
    });
}

#[test]
fn temporal_erasure_preserves_numeric_work_and_storage() {
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let compile = |source: &str| {
            builder()
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options)
                .compile_source_artifact(source)
                .unwrap()
        };
        let ordinary = compile(IMPLICIT);
        let qualified = compile(QUALIFIED);
        let a = ordinary.artifact();
        let b = qualified.artifact();
        for program in [a, b] {
            let bytes = mech_engine::encode_program_artifact_bytecode_v1(program).unwrap();
            let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
            for candidate in [program, &decoded] {
                assert_eq!(a.operation_references(), candidate.operation_references());
                assert_eq!(
                    a.kernel_operation_references(),
                    candidate.kernel_operation_references()
                );
                assert_eq!(a.nodes().len(), candidate.nodes().len());
                assert_eq!(a.slots().len(), candidate.slots().len());
                assert_eq!(a.schemas().len(), candidate.schemas().len());
                for (left, right) in a.schemas().entries().zip(candidate.schemas().entries()) {
                    assert_eq!(left.canonical_bytes(), right.canonical_bytes());
                }
            }
        }
    }
}
