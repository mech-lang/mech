use crate::artifact::*;
use mech_core::{
    ConstantStoreBuilder, DimensionExpr, FloatWidth, OperationContractDeclaration, SchemaBody,
    SchemaDraft, SchemaId, SchemaTable, SchemaTableBuilder, maintained_operation_contract,
};

fn schemas() -> (SchemaTable, SchemaId, SchemaId) {
    let mut builder = SchemaTableBuilder::new();
    let mut insert = |body| {
        builder
            .insert(
                SchemaDraft {
                    body,
                    dimension_parameters: Box::new([]),
                }
                .finalize()
                .unwrap(),
            )
            .unwrap()
    };
    let element = SchemaBody::FloatingPoint(FloatWidth::W64);
    let scalar = insert(element.clone());
    let matrix = insert(SchemaBody::Matrix {
        element: Box::new(element),
        dimensions: vec![DimensionExpr::Constant(1); 2].into(),
    });
    let table = builder.finish().unwrap();
    let ids = (
        table.resolve(scalar).unwrap(),
        table.resolve(matrix).unwrap(),
    );
    (table.into_parts().0, ids.0, ids.1)
}

fn reference(path: &str) -> OperationReference {
    let (module, name) = path.split_once('/').unwrap();
    OperationReference {
        module_path: Box::new([module.into()]),
        operation_name: name.into(),
    }
}

fn compile(
    schemas: &SchemaTable,
    graph: &SourceProgram,
) -> Result<ProgramArtifact, ArtifactBuildError> {
    let constants = ConstantStoreBuilder::new(schemas)
        .finish()
        .unwrap()
        .into_parts()
        .0;
    let contracts = graph
        .nodes
        .iter()
        .map(|node| {
            node.operation().map(|op| {
                maintained_operation_contract(&op.canonical_name(), node.inputs.len(), false)
                    .unwrap()
            })
        })
        .collect::<Vec<_>>();
    compile_source_program_with_control_contracts(
        graph,
        &mut ArtifactBuildContext::new(schemas, &constants),
        &contracts.iter().map(Option::as_ref).collect::<Vec<_>>(),
    )
}

fn expect_unchecked(result: Result<ProgramArtifact, ArtifactBuildError>) {
    assert!(
        matches!(result, Err(ArtifactBuildError::InvalidControl { reason, .. })
        if reason.contains("IEEE intermediate")),
        "{result:?}"
    );
}

fn source(node: u32) -> SourceValue {
    SourceValue::NodeOutput {
        node,
        output_ordinal: 0,
    }
}

fn graph(scalar: SchemaId, nodes: Box<[SourceNode]>, output: SchemaId) -> SourceProgram {
    SourceProgram {
        inputs: Box::new([SourceInput {
            name: "x".into(),
            schema: scalar,
        }]),
        nodes,
        outputs: Box::new([SourceOutput {
            name: "result".into(),
            interactive_symbol: None,
            source: source(0),
            schema: output,
        }]),
        ..Default::default()
    }
}

#[test]
fn ieee_graph_validates_every_use_in_dependency_order() {
    let (schemas, scalar, _) = schemas();
    let node = |name: &str, inputs: Box<[SourceValue]>| SourceNode {
        body: SourceNodeBody::Operation {
            operation: reference(name),
            requirement: None,
        },
        inputs,
        outputs: Box::new([SourceNodeOutput::Derived { schema: scalar }]),
    };
    // A consumer can precede its producer in the serialized node table.
    let mut guarded = graph(
        scalar,
        Box::new([
            node("core/require-finite", Box::new([source(1)])),
            node("math/exp", Box::new([source(2)])),
            node("core/ieee-div", Box::new([SourceValue::Input(0); 2])),
        ]),
        scalar,
    );
    let artifact = compile(&schemas, &guarded).unwrap();
    #[cfg(feature = "artifact-codec")]
    {
        let mut sections = encode_program_artifact_sections(&artifact).unwrap();
        decode_program_artifact_sections(&sections).unwrap();
        let mut producers: serde_json::Value = serde_json::from_slice(&sections.producers).unwrap();
        // Keep the guard in the graph, but wire the output to its unchecked input.
        producers[4]["Output"]["source"]["Slot"] = 2.into();
        sections.producers = serde_json::to_vec(&producers).unwrap();
        assert!(matches!(decode_program_artifact_sections(&sections),
            Err(ArtifactBytecodeError::Artifact(ArtifactBuildError::InvalidControl { reason, .. }))
                if reason.contains("IEEE intermediate")));
    }
    assert_eq!(artifact.nodes().len(), 3);
    for bypass in [source(1), source(2)] {
        let mut graph = guarded.clone();
        graph.outputs[0].source = bypass;
        expect_unchecked(compile(&schemas, &graph));
        let mut graph = guarded.clone();
        graph.constraints = Box::new([SourceIntegrityConstraint {
            name: "leak".into(),
            operation: reference("test/check"),
            inputs: Box::new([bypass]),
        }]);
        expect_unchecked(compile(&schemas, &graph));
        let mut graph = guarded.clone();
        graph.nodes[0].outputs[0] = SourceNodeOutput::State(0);
        graph.states = Box::new([SourceState {
            schema: scalar,
            initializer: Some(bypass),
            producer_node: 0,
            producer_output_ordinal: 0,
        }]);
        expect_unchecked(compile(&schemas, &graph));
    }
    let mut direct = guarded.clone();
    direct.nodes[2].outputs[0] = SourceNodeOutput::State(0);
    direct.states = Box::new([SourceState {
        schema: scalar,
        initializer: Some(SourceValue::Input(0)),
        producer_node: 2,
        producer_output_ordinal: 0,
    }]);
    expect_unchecked(compile(&schemas, &direct));
    for unary in ["math/sqrt", "math/neg"] {
        let mut graph = guarded.clone();
        graph.nodes[1] = node(unary, Box::new([source(2)]));
        compile(&schemas, &graph).unwrap();
        graph.outputs[0].source = source(1);
        expect_unchecked(compile(&schemas, &graph));
    }
    guarded.nodes[0] = node("core/assign", Box::new([source(1)]));
    expect_unchecked(compile(&schemas, &guarded));
}

fn local(path: &str, arity: usize) -> ControlOperationBody<OperationContractDeclaration> {
    ControlOperationBody::Operation {
        operation: reference(path),
        contract: maintained_operation_contract(path, arity, false).unwrap(),
    }
}

#[test]
fn ieee_block_and_collection_yields_require_the_guarded_local() {
    let (schemas, schema, matrix) = schemas();
    for yield_index in [0, 1] {
        let check = |body, output| {
            let program = graph(
                schema,
                Box::new([SourceNode {
                    body,
                    inputs: Box::new([SourceValue::Input(0)]),
                    outputs: Box::new([SourceNodeOutput::Derived { schema: output }]),
                }]),
                output,
            );
            let result = compile(&schemas, &program);
            if yield_index == 0 {
                expect_unchecked(result);
            } else {
                result.unwrap();
            }
        };
        let block = ControlBlockId(0);
        let build = |source| ControlBlock {
            id: block,
            parameters: Box::new([ControlParameter { source, schema }]),
            operations: Box::new([
                ControlOperation {
                    node: 0,
                    body: local("core/ieee-mul", 2),
                    inputs: Box::new([ControlValue::Parameter { block, ordinal: 0 }; 2]),
                    schema,
                },
                ControlOperation {
                    node: 1,
                    body: local("core/require-finite", 1),
                    inputs: Box::new([ControlValue::Local { block, node: 0 }]),
                    schema,
                },
            ]),
            yield_value: ControlValue::Local {
                block,
                node: yield_index,
            },
        };
        check(
            SourceNodeBody::Match(MatchDeclaration {
                scrutinee: 0,
                partial: false,
                captures: Box::new([]),
                arms: Box::new([ControlMatchArm {
                    pattern: MatchPattern::Bind,
                    guard: None,
                    body: build(ControlParameterSource::Scrutinee),
                }]),
            }),
            schema,
        );
        check(
            SourceNodeBody::Iteration(IterationDeclaration {
                seed: 0,
                count: IterationCount::Literal(0),
                carrier: schema,
                captures: Box::new([]),
                body: build(ControlParameterSource::IterationCarrier),
            }),
            schema,
        );
        check(
            SourceNodeBody::Comprehension(ComprehensionDeclaration {
                id: block,
                kind: ComprehensionKind::Matrix,
                steps: Box::new([
                    ComprehensionStep::Operation(ComprehensionOperation {
                        local: 0,
                        body: local("core/ieee-add", 2),
                        inputs: Box::new([ComprehensionValue::Input(0); 2]),
                        schema,
                    }),
                    ComprehensionStep::Operation(ComprehensionOperation {
                        local: 1,
                        body: local("core/require-finite", 1),
                        inputs: Box::new([ComprehensionValue::Local(0)]),
                        schema,
                    }),
                ]),
                yield_value: ComprehensionValue::Local(yield_index),
            }),
            matrix,
        );
    }
}
