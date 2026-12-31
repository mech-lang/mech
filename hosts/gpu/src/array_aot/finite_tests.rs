use super::*;
use crate::fused_f64::tile::InitialScale;

#[test]
fn checked_initializer_consumes_the_selected_product_without_late_lookup() {
    let source = include_str!("../../tests/fixtures/fp32-stream.mec");
    for ieee in [false, true] {
        let original = mech_runtime::RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .build_compiler()
            .unwrap()
            .with_ieee_intermediates(ieee)
            .compile_source_artifact(source)
            .unwrap()
            .into_artifact();
        let encoded = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
        let trace = [&original, &decoded].map(|artifact| {
            let [multiply, guard, ..] = artifact.nodes() else {
                panic!("missing initializer")
            };
            let [product_op, guard_op] = [multiply, guard].map(|node| {
                let ExecutableNodeBody::Operation(body) = &node.body else {
                    panic!("missing operation")
                };
                body.operation.canonical_name()
            });
            assert_eq!(product_op, "math/mul");
            assert_eq!(guard_op, "core/require-finite");
            let BindingDeclaration::Output { target, .. } =
                artifact.bindings()[multiply.output_bindings.start as usize]
            else {
                panic!("missing producer")
            };
            let BindingDeclaration::Input {
                source: ArtifactSource::Slot(slot),
                ..
            } = artifact.bindings()[guard.input_bindings.start as usize]
            else {
                panic!("missing operand")
            };
            assert_eq!(target, slot);
            let (mut graph, root) = Graph::resolve(artifact, true).unwrap();
            let (init, _) = graph.cases(root).unwrap();
            let [_, payload] = graph.args(init, "core/enum-pack").unwrap();
            let [position, checked, _] = graph.args(payload, "core/composite-pack").unwrap();
            let product = graph.finite_input(checked).unwrap();
            let [_, input] = graph.args(product, "math/mul").unwrap();
            assert_eq!(input, position);
            graph.forbid_finite_lookup = Some(checked);
            let program = InitialScale::lower(&graph, position, checked).unwrap();
            let lane = program.single().unwrap();
            assert_eq!(program.factor(), 2.);
            // A stale textual call with the same name and arguments must
            // not substitute for the operation selected in this graph.
            graph.nodes[checked] = Expr::Call("core/require-finite".into(), vec![product]);
            let missing = InitialScale::lower(&graph, position, checked)
                .err()
                .unwrap();
            assert_eq!(
                missing,
                format!("missing finite obligation at array node {checked}")
            );
            graph.nodes[checked] = Expr::RequireFinite(position);
            let wrong = InitialScale::lower(&graph, position, checked)
                .err()
                .unwrap();
            assert!(wrong.contains("expected math/mul"), "{wrong}");
            (
                artifact.revision(),
                multiply.node,
                guard.node,
                slot,
                checked,
                product,
                position,
                lane,
            )
        });
        assert_eq!(trace[0], trace[1]);
        eprintln!(
            "FP32 initializer ieee={ieee} revision/mul/guard/slot/graph-check/graph-product/input/lane={:?}",
            trace[0]
        );
    }
}
