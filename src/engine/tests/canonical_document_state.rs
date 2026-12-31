#![cfg(all(feature = "source_default", feature = "resident-artifact"))]

use mech_core::{
    CanonicalNominalPath, FunctionCatalogBuilder, ReactiveInstanceId, ResidentValueRef, SchemaBody,
    Value, ValueData, snapshot::SequenceView,
};
use mech_engine::resident::{ActivationFacts, CapturedSignalInput, activate};
use mech_engine::{CanonicalSourceFrontend, CanonicalSourceProgram, SourceNodeOutput};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document, reconstruct_source,
};

fn document(source: &str) -> DocumentSyntax {
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0x570), Revision(7), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(
        parsed.diagnostics.is_empty(),
        "{source:?}: {:?}",
        parsed.diagnostics
    );
    assert_eq!(
        reconstruct_source(&parsed.root, &parsed.source).unwrap(),
        source
    );
    let document = DocumentSyntax::cast(parsed.syntax()).unwrap();
    assert!(!document.syntax().flags().intersects(
        mech_syntax::document::NodeFlags::ERROR | mech_syntax::document::NodeFlags::CONTAINS_ERROR
    ));
    document
}

fn compiled(source: &str) -> CanonicalSourceProgram {
    CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap_or_else(|error| panic!("{source:?}: {error}"))
}

#[test]
fn checked_match_shape_preserves_the_selected_width_after_decode() {
    for source in [
        "pass(x<[f64]>) => (out<[f64]>) := out := x.\n\
         m := signal<[f64]:1,2>\np := (m[1] > 0? | true => pass(m) | false => [3 4 5])\np\n",
        "pair(x<[f64]:1,_>) => (out<([f64]:1,_,u64)>) := out := (x, 2u64).\n\
         m := signal<[f64]:1,2>\n(p,q) := (m[1] > 0? | true => pair(m) | false => ([3 4 5], 1u64))\np\n",
        "item(x<[f64]:1,_>) => (out<{row<[f64]:1,_> index<u64>}>) := out := {row: x, index: 2u64}.\n\
         m := signal<[f64]:1,2>\np := (m[1] <= 0? | true => {row: [3 4 5], index: 1u64} | false => item(m))\np.row\n",
        r#"item(x<[f64]:1,_>) => (out<{row<[f64]:1,_> index<u64>}>) := out := {row: x, index: 2u64}.
m := signal<[f64]:1,2>
saved := {row: [3 4 5], index: 1u64}
p := (m[1] <= 0? | true => saved | false => item(m))
p.row
"#,
        r#"pair(x<[f64]:1,_>) => (out<([f64]:1,_,u64)>) := out := (x, 2u64).
m := signal<[f64]:1,2>
saved := ([3 4 5], 1u64)
(p,q) := (m[1] > 0? | true => pair(m) | false => saved)
p
"#,
    ] {
        variable_matrix_turns(
            source,
            &[
                (Some([1., 2.]), (1, 2), &[1., 2.]),
                (Some([-1., 2.]), (1, 3), &[3., 4., 5.]),
                (Some([7., 8.]), (1, 2), &[7., 8.]),
            ],
        );
    }
}

#[test]
fn checked_match_shape_keeps_the_selected_iteration_width_after_decode() {
    variable_matrix_turns(
        r#"data := signal<[f64]:1,2>
positive := [x | x <- data, x > 0]
negative := [x | x <- data, x < 0]
chosen := (data[1] > 0? | true => positive | false => negative)
chosen
"#,
        &[
            (Some([1., 2.]), (1, 2), &[1., 2.]),
            (Some([-3., 4.]), (1, 1), &[-3.]),
            (Some([5., -6.]), (1, 1), &[5.]),
        ],
    );
}

#[test]
fn checked_match_shape_joins_iteration_cell_bounds_in_both_orders() {
    for (a, b) in [(1, 2), (2, 1)] {
        let source = format!(
            "data := input<[u16]>\n\
             first := [x + {a}u16 | x <- data]\n\
             second := [x + {b}u16 | x <- data]\n\
             chosen := (marker<bool>? | true => first | false => second)\n\
             [x + chosen[1u64] | x <- data]\n"
        );
        let artifact = compiled(&source).compile_artifact().unwrap();
        let wire = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&wire).unwrap();
        assert_eq!(artifact.revision(), decoded.revision());
    }
}

#[test]
fn checked_match_shape_keeps_conflicting_closed_shapes_and_elements_distinct() {
    for peer in ["[1u64 2u64]", "[1; 2]", "[1 2 3]"] {
        let source =
            format!("m := signal<[f64]:1,2>\np := (m[1] > 0? | true => m | false => {peer})\np\n");
        let error = CanonicalSourceFrontend
            .compile_document(&document(&source))
            .err()
            .expect("incompatible arms");
        assert_eq!(
            error.code, "source-semantics/incompatible-match-result-kind",
            "{source}: {error}"
        );
    }
}

#[test]
fn paired_selectors_preserve_open_matrix_extents_through_row_blocks() {
    for source in [
        "a := A<[f32]>\n[a[i,:]' | i <- 1u64..=2u64]'\n",
        "a := A<[f32]>\na[:,2u64]\n",
    ] {
        let artifact = compiled(source).compile_artifact().unwrap();
        let wire = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&wire).unwrap();
        assert_eq!(artifact.revision(), decoded.revision());
    }
}

#[test]
fn canonical_documents_emit_complete_equivalent_bytecode_artifacts() {
    let mut executable_node_count = 0;
    for source in [
        include_str!("fixtures/program-artifact/scalar-alias.mec"),
        include_str!("fixtures/program-artifact/state-register.mec"),
        include_str!("fixtures/program-artifact/matrix-literal.mec"),
        include_str!("fixtures/program-artifact/comparison-output.mec"),
        include_str!("fixtures/program-artifact/integrity-constraint.mec"),
    ] {
        let artifact = compiled(source).compile_artifact().unwrap();
        let bytecode = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let repeated = compiled(source).compile_artifact().unwrap();
        assert_eq!(artifact.revision(), repeated.revision());
        assert_eq!(
            bytecode,
            mech_engine::encode_program_artifact_bytecode_v1(&repeated).unwrap()
        );
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytecode).unwrap();
        let reencoded = mech_engine::encode_program_artifact_bytecode_v1(&decoded).unwrap();

        assert_eq!(bytecode, reencoded);
        assert_eq!(artifact.schemas().len(), decoded.schemas().len());
        for (left, right) in artifact
            .schemas()
            .entries()
            .zip(decoded.schemas().entries())
        {
            assert_eq!(left.key(), right.key());
            assert_eq!(left.canonical_bytes(), right.canonical_bytes());
        }
        assert_eq!(artifact.constants().len(), decoded.constants().len());
        for raw in 0..artifact.constants().len() {
            let id = mech_core::ConstantId::new(raw.try_into().unwrap());
            let artifact_constant = artifact
                .constants()
                .get(id)
                .unwrap()
                .canonical_snapshot_bytes(artifact.schemas())
                .unwrap();
            let decoded_constant = decoded
                .constants()
                .get(id)
                .unwrap()
                .canonical_snapshot_bytes(decoded.schemas())
                .unwrap();
            assert_eq!(artifact_constant, decoded_constant);
        }
        assert_eq!(artifact.requirements(), decoded.requirements());
        assert_eq!(artifact.compute_regions(), decoded.compute_regions());
        assert_eq!(
            artifact.source_nominal_declarations(),
            decoded.source_nominal_declarations()
        );
        assert_eq!(artifact.contracts(), decoded.contracts());
        assert_eq!(artifact.inputs(), decoded.inputs());
        assert_eq!(artifact.slots(), decoded.slots());
        assert_eq!(artifact.bindings(), decoded.bindings());
        assert_eq!(artifact.outputs(), decoded.outputs());
        assert_eq!(artifact.constraints(), decoded.constraints());
        assert_eq!(artifact.nodes(), decoded.nodes());
        assert_eq!(artifact.revision(), decoded.revision());
        assert!(!artifact.schemas().is_empty());
        executable_node_count += artifact.nodes().len();
        assert!(artifact.nodes().iter().all(|node| {
            let operation = node.as_operation().expect("ordinary canonical operation");
            matches!(
                artifact.contracts().get(operation.contract),
                Some(mech_core::ResolvedOperationContract::Declared(_))
            )
        }));
    }
    assert!(executable_node_count > 0);
}

fn turns(source: &str, expected: &[f64]) {
    turns_for_output(
        source,
        expected,
        mech_engine::SourceDocumentOutputKind::Program,
    );
}

fn turns_for_output(source: &str, expected: &[f64], kind: mech_engine::SourceDocumentOutputKind) {
    compiled_turns(compiled(source), source, expected, kind);
}

fn compiled_turns(
    compiled: CanonicalSourceProgram,
    source: &str,
    expected: &[f64],
    kind: mech_engine::SourceDocumentOutputKind,
) {
    assert!(compiled.program().inputs.is_empty());
    for state in 0..compiled.program().states.len() as u32 {
        assert_eq!(
            compiled
                .program()
                .nodes
                .iter()
                .flat_map(|node| node.outputs.iter())
                .filter(|output| **output == SourceNodeOutput::State(state))
                .count(),
            1,
            "each state retains one writer"
        );
    }
    let artifact = compiled
        .compile_artifact()
        .expect("document must construct a canonical artifact");
    let bytecode = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytecode).unwrap();
    for artifact in [artifact, decoded] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x570, 0),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap_or_else(|error| {
            panic!(
                "{source:?}: document activation: {error:?}; nodes: {:?}",
                compiled.source_map().nodes
            )
        });
        let output = compiled
            .document_outputs()
            .iter()
            .find(|binding| binding.kind == kind)
            .unwrap()
            .output as usize;
        for expected in expected {
            instance
                .turn(&[])
                .unwrap_or_else(|err| panic!("{source:?}: state update: {err:?}"));
            let output = instance.copied_output(output).unwrap();
            let ValueData::F64(actual) = output.data() else {
                panic!("expected a scalar f64 result: {output:?}")
            };
            assert_eq!(actual.to_f64(), *expected, "{source:?}");
        }
    }
}

fn matrix_shape(value: &Value) -> (usize, usize) {
    let schemas = value
        .schemas()
        .expect("matrix output retains its schema table");
    let SchemaBody::Matrix { dimensions, .. } = schemas
        .entry(value.schema())
        .expect("matrix output schema exists")
        .schema()
        .body()
    else {
        panic!("expected matrix output: {value:?}")
    };
    let [rows, columns] = dimensions.as_ref() else {
        panic!("matrix output has two dimensions")
    };
    (
        value.shape().resolve_dimension(rows).unwrap() as usize,
        value.shape().resolve_dimension(columns).unwrap() as usize,
    )
}

fn matrix_element_schema(value: &Value) -> SchemaBody {
    let schemas = value
        .schemas()
        .expect("matrix output retains its schema table");
    let SchemaBody::Matrix { element, .. } = schemas
        .entry(value.schema())
        .expect("matrix output schema exists")
        .schema()
        .body()
    else {
        panic!("expected matrix output: {value:?}")
    };
    element.as_ref().clone()
}

fn matrix_values(value: &Value) -> Vec<f64> {
    let ValueData::Matrix(matrix) = value.data() else {
        panic!("expected matrix output: {value:?}")
    };
    match matrix.elements() {
        SequenceView::F64(values) => values.iter().map(|value| value.to_f64()).collect(),
        SequenceView::Values(values) => values
            .iter()
            .map(|value| match value {
                ValueData::F64(value) => value.to_f64(),
                other => panic!("expected f64 matrix element: {other:?}"),
            })
            .collect(),
        other => panic!("expected f64 matrix storage: {other:?}"),
    }
}

fn bool_matrix_values(value: &Value) -> Vec<bool> {
    let ValueData::Matrix(matrix) = value.data() else {
        panic!("expected matrix output: {value:?}")
    };
    match matrix.elements() {
        SequenceView::Bool(values) => values.to_vec(),
        SequenceView::Values(values) => values
            .iter()
            .map(|value| match value {
                ValueData::Bool(value) => *value,
                other => panic!("expected bool matrix element: {other:?}"),
            })
            .collect(),
        other => panic!("expected bool matrix storage: {other:?}"),
    }
}

fn index_matrix_values(value: &Value) -> Vec<u64> {
    let ValueData::Matrix(matrix) = value.data() else {
        panic!("expected matrix output: {value:?}")
    };
    match matrix.elements() {
        SequenceView::Index(values) => values.to_vec(),
        SequenceView::Values(values) => values
            .iter()
            .map(|value| match value {
                ValueData::Index(value) => *value,
                other => panic!("expected index matrix element: {other:?}"),
            })
            .collect(),
        other => panic!("expected index matrix storage: {other:?}"),
    }
}

fn i32_matrix_values(value: &Value) -> Vec<i32> {
    let ValueData::Matrix(matrix) = value.data() else {
        panic!("expected matrix output: {value:?}")
    };
    match matrix.elements() {
        SequenceView::I32(values) => values.to_vec(),
        SequenceView::Values(values) => values
            .iter()
            .map(|value| match value {
                ValueData::I32(value) => *value,
                other => panic!("expected i32 matrix element: {other:?}"),
            })
            .collect(),
        other => panic!("expected i32 matrix storage: {other:?}"),
    }
}

fn string_matrix_values(value: &Value) -> Vec<String> {
    let ValueData::Matrix(matrix) = value.data() else {
        panic!("expected matrix output: {value:?}")
    };
    match matrix.elements() {
        SequenceView::String(values) => values.iter().map(|value| value.to_string()).collect(),
        SequenceView::Values(values) => values
            .iter()
            .map(|value| match value {
                ValueData::String(value) => value.to_string(),
                other => panic!("expected String matrix element: {other:?}"),
            })
            .collect(),
        other => panic!("expected String matrix storage: {other:?}"),
    }
}

fn closed_matrix_turns(source: &str, assert_output: impl Fn(&Value)) {
    let compiled = compiled(source);
    assert!(compiled.program().inputs.is_empty(), "{source:?}");
    let output = compiled
        .document_outputs()
        .iter()
        .find(|binding| binding.kind == mech_engine::SourceDocumentOutputKind::Program)
        .unwrap()
        .output as usize;
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    for artifact in [artifact, decoded] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x570, 0),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap_or_else(|error| panic!("{source:?}: matrix activation: {error:?}"));
        for _ in 0..2 {
            instance
                .turn(&[])
                .unwrap_or_else(|error| panic!("{source:?}: matrix turn: {error:?}"));
            assert_output(&instance.copied_output(output).unwrap());
        }
    }
}

fn variable_matrix_turns(source: &str, turns: &[(Option<[f64; 2]>, (usize, usize), &[f64])]) {
    variable_matrix_outputs(source, turns, |actual, expected| {
        let values = matrix_values(actual);
        assert_eq!(values, expected, "{source:?}");
        for (value, expected) in values.iter().zip(expected) {
            assert_eq!(value.to_bits(), expected.to_bits(), "{source:?}");
        }
    })
}

fn variable_matrix_outputs<T>(
    source: &str,
    turns: &[(Option<[f64; 2]>, (usize, usize), &[T])],
    check: impl Fn(&Value, &[T]),
) {
    let compiled = compiled(source);
    assert_eq!(
        compiled.program().inputs.len(),
        usize::from(turns.iter().any(|(input, _, _)| input.is_some())),
        "{source:?}"
    );
    let output = compiled
        .document_outputs()
        .iter()
        .find(|binding| binding.kind == mech_engine::SourceDocumentOutputKind::Program)
        .unwrap()
        .output as usize;
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    for artifact in [artifact, decoded] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x570, 0),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap_or_else(|error| panic!("{source:?}: matrix activation: {error:?}"));
        for (input, expected_shape, expected_values) in turns {
            let inputs = input
                .as_ref()
                .map(|input| {
                    vec![CapturedSignalInput {
                        slot: instance.plan.inputs[0].slot,
                        value: ResidentValueRef::F64(input),
                    }]
                })
                .unwrap_or_default();
            instance
                .turn(&inputs)
                .unwrap_or_else(|error| panic!("{source:?}: matrix turn: {error:?}"));
            let actual = instance.copied_output(output).unwrap();
            assert_eq!(matrix_shape(&actual), *expected_shape, "{source:?}");
            check(&actual, expected_values);
        }
    }
}

fn variable_bool_matrix_turns(source: &str, turns: &[(Option<[f64; 2]>, (usize, usize), &[bool])]) {
    let compiled = compiled(source);
    assert_eq!(
        compiled.program().inputs.len(),
        usize::from(turns.iter().any(|(input, _, _)| input.is_some())),
        "{source:?}"
    );
    let output = compiled
        .document_outputs()
        .iter()
        .find(|binding| binding.kind == mech_engine::SourceDocumentOutputKind::Program)
        .unwrap()
        .output as usize;
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    for artifact in [artifact, decoded] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x570, 0),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap_or_else(|error| panic!("{source:?}: bool matrix activation: {error:?}"));
        for (input, expected_shape, expected_values) in turns {
            let inputs = input
                .as_ref()
                .map(|input| {
                    vec![CapturedSignalInput {
                        slot: instance.plan.inputs[0].slot,
                        value: ResidentValueRef::F64(input),
                    }]
                })
                .unwrap_or_default();
            instance
                .turn(&inputs)
                .unwrap_or_else(|error| panic!("{source:?}: bool matrix turn: {error:?}"));
            let actual = instance.copied_output(output).unwrap();
            assert_eq!(matrix_shape(&actual), *expected_shape, "{source:?}");
            assert_eq!(bool_matrix_values(&actual), *expected_values, "{source:?}");
        }
    }
}

#[test]
fn closed_comprehension_concatenation_retains_exact_shape() {
    variable_matrix_turns(
        "xs := [1 2]\ny := [x | x <- xs]\n[y y]\n",
        &[
            (None, (1, 4), &[1.0, 2.0, 1.0, 2.0]),
            (None, (1, 4), &[1.0, 2.0, 1.0, 2.0]),
        ],
    );
}

#[test]
fn closed_comprehension_initializer_shape_flows_through_snapshot_arithmetic_and_state() {
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [x + 1 | x <- samples]\nnegated := -values\n~a := negated\na\n",
        &[
            (None, (1, 3), &[-2.0, -3.0, -4.0]),
            (None, (1, 3), &[-2.0, -3.0, -4.0]),
        ],
    );
}

#[test]
fn closed_comprehension_binary_arithmetic_keeps_its_live_shape() {
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [x | x <- samples]\ndoubled := values + values\n~a := doubled\na\n",
        &[
            (None, (1, 3), &[2.0, 4.0, 6.0]),
            (None, (1, 3), &[2.0, 4.0, 6.0]),
        ],
    );
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [x | x <- samples]\nshifted := values + 1\n~a := shifted\na\n",
        &[
            (None, (1, 3), &[2.0, 3.0, 4.0]),
            (None, (1, 3), &[2.0, 3.0, 4.0]),
        ],
    );
}

#[test]
fn comprehension_literals_use_the_declared_cell_before_native_selection() {
    for literal in ["1", "1u64"] {
        let source = format!(
            "values<[u64]> := [{literal} | character <- input<string>]\nvalues_length\n"
        );
        let compiled = compiled(&source);
        let operations = compiled
            .program()
            .nodes
            .iter()
            .filter_map(|node| node.operation().map(|op| op.canonical_name()))
            .collect::<Vec<_>>();
        assert!(
            !operations.iter().any(|op| op == "core/require-whole"),
            "{source}: {operations:?}"
        );
        compiled.compile_artifact().unwrap();
    }
}

#[test]
fn computed_comprehension_yield_still_requires_whole_cells() {
    let source = "values<[u64]> := [x / 2.0 | x <- input<[f64]>]\nvalues_length\n";
    let compiled = compiled(source);
    assert!(compiled.program().nodes.iter().any(|node| {
        node.operation().is_some_and(|op| op.canonical_name() == "core/require-whole")
    }));
    compiled.compile_artifact().unwrap();
}

#[test]
fn closed_comprehension_kind_conversion_keeps_its_live_shape() {
    let source = "values := [x | x <- signal<[f64]:1,2>, x > 0]\nconverted<[u8]> := values\nshifted := converted + 1\nshifted\n";
    let compiled = compiled(source);
    assert!(compiled.program().nodes.iter().any(|node| {
        node.operation()
            .is_some_and(|operation| operation.canonical_name() == "convert/kind")
    }));
    variable_matrix_outputs(
        source,
        &[
            (Some([1.0, 2.0]), (1, 2), &[2u8, 3]),
            (Some([-1.0, 2.0]), (1, 1), &[3]),
            (Some([-1.0, -2.0]), (1, 0), &[]),
        ],
        |actual, expected| {
            let ValueData::Matrix(row) = actual.data() else {
                panic!("{actual:?}")
            };
            let SequenceView::U8(values) = row.elements() else {
                panic!("the bare 1 inherits u8 from its peer: {actual:?}")
            };
            assert_eq!(values, expected);
        },
    );
}

#[test]
fn document_joins_keep_live_rows_and_annotated_record_fields_across_turns() {
    turns(
        "~n := 1.0\nn += 1.0\nrow := {x<f64>: n}\n\
        left := (|a<u8> x<f64>|1u8 row.x|)\nright := (|a<u8> y<f64>|1u8 4.0|)\n\
        joined := left ⋈ right\njoined.x[1] + joined.y[1]\n",
        &[6.0, 7.0, 8.0],
    );
}

#[test]
fn named_call_peers_use_expression_order_before_formal_order() {
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for (source, sign) in [
        ("math/sub(signal, 10)", 1.0),
        ("math/sub(10, signal)", -1.0),
        ("math/sub(right: signal, left: 10)", -1.0),
        ("signal |> math/sub(right: 10, left: _)", 1.0),
        ("+> minus := math/sub\nminus(right: signal, left: 10)", -1.0),
    ] {
        let product = compiled(source);
        let [input] = &product.program().inputs[..] else {
            panic!("{source}")
        };
        assert_eq!(input.name.as_str(), "signal");
        let artifact = product.compile_artifact().unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for program in [&artifact, &decoded] {
            let mut instance = activate(
                ReactiveInstanceId::new(0x570, 33),
                program,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            for number in [3.0, -7.0, 11.0] {
                instance
                    .turn(&[CapturedSignalInput {
                        slot: instance.plan.inputs[0].slot,
                        value: ResidentValueRef::F64(&[number]),
                    }])
                    .unwrap();
                assert!(
                    matches!(instance.copied_output(0).unwrap().data(),
                    ValueData::F64(value) if value.to_f64() == sign * (number - 10.0)),
                    "{source}"
                );
            }
        }
    }
    let result = compiled("math/sub(outer, math/sub(inner, 2))");
    assert!(
        result
            .program()
            .inputs
            .iter()
            .map(|input| input.name.as_str())
            .eq(["outer", "inner"])
    );
    assert_eq!(
        compiled("math/sub(signal, signal + 1)")
            .program()
            .inputs
            .len(),
        1
    );
    for invalid in [
        "math/sub(a, b)",
        "math/sub(a<*>, 2)",
        "math/sub(a, 1<m_f64>)",
        "x := math/sub(later, 2)\nlater := 3",
        "math/sqrt(signal)",
    ] {
        assert!(
            CanonicalSourceFrontend.compile(&document(invalid)).is_err(),
            "{invalid}"
        );
    }
}

#[test]
fn set_call_peers_keep_key_types_and_leave_cardinality_live() {
    for source in ["set/not-equals(signal, {1})", "set/not-equals({1}, signal)"] {
        let product = compiled(source);
        let [input] = &product.program().inputs[..] else {
            panic!("{source}")
        };
        assert!(
            matches!(product.schemas().get(input.schema).unwrap().body(),
            SchemaBody::Set { element, cardinality: mech_core::CardinalitySpec::Dynamic { upper_bound: None } }
            if matches!(element.as_ref(), SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)))
        );
        product.compile_artifact().unwrap();
    }
}

#[test]
fn document_range_peers_reserve_only_concrete_ordered_inputs() {
    for (source, names) in [
        ("start..step..=4", &["start", "step"][..]),
        ("start..start..=4", &["start"][..]),
        ("1..step..end", &["step", "end"][..]),
        (
            "╭──────────╮\n│ values   │\n├──────────┤\n│ (a..3)   │\n╰──────────╯",
            &["a"][..],
        ),
    ] {
        let result = compiled(source);
        let inputs = &result.program().inputs;
        assert!(
            inputs
                .iter()
                .map(|input| input.name.as_str())
                .eq(names.iter().copied()),
            "{source}"
        );
        assert!(inputs.iter().all(|input| matches!(
            result.schemas().get(input.schema).unwrap().body(),
            SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
        )));
        result.compile_artifact().unwrap();
    }
    for source in ["start..end", "start..step..end", "1..end<*>"] {
        assert!(
            CanonicalSourceFrontend.compile(&document(source)).is_err(),
            "{source}"
        );
    }
}

#[test]
fn annotated_tuple_rows_check_count_and_yield_fixed_table_columns() {
    variable_matrix_turns(
        "samples := signal<[f64]:1,2>\n\
         rows := [(sample, sample * 2) | sample <- samples, sample > 0]\n\
         table<|sample<f64> doubled<f64>|:2> := rows\n\
         table.doubled\n",
        &[
            (Some([1.0, 2.0]), (2, 1), &[2.0, 4.0]),
            (Some([3.0, 4.0]), (2, 1), &[6.0, 8.0]),
        ],
    );
}

#[test]
fn live_matrix_blocks_write_products_to_fixed_size_outputs() {
    variable_matrix_turns(
        "values := [n | n <- signal<[f64]:1,2>, n > 0]\nblocks := [[n (2 * n)]' | n <- values]\nblocks ** blocks'\n",
        &[
            (Some([1.0, 2.0]), (2, 2), &[5.0, 10.0, 10.0, 20.0]),
            (Some([-1.0, 2.0]), (2, 2), &[4.0, 8.0, 8.0, 16.0]),
            (Some([-1.0, -2.0]), (2, 2), &[0.0, 0.0, 0.0, 0.0]),
        ],
    );
}

#[test]
fn match_captures_a_map_as_its_cardinality_changes() {
    turns(
        r#"names := ["X" "A"]
~size := 1u64
mapping<{string:u64}> := [(names[i], i) | i <- 1u64..=2u64, i <= size]
position := (size > 0u64)?
  | true => mapping{"X"}
  | false => 0u64.
size = (size + 1u64) % 3u64
answer<f64> := position
answer
"#,
        &[1.0, 1.0, 0.0, 1.0],
    );
}

#[test]
fn map_comprehensions_and_pair_casts_construct_canonical_maps() {
    turns(
        r#"names := ["C" "A" "B"]
positions := 1u64..=3u64
mapping := {name: i |
  i <- positions
  name := names[i]
  i > 1
}
position := mapping{"A"}
answer<f64> := position
answer
"#,
        &[2.0],
    );
    turns(
        r#"entries := [("C", 4.0) ("A", 2.0)]
mapping<{string:u64}> := entries
position := mapping{"A"}
answer<f64> := position
answer
"#,
        &[2.0],
    );
}

#[test]
fn text_converts_to_optional_signed_and_floating_point_values() {
    for (input, expected) in [
        ("+42", "42"),
        ("-9223372036854775808", "-9223372036854775808"),
        ("9223372036854775808", "missing"),
        ("-2x", "missing"),
    ] {
        let source = format!(
            "parsed<i64?> := \"{input}\"\ntext := parsed? | n<i64> => n<string> | _ => \"missing\".\nchecked := (text == \"{expected}\")? | true => 1 | false => 0.\nchecked\n"
        );
        turns(&source, &[1.0]);
    }
    for (input, expected) in [
        ("-2.5e2", -250.0),
        ("+0.25", 0.25),
        ("NaN", -1.0),
        ("1e309", -1.0),
        (" 2", -1.0),
    ] {
        let source = format!(
            "parsed<f64?> := \"{input}\"\nnumber := parsed? | n<f64> => n | _ => -1.\nnumber\n"
        );
        turns(&source, &[expected]);
    }
}

#[test]
fn closed_comprehension_binary_math_keeps_its_live_shape() {
    let quarter_turn = std::f64::consts::FRAC_PI_4;
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [x | x <- samples]\nangles := math/atan2(values, values)\n~a := angles\na\n",
        &[
            (None, (1, 3), &[quarter_turn, quarter_turn, quarter_turn]),
            (None, (1, 3), &[quarter_turn, quarter_turn, quarter_turn]),
        ],
    );
}

#[test]
fn closed_comprehension_unary_comparison_and_logic_keep_live_shapes() {
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [sample * sample | sample <- samples]\nrooted := math/sqrt(values)\n~a := rooted\na\n",
        &[
            (None, (1, 3), &[1.0, 2.0, 3.0]),
            (None, (1, 3), &[1.0, 2.0, 3.0]),
        ],
    );
    variable_bool_matrix_turns(
        "samples := 1..=3\nvalues := [sample | sample <- samples]\nless := values < values\nequal := values == values\ncombined := !less && equal\n~a := combined\na\n",
        &[
            (None, (1, 3), &[true, true, true]),
            (None, (1, 3), &[true, true, true]),
        ],
    );
    variable_bool_matrix_turns(
        "samples := 1..=3\nvalues := [sample | sample <- samples]\ngreater := values > 1\ncombined := greater && true\n~a := combined\na\n",
        &[
            (None, (1, 3), &[false, true, true]),
            (None, (1, 3), &[false, true, true]),
        ],
    );
    variable_bool_matrix_turns(
        "samples := 1..=3\nvalues := [sample | sample <- samples]\nmatrix := [values; values]\ngreater := matrix > 2\n~a := greater\na\n",
        &[
            (None, (2, 3), &[false, false, true, false, false, true]),
            (None, (2, 3), &[false, false, true, false, false, true]),
        ],
    );
}

#[test]
fn closed_comprehension_reductions_resolve_live_axes() {
    for (reduction, expected_shape, expected_values) in [
        ("stats/sum/column", (2, 1), &[6.0, 6.0][..]),
        ("stats/sum/row", (1, 3), &[2.0, 4.0, 6.0][..]),
    ] {
        let source = format!(
            "+> stats\nsamples := 1..=3\nvalues := [sample | sample <- samples]\nmatrix := [values; values]\nreduced := {reduction}(matrix)\n~a := reduced\na\n"
        );
        variable_matrix_turns(
            &source,
            &[
                (None, expected_shape, expected_values),
                (None, expected_shape, expected_values),
            ],
        );
    }
}

#[test]
fn closed_comprehension_matrix_dot_publishes_a_dense_scalar() {
    turns(
        "samples := 1..=3\nvalues := [sample | sample <- samples]\nresult := matrix/dot(values, values)\nresult\n",
        &[14.0, 14.0],
    );
}

#[test]
fn closed_comprehension_matmul_resolves_live_product_dimensions() {
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [sample | sample <- samples]\nproduct := matrix/matmul(values', values)\n~state := product\nstate\n",
        &[
            (None, (3, 3), &[1.0, 2.0, 3.0, 2.0, 4.0, 6.0, 3.0, 6.0, 9.0]),
            (None, (3, 3), &[1.0, 2.0, 3.0, 2.0, 4.0, 6.0, 3.0, 6.0, 9.0]),
        ],
    );
}

#[test]
fn closed_comprehension_matmul_publishes_a_dense_scalar() {
    closed_matrix_turns(
        "samples := 1..=3\nvalues := [sample | sample <- samples]\nproduct := matrix/matmul(values, values')\n~state := product\nstate\n",
        |actual| {
            assert_eq!(matrix_shape(actual), (1, 1));
            assert_eq!(matrix_values(actual), [14.0]);
        },
    );
}

#[test]
fn closed_comprehension_positional_selector_keeps_live_cardinality() {
    let source = "samples := 1..=3\nselectors := [sample | sample <- samples, sample != 2]\nvalues := [sample * 10 | sample <- samples]\nselected := values[selectors]\n~a := selected\na\n";
    variable_matrix_turns(
        source,
        &[(None, (2, 1), &[10.0, 30.0]), (None, (2, 1), &[10.0, 30.0])],
    );
}

#[test]
fn changing_comprehension_concatenation_publishes_each_shape() {
    variable_matrix_turns(
        "y := [x | x <- signal<[f64]:1,2>, x > 0]\n[y y]\n",
        &[
            (Some([1.0, 2.0]), (1, 4), &[1.0, 2.0, 1.0, 2.0]),
            (Some([-1.0, 2.0]), (1, 2), &[2.0, 2.0]),
            (Some([-1.0, -2.0]), (1, 0), &[]),
        ],
    );
}

#[test]
fn changing_comprehension_transpose_publishes_each_shape() {
    variable_matrix_turns(
        "y := [x | x <- signal<[f64]:1,2>, x > 0]\ny'\n",
        &[
            (Some([1.0, 2.0]), (2, 1), &[1.0, 2.0]),
            (Some([-1.0, 2.0]), (1, 1), &[2.0]),
            (Some([-1.0, -2.0]), (0, 1), &[]),
        ],
    );
}

#[test]
fn empty_comprehension_publishes_its_nullary_matrix() {
    variable_matrix_turns(
        "samples := 1..=3\nempty := [sample | sample <- samples, sample > 4]\nempty\n",
        &[(None, (1, 0), &[]), (None, (1, 0), &[])],
    );
}

#[test]
fn changing_comprehension_concatenates_with_fixed_dense_operands() {
    variable_matrix_turns(
        "y := [x | x <- signal<[f64]:1,2>, x > 0]\n[y 3 [4 5]]\n",
        &[
            (Some([1.0, 2.0]), (1, 5), &[1.0, 2.0, 3.0, 4.0, 5.0]),
            (Some([-1.0, 2.0]), (1, 4), &[2.0, 3.0, 4.0, 5.0]),
            (Some([-1.0, -2.0]), (1, 3), &[3.0, 4.0, 5.0]),
        ],
    );
}

#[test]
fn changing_boolean_comprehension_transpose_publishes_each_shape() {
    variable_bool_matrix_turns(
        "y := [x > 1 | x <- signal<[f64]:1,2>, x > 0]\ny'\n",
        &[
            (Some([1.0, 2.0]), (2, 1), &[false, true]),
            (Some([-1.0, 2.0]), (1, 1), &[true]),
            (Some([-1.0, -2.0]), (0, 1), &[]),
        ],
    );
}

#[test]
fn index_comprehension_transpose_preserves_snapshot_elements() {
    closed_matrix_turns(
        "xs := [1<index> 2<index>]\ny := [x | x <- xs]\ny'\n",
        |actual| {
            assert_eq!(matrix_shape(actual), (2, 1));
            assert_eq!(index_matrix_values(actual), [1, 2]);
        },
    );
}

#[test]
fn retained_comprehension_storage_preserves_i32_string_and_tuple_values() {
    closed_matrix_turns(
        "xs := [1<i32> 2<i32>]\ny := [x + 1<i32> | x <- xs]\ny\n",
        |actual| {
            assert_eq!(matrix_shape(actual), (1, 2));
            assert_eq!(
                matrix_element_schema(actual),
                SchemaBody::SignedInteger(mech_core::IntegerWidth::W32)
            );
            assert_eq!(i32_matrix_values(actual), [2, 3]);
        },
    );
    closed_matrix_turns("xs := [\"a\" \"b\"]\ny := [x | x <- xs]\ny\n", |actual| {
        assert_eq!(matrix_shape(actual), (1, 2));
        assert_eq!(matrix_element_schema(actual), SchemaBody::String);
        assert_eq!(string_matrix_values(actual), ["a", "b"]);
    });
    closed_matrix_turns("xs := [1 2]\ny := [(x, true) | x <- xs]\ny\n", |actual| {
        assert_eq!(matrix_shape(actual), (1, 2));
        assert!(matches!(
            matrix_element_schema(actual),
            SchemaBody::Tuple(fields)
                if matches!(fields.as_ref(), [SchemaBody::FloatingPoint(mech_core::FloatWidth::W64), SchemaBody::Bool])
        ));
        let ValueData::Matrix(matrix) = actual.data() else {
            panic!("expected matrix output: {actual:?}")
        };
        let SequenceView::Values(values) = matrix.elements() else {
            panic!("expected tuple matrix storage: {matrix:?}")
        };
        assert_eq!(values.len(), 2);
        for (value, expected) in values.iter().zip([1.0, 2.0]) {
            let ValueData::Tuple(fields) = value else {
                panic!("expected tuple element: {value:?}")
            };
            assert!(matches!(&fields[0], ValueData::F64(value) if value.to_f64() == expected));
            assert!(matches!(&fields[1], ValueData::Bool(true)));
        }
    });
    closed_matrix_turns(
        "xs := [\"a\" \"b\"]\ny := [x | x <- xs, false]\ny\n",
        |actual| {
            assert_eq!(matrix_shape(actual), (1, 0));
            assert_eq!(matrix_element_schema(actual), SchemaBody::String);
            assert!(string_matrix_values(actual).is_empty());
        },
    );
}

#[test]
fn comprehension_scalar_equality_patterns_execute_for_i32_and_string_components() {
    use mech_core::snapshot::{SnapshotValidationContext, ValueDataDraft as D};

    let cases = [
        (
            "out := [x | (x,x) <- signal<[(i32,i32)]:1,2>]\nout\n",
            D::Matrix(
                vec![
                    D::Tuple(vec![D::I32(7), D::I32(7)].into_boxed_slice()),
                    D::Tuple(vec![D::I32(7), D::I32(8)].into_boxed_slice()),
                ]
                .into_boxed_slice(),
            ),
            false,
        ),
        (
            "out := [x | (x,x) <- signal<[(string,string)]:1,2>]\nout\n",
            D::Matrix(
                vec![
                    D::Tuple(
                        vec![D::String("same".into()), D::String("same".into())].into_boxed_slice(),
                    ),
                    D::Tuple(
                        vec![D::String("same".into()), D::String("other".into())]
                            .into_boxed_slice(),
                    ),
                ]
                .into_boxed_slice(),
            ),
            true,
        ),
    ];
    for (source, data, string) in cases {
        let artifact = compiled(source).compile_artifact().unwrap();
        let input = Some(
            mech_core::ValueDraft {
                schema: artifact.inputs()[0].schema,
                shape_values: Box::new([]),
                data,
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap(),
        );
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x5a8, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::Snapshot(core::slice::from_ref(&input)),
            }])
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        let output = instance.copied_output(0).unwrap();
        if string {
            assert_eq!(string_matrix_values(&output), ["same"]);
        } else {
            assert_eq!(i32_matrix_values(&output), [7]);
        }
    }
}

#[test]
fn comprehension_whole_tuple_binding_projects_live_collection_shape_parameters() {
    let source = "first := [(x,true) | x <- signal<[f64]:1,3>, x > 1]\n\
second := [x | x <- first]\nsecond\n";
    let artifact = compiled(source).compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x5aa, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::F64(&[1.0, 2.0, 3.0]),
            }])
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        let output = instance.copied_output(0).unwrap();
        let ValueData::Matrix(matrix) = output.data() else {
            panic!("expected matrix output: {output:?}")
        };
        let SequenceView::Values(values) = matrix.elements() else {
            panic!("expected tuple elements: {matrix:?}")
        };
        assert_eq!(values.len(), 2);
        for (value, expected) in values.iter().zip([2.0, 3.0]) {
            let ValueData::Tuple(fields) = value else {
                panic!("expected tuple: {value:?}")
            };
            assert!(matches!(&fields[0], ValueData::F64(value) if value.to_f64() == expected));
            assert!(matches!(&fields[1], ValueData::Bool(true)));
        }
    }
}

#[test]
fn comprehension_finalization_accounts_for_nested_ordered_containers() {
    let source = "out := [item | item <- signal<[{u16}:130]:1,1>]\nout\n";
    let compiled = compiled(source);
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
    ] {
        let entries = (1..=130)
            .map(mech_core::ValueDataDraft::U16)
            .collect::<Vec<_>>();
        let input = Some(
            mech_core::ValueDraft {
                schema: artifact.inputs()[0].schema,
                shape_values: Box::new([]),
                data: mech_core::ValueDataDraft::Matrix(
                    vec![mech_core::ValueDataDraft::Set(entries.into_boxed_slice())]
                        .into_boxed_slice(),
                ),
            }
            .finalize(&mech_core::snapshot::SnapshotValidationContext::new(
                artifact.schemas(),
            ))
            .unwrap(),
        );
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x5a3, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::Snapshot(core::slice::from_ref(&input)),
            }])
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        let actual = instance.copied_output(0).unwrap();
        let ValueData::Matrix(matrix) = actual.data() else {
            panic!("expected matrix output: {actual:?}")
        };
        let SequenceView::Values([ValueData::Set(set)]) = matrix.elements() else {
            panic!("expected one retained set: {matrix:?}")
        };
        assert_eq!(set.elements().len(), 130);
    }
}

#[test]
fn dynamic_structural_patterns_preserve_child_wrappers_and_skip_absent_values() {
    use mech_core::snapshot::{F64Bits, SnapshotValidationContext, ValueDataDraft as D};
    use mech_core::{FloatWidth, SchemaId, ValueDraft};

    let source = "shape := (1, true)\nout := [1 | (x, *) <- signal<[*]:1,3>]\n(shape,out)\n";
    let compiled = compiled(source);
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
    ] {
        let matrix_input = artifact
            .inputs()
            .iter()
            .position(|input| {
                matches!(
                    artifact.schemas().get(input.schema).unwrap().body(),
                    SchemaBody::Matrix { .. }
                )
            })
            .unwrap();
        let input_schema = artifact.inputs()[matrix_input].schema;
        let tuple = (0..artifact.schemas().len())
            .map(|raw| SchemaId::new(raw as u32))
            .find(|id| {
                matches!(
                    artifact.schemas().get(*id).unwrap().body(),
                    SchemaBody::Tuple(fields)
                        if matches!(fields.as_ref(), [SchemaBody::FloatingPoint(FloatWidth::W64), SchemaBody::Bool])
                )
            })
            .expect("the retained shape constant contributes its tuple schema");
        let dynamic_tuple = |number| {
            D::Dynamic(Some(Box::new(ValueDraft {
                schema: tuple,
                shape_values: Box::new([]),
                data: D::Tuple(
                    vec![D::F64(F64Bits::from_f64(number)), D::Bool(number == 2.0)]
                        .into_boxed_slice(),
                ),
            })))
        };
        let values = vec![dynamic_tuple(2.0), D::Dynamic(None), dynamic_tuple(3.0)];
        let input = Some(
            ValueDraft {
                schema: input_schema,
                shape_values: Box::new([]),
                data: D::Matrix(values.into_boxed_slice()),
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap(),
        );
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x5a2, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        let inputs = [CapturedSignalInput {
            slot: instance.plan.inputs[0].slot,
            value: ResidentValueRef::Snapshot(core::slice::from_ref(&input)),
        }];
        instance
            .turn(&inputs)
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        let output = instance.copied_output(0).unwrap();
        let ValueData::Tuple(values) = output.data() else {
            panic!("expected retained result tuple: {output:?}")
        };
        let ValueData::Matrix(matrix) = &values[1] else {
            panic!("expected comprehension matrix: {:?}", values[1])
        };
        assert!(
            matches!(matrix.elements(), SequenceView::F64(values) if values.iter().map(|value| value.to_f64()).eq([1.0, 1.0])),
            "the concrete tuples match after their nested dynamic bindings finalize, while the absent dynamic is skipped"
        );
    }
}

#[test]
fn root_schema_adapting_comprehension_bindings_build_child_projections() {
    use mech_core::snapshot::{F64Bits, SnapshotValidationContext, ValueDataDraft as D};
    use mech_core::{FloatWidth, SchemaId, ValueDraft};

    let source = "shape := (1, true)\nout := [x | x<(*,*)> <- signal<[*]:1,1>]\n(shape,out)\n";
    let artifact = compiled(source).compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
    ] {
        let input_schema = artifact.inputs()[0].schema;
        let tuple = (0..artifact.schemas().len())
            .map(|raw| SchemaId::new(raw as u32))
            .find(|id| {
                matches!(
                    artifact.schemas().get(*id).unwrap().body(),
                    SchemaBody::Tuple(fields)
                        if matches!(fields.as_ref(), [SchemaBody::FloatingPoint(FloatWidth::W64), SchemaBody::Bool])
                )
            })
            .expect("the shape witness retains the concrete tuple schema");
        let input = Some(
            ValueDraft {
                schema: input_schema,
                shape_values: Box::new([]),
                data: D::Matrix(
                    vec![D::Dynamic(Some(Box::new(ValueDraft {
                        schema: tuple,
                        shape_values: Box::new([]),
                        data: D::Tuple(
                            vec![D::F64(F64Bits::from_f64(7.0)), D::Bool(true)].into_boxed_slice(),
                        ),
                    })))]
                    .into_boxed_slice(),
                ),
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap(),
        );
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x5aa, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::Snapshot(core::slice::from_ref(&input)),
            }])
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        let output = instance.copied_output(0).unwrap();
        let ValueData::Tuple(outputs) = output.data() else {
            panic!("expected document tuple: {output:?}")
        };
        let ValueData::Matrix(matrix) = &outputs[1] else {
            panic!("expected comprehension matrix: {:?}", outputs[1])
        };
        let SequenceView::Values([ValueData::Tuple(fields)]) = matrix.elements() else {
            panic!("expected one projected tuple: {matrix:?}")
        };
        assert!(matches!(
            fields.as_ref(),
            [ValueData::Dynamic(number), ValueData::Dynamic(flag)]
                if matches!(number.value().map(|value| value.data()), Some(ValueData::F64(value)) if value.to_f64() == 7.0)
                    && matches!(flag.value().map(|value| value.data()), Some(ValueData::Bool(true)))
        ));
    }
}

#[test]
fn dynamic_comprehension_component_binding_uses_addressable_schema_and_selected_footprint() {
    use mech_core::snapshot::{F64Bits, SnapshotValidationContext, ValueDataDraft as D};
    use mech_core::{FloatWidth, SchemaId, ValueDraft};

    let source =
        "shape := ((1, true), \"seed\")\nout := [1 | (x<*>, *) <- signal<[*]:1,1>]\n(shape,out)\n";
    let compiled = compiled(source);
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
    ] {
        let input_schema = artifact
            .inputs()
            .iter()
            .find(|input| {
                matches!(
                    artifact.schemas().get(input.schema).unwrap().body(),
                    SchemaBody::Matrix { element, .. }
                        if matches!(element.as_ref(), SchemaBody::Dynamic)
                )
            })
            .unwrap()
            .schema;
        let outer = (0..artifact.schemas().len())
            .map(|raw| SchemaId::new(raw as u32))
            .find(|id| {
                matches!(
                    artifact.schemas().get(*id).unwrap().body(),
                    SchemaBody::Tuple(fields)
                        if matches!(
                            fields.as_ref(),
                            [SchemaBody::Tuple(inner), SchemaBody::String]
                                if matches!(inner.as_ref(), [SchemaBody::FloatingPoint(FloatWidth::W64), SchemaBody::Bool])
                        )
                )
            })
            .expect("the retained source tuple owns the dynamic payload schema");
        assert!(artifact.schemas().entries().any(|entry| {
            matches!(
                entry.schema().body(),
                SchemaBody::Tuple(fields)
                    if matches!(fields.as_ref(), [SchemaBody::FloatingPoint(FloatWidth::W64), SchemaBody::Bool])
            )
        }));
        let item = D::Dynamic(Some(Box::new(ValueDraft {
            schema: outer,
            shape_values: Box::new([]),
            data: D::Tuple(
                vec![
                    D::Tuple(
                        vec![D::F64(F64Bits::from_f64(7.0)), D::Bool(true)].into_boxed_slice(),
                    ),
                    D::String("x".repeat(64)),
                ]
                .into_boxed_slice(),
            ),
        })));
        let input = Some(
            ValueDraft {
                schema: input_schema,
                shape_values: Box::new([]),
                data: D::Matrix(vec![item].into_boxed_slice()),
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap(),
        );
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x5a5, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::Snapshot(core::slice::from_ref(&input)),
            }])
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        let output = instance.copied_output(0).unwrap();
        let ValueData::Tuple(values) = output.data() else {
            panic!("expected document result tuple: {output:?}")
        };
        let ValueData::Matrix(matrix) = &values[1] else {
            panic!("expected comprehension output: {:?}", values[1])
        };
        assert!(matches!(
            matrix.elements(),
            SequenceView::F64(values)
                if values.iter().map(|value| value.to_f64()).eq([1.0])
        ));
    }
}

#[test]
fn concrete_collection_binding_annotations_unwrap_dynamic_payloads() {
    use mech_core::snapshot::{F64Bits, SnapshotValidationContext, ValueDataDraft as D};
    use mech_core::{FloatWidth, SchemaId, ValueDraft};

    let source = "out := [x | x<f64> <- signal<[*]:1,2>]\nout\n";
    let compiled = compiled(source);
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
    ] {
        let input_schema = artifact.inputs()[0].schema;
        let f64_schema = (0..artifact.schemas().len())
            .map(|raw| SchemaId::new(raw as u32))
            .find(|id| {
                matches!(
                    artifact.schemas().get(*id).unwrap().body(),
                    SchemaBody::FloatingPoint(FloatWidth::W64)
                )
            })
            .expect("the concrete binding contributes its f64 schema");
        let dynamic = |number| {
            D::Dynamic(Some(Box::new(ValueDraft {
                schema: f64_schema,
                shape_values: Box::new([]),
                data: D::F64(F64Bits::from_f64(number)),
            })))
        };
        let input = Some(
            ValueDraft {
                schema: input_schema,
                shape_values: Box::new([]),
                data: D::Matrix(vec![dynamic(2.0), dynamic(3.0)].into_boxed_slice()),
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap(),
        );
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x5a4, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::Snapshot(core::slice::from_ref(&input)),
            }])
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        let output = instance.copied_output(0).unwrap();
        let ValueData::Matrix(matrix) = output.data() else {
            panic!("expected matrix output: {output:?}")
        };
        assert!(matches!(
            matrix.elements(),
            SequenceView::F64(values)
                if values.iter().map(|value| value.to_f64()).eq([2.0, 3.0])
        ));
    }
}

#[test]
fn comprehension_foreign_dynamic_schemas_survive_pattern_matching() {
    use mech_core::snapshot::{SnapshotValidationContext, ValueDataDraft as D};
    use mech_core::{SchemaDraft, SchemaTableBuilder, ValueDraft};

    let source = "out := [1 | (x, *) <- signal<[*]:1,1>]\nout\n";
    let compiled = compiled(source);
    let artifact = compiled.compile_artifact().unwrap();
    // Structural control retains Bool; use two absent children for this witness.
    let tuple_schema = SchemaDraft {
        body: SchemaBody::Tuple(
            vec![
                SchemaBody::String,
                SchemaBody::SignedInteger(mech_core::IntegerWidth::W32),
            ]
            .into_boxed_slice(),
        ),
        dimension_parameters: Box::new([]),
    }
    .finalize()
    .unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
    ] {
        assert!(artifact.schemas().find_by_key(tuple_schema.key()).is_none());
        assert!(
            artifact.schemas().entries().all(|entry| !matches!(
                entry.schema().body(),
                SchemaBody::String | SchemaBody::SignedInteger(mech_core::IntegerWidth::W32)
            )),
            "the plan deliberately lacks both the foreign tuple and its child schemas",
        );
        let dynamic_input = &artifact.inputs()[0];
        let mut foreign_builder = SchemaTableBuilder::new();
        let tuple = foreign_builder.insert(tuple_schema.clone()).unwrap();
        let unrelated = foreign_builder
            .insert(
                SchemaDraft {
                    body: SchemaBody::Tuple(vec![SchemaBody::Bool; 1_024].into_boxed_slice()),
                    dimension_parameters: Box::new([]),
                }
                .finalize()
                .unwrap(),
            )
            .unwrap();
        let outer = foreign_builder
            .insert(
                artifact
                    .schemas()
                    .get(dynamic_input.schema)
                    .unwrap()
                    .clone(),
            )
            .unwrap();
        let foreign_build = foreign_builder.finish().unwrap();
        let tuple = foreign_build.resolve(tuple).unwrap();
        let unrelated = foreign_build.resolve(unrelated).unwrap();
        let outer = foreign_build.resolve(outer).unwrap();
        let foreign_schemas = std::sync::Arc::new(foreign_build.table);
        let unrelated_key = foreign_schemas.entry(unrelated).unwrap().key();
        let input = Some(
            ValueDraft {
                schema: outer,
                shape_values: Box::new([]),
                data: D::Matrix(
                    vec![D::Dynamic(Some(Box::new(ValueDraft {
                        schema: tuple,
                        shape_values: Box::new([]),
                        data: D::Tuple(
                            vec![D::String("foreign".into()), D::I32(7)].into_boxed_slice(),
                        ),
                    })))]
                    .into_boxed_slice(),
                ),
            }
            .finalize(&SnapshotValidationContext::with_shared_schemas(
                &foreign_schemas,
            ))
            .unwrap(),
        );
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x5a7, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::Snapshot(core::slice::from_ref(&input)),
            }])
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        let output = instance.copied_output(0).unwrap();
        let ValueData::Matrix(matrix) = output.data() else {
            panic!("expected matrix output: {output:?}")
        };
        assert!(matches!(
            matrix.elements(),
            SequenceView::F64(values)
                if values.iter().map(|value| value.to_f64()).eq([1.0])
        ));
        assert!(
            output
                .schemas()
                .unwrap()
                .find_by_key(unrelated_key)
                .is_none(),
            "the merged comprehension arena excludes unrelated foreign schemas",
        );
    }
}

#[test]
fn comprehension_same_plan_dynamic_schema_supplies_missing_pattern_children() {
    use mech_core::snapshot::{SnapshotValidationContext, ValueDataDraft as D};
    use mech_core::{SchemaDraft, SchemaTableBuilder, ValueDraft};
    use mech_engine::ProgramArtifactDraft;

    let source = "out := [1 | (x, *) <- signal<[*]:1,1>]\nout\n";
    let compiled = compiled(source);
    let artifact = compiled.compile_artifact().unwrap();
    // Structural control retains Bool; use two absent children for this witness.
    let tuple_schema = SchemaDraft {
        body: SchemaBody::Tuple(
            vec![
                SchemaBody::String,
                SchemaBody::SignedInteger(mech_core::IntegerWidth::W32),
            ]
            .into_boxed_slice(),
        ),
        dimension_parameters: Box::new([]),
    }
    .finalize()
    .unwrap();
    let mut additional = SchemaTableBuilder::new();
    additional.insert(tuple_schema.clone()).unwrap();
    let additional = additional.finish().unwrap().table;
    assert_eq!(
        additional.len(),
        1,
        "the hand-authored arena omits child schemas"
    );
    let schemas = artifact
        .schemas()
        .extend_preserving_ids(&additional)
        .unwrap();
    assert!(schemas.find_by_key(tuple_schema.key()).is_some());
    assert!(schemas.entries().all(|entry| !matches!(
        entry.schema().body(),
        SchemaBody::String | SchemaBody::SignedInteger(mech_core::IntegerWidth::W32)
    )));
    let artifact = ProgramArtifactDraft {
        schemas,
        constants: artifact.constants().clone(),
        contracts: artifact.contracts().clone(),
        requirements: artifact.requirements().clone(),
        inputs: artifact.inputs().to_vec().into_boxed_slice(),
        slots: artifact.slots().to_vec().into_boxed_slice(),
        nodes: artifact.nodes().to_vec().into_boxed_slice(),
        bindings: artifact.bindings().to_vec().into_boxed_slice(),
        outputs: artifact.outputs().to_vec().into_boxed_slice(),
        constraints: artifact.constraints().to_vec().into_boxed_slice(),
        compute_regions: artifact.compute_regions().to_vec().into_boxed_slice(),
    }
    .finalize()
    .unwrap();
    let shared_schemas = std::sync::Arc::new(artifact.schemas().clone());
    let tuple = shared_schemas.find_by_key(tuple_schema.key()).unwrap();
    let outer = artifact.inputs()[0].schema;
    let input = Some(
        ValueDraft {
            schema: outer,
            shape_values: Box::new([]),
            data: D::Matrix(
                vec![D::Dynamic(Some(Box::new(ValueDraft {
                    schema: tuple,
                    shape_values: Box::new([]),
                    data: D::Tuple(
                        vec![D::String("same-plan".into()), D::I32(7)].into_boxed_slice(),
                    ),
                })))]
                .into_boxed_slice(),
            ),
        }
        .finalize(&SnapshotValidationContext::with_shared_schemas(
            &shared_schemas,
        ))
        .unwrap(),
    );
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x5a8, 0),
        &artifact,
        &catalog.build().unwrap(),
        &ActivationFacts::default(),
    )
    .unwrap();
    instance
        .turn(&[CapturedSignalInput {
            slot: instance.plan.inputs[0].slot,
            value: ResidentValueRef::Snapshot(core::slice::from_ref(&input)),
        }])
        .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
    let output = instance.copied_output(0).unwrap();
    let ValueData::Matrix(matrix) = output.data() else {
        panic!("expected matrix output: {output:?}")
    };
    assert!(matches!(
        matrix.elements(),
        SequenceView::F64(values) if values.iter().map(|value| value.to_f64()).eq([1.0])
    ));
    let output_schemas = output.schemas().unwrap();
    assert!(
        output_schemas
            .entries()
            .any(|entry| matches!(entry.schema().body(), SchemaBody::String))
    );
    assert!(output_schemas.entries().any(|entry| matches!(
        entry.schema().body(),
        SchemaBody::SignedInteger(mech_core::IntegerWidth::W32)
    )));
}

#[test]
fn captured_foreign_dynamic_schema_survives_comprehension_yield() {
    use mech_core::snapshot::{F64Bits, SnapshotValidationContext, ValueDataDraft as D};
    use mech_core::{FloatWidth, SchemaBody, SchemaDraft, SchemaTableBuilder, ValueDraft};

    let source = "captured := signal<(f64,*)>\nout := [captured | x <- [1]]\nout\n";
    let artifact = compiled(source).compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
    ] {
        let tuple_schema = SchemaDraft {
            body: SchemaBody::Tuple(
                vec![SchemaBody::FloatingPoint(FloatWidth::W64), SchemaBody::Bool]
                    .into_boxed_slice(),
            ),
            dimension_parameters: Box::new([]),
        }
        .finalize()
        .unwrap();
        assert!(
            artifact
                .schemas()
                .entries()
                .all(|entry| entry.key() != tuple_schema.key())
        );
        let mut foreign_builder = SchemaTableBuilder::new();
        let tuple = foreign_builder.insert(tuple_schema.clone()).unwrap();
        let outer = foreign_builder
            .insert(
                artifact
                    .schemas()
                    .get(artifact.inputs()[0].schema)
                    .unwrap()
                    .clone(),
            )
            .unwrap();
        let foreign_build = foreign_builder.finish().unwrap();
        let tuple = foreign_build.resolve(tuple).unwrap();
        let outer = foreign_build.resolve(outer).unwrap();
        let foreign_schemas = std::sync::Arc::new(foreign_build.table);
        let input = Some(
            ValueDraft {
                schema: outer,
                shape_values: Box::new([]),
                data: D::Tuple(
                    vec![
                        D::F64(F64Bits::from_f64(1.0)),
                        D::Dynamic(Some(Box::new(ValueDraft {
                            schema: tuple,
                            shape_values: Box::new([]),
                            data: D::Tuple(
                                vec![D::F64(F64Bits::from_f64(9.0)), D::Bool(false)]
                                    .into_boxed_slice(),
                            ),
                        }))),
                    ]
                    .into_boxed_slice(),
                ),
            }
            .finalize(&SnapshotValidationContext::with_shared_schemas(
                &foreign_schemas,
            ))
            .unwrap(),
        );
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x5a9, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::Snapshot(core::slice::from_ref(&input)),
            }])
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        let output = instance.copied_output(0).unwrap();
        let ValueData::Matrix(matrix) = output.data() else {
            panic!("expected matrix output: {output:?}")
        };
        let SequenceView::Values([ValueData::Tuple(fields)]) = matrix.elements() else {
            panic!("expected retained tuple output: {matrix:?}")
        };
        let ValueData::Dynamic(dynamic) = &fields[1] else {
            panic!("expected retained Dynamic field: {:?}", fields[1])
        };
        assert_eq!(dynamic.value().unwrap().schema_key(), tuple_schema.key(),);
    }
}

#[test]
fn comprehension_capture_schema_mismatch_cannot_publish() {
    use mech_engine::resident::CapturedValueInput;

    let source = "xs := signal<[i32]:1,2>\nother := [1 2]\ny := [x | x <- xs]\ny\n";
    let artifact = compiled(source).compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
    ] {
        assert_eq!(artifact.inputs().len(), 1, "{source:?}");
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x5a0, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        let wrong = (0..artifact.constants().len())
            .filter_map(|raw| {
                artifact
                    .constants()
                    .get(mech_core::ConstantId::new(raw as u32))
            })
            .find(|value| {
                matches!(
                    artifact
                        .schemas()
                        .get(value.schema())
                        .map(|schema| schema.body()),
                    Some(SchemaBody::FloatingPoint(mech_core::FloatWidth::W64))
                )
            })
            .expect("source retains an f64 constant");
        let before_epoch = instance.published_epoch();
        let before_hash = instance.published_state_hash();
        assert!(
            instance
                .prepare_turn_values(&[CapturedValueInput {
                    slot: instance.plan.inputs[0].slot,
                    value: wrong,
                }])
                .is_err(),
            "mismatched capture must reject"
        );
        assert_eq!(instance.published_epoch(), before_epoch);
        assert_eq!(instance.published_state_hash(), before_hash);
    }
}

#[test]
fn interactive_fixture_executes_and_retains_state_across_turns() {
    let source = include_str!("../../../tests/fixtures/syntax-source-boundary/interactive.mec");
    assert_eq!(source, "~answer := 0\nanswer += 1\nanswer\n");
    turns(source, &[1.0, 2.0]);
}

#[test]
fn mixed_dynamic_table_cells_survive_live_row_assembly_and_decode() {
    turns(
        "~n := 1.0\nn += 1.0\npaint := | fill<*> x<f64> | \"none\" n | 7u64 4.0 |\npaint.x[1] + paint.x[2]\n",
        &[6.0, 7.0],
    );
    let erased = "distance<m_f64> := 1\npaint := | fill<*> | distance |\npaint\n";
    assert!(CanonicalSourceFrontend.compile(&document(erased)).is_err());
}

#[test]
fn flat_matrix_reads_keep_whole_positions_from_checked_rounding() {
    let source = "a := [10; 20; 30]\n~i := 0.75\ni += 1.0\np := (math/floor(i) % 3.0) + 1.0\nx := a[p]\ny := a[p,1]\nx + y\n";
    turns(source, &[40.0, 60.0, 20.0]);
    turns("a := [10; 20; 30]\na[math/floor(-1.5)]\n", &[20.0, 20.0]);
    for rejected in [
        "a := [10; 20]\n~i := 1.5\na[i]\n",
        "a := [10; 20]\nfloor(n<f64>) => <f64> := n.\na[floor(1.5)]\n",
        "a := [10; 20]\na[math/floor(1.5) + 0.5]\n",
        "a := [10; 20]\ni<m_f64> := 1\na[i]\n",
        "a := (10, 20)\ni := 1.0\na[i]\n",
        "a := [10; 20]\na[[1f64 2f64]]\n",
    ] {
        assert!(
            CanonicalSourceFrontend
                .compile(&document(rejected))
                .is_err(),
            "{rejected}"
        );
    }
}

#[test]
fn indexed_document_updates_use_canonical_assignment_and_preserve_state_order() {
    for (source, expected) in [
        (
            "~numbers := [1, 2, 3, 4, 5]\nnumbers[2] = 10\nnumbers[2]\n",
            [10.0, 10.0],
        ),
        (
            "~numbers := [1, 2, 3]\nnumbers[2] += 1\nnumbers[2]\n",
            [3.0, 4.0],
        ),
        (
            "~numbers := [1, 2, 3]\nnumbers[2] = 10\nbefore := numbers[2]\nnumbers[2] += 2\nbefore + numbers[2]\n",
            [22.0, 22.0],
        ),
        (
            "~numbers := [1, 2, 3]\nnumbers[1..=2] = 10\nnumbers[1] + numbers[2] + numbers[3]\n",
            [23.0, 23.0],
        ),
        (
            "~numbers := [1, 2; 3, 4]\nnumbers[:,:] = [5, 6; 7, 8]\nnumbers[2,2]\n",
            [8.0, 8.0],
        ),
        (
            "~numbers := [1, 2; 3, 4]\nnumbers[:,:] = 9\nnumbers[1,1] + numbers[2,2]\n",
            [18.0, 18.0],
        ),
        (
            "~numbers := [1, 2; 3, 4]\nnumbers[:] = [5, 6; 7, 8]\nnumbers[2,2]\n",
            [8.0, 8.0],
        ),
        (
            "~numbers := [1, 2; 3, 4]\nnumbers[:] = 9\nnumbers[1,1] + numbers[2,2]\n",
            [18.0, 18.0],
        ),
        (
            "~numbers := [1, 2; 3, 4]\nnumbers[2,1] = 10\nnumbers[2,1]\n",
            [10.0, 10.0],
        ),
        (
            "~record := {value: 1}\nrecord.value += 1\nrecord.value\n",
            [2.0, 3.0],
        ),
        (
            "~record := {values: [1, 2]}\nrecord.values[2] += 1\nrecord.values[2]\n",
            [3.0, 4.0],
        ),
        (
            "~numbers := [1, 2]\nnumbers[1] += 1\nnumbers[2] = 2\nnumbers[1] + numbers[2]\n",
            [4.0, 5.0],
        ),
        ("~pair := (1, 2)\npair.2 += 1\npair.2\n", [3.0, 4.0]),
        (
            "~record := {a: 1, b: 2}\nrecord.b,a = (3, 4)\nrecord.a + record.b\n",
            [7.0, 7.0],
        ),
        (
            "~numbers := [1, 2; 3, 4]\nnumbers[2,:] = 10\nnumbers[2,1] + numbers[2,2]\n",
            [20.0, 20.0],
        ),
        (
            "~numbers := [1, 2; 3, 4]\nnumbers[:,2] += 1\nnumbers[1,2] + numbers[2,2]\n",
            [8.0, 10.0],
        ),
    ] {
        turns(source, &expected);
    }
}

#[test]
fn whole_value_document_assignment_does_not_emit_a_discarded_selection() {
    for selection in [":", ":,:"] {
        let source =
            format!("~matrix := [1, 2; 3, 4]\nmatrix[{selection}] = [5, 6; 7, 8]\nmatrix\n");
        let compiled = compiled(&source);
        let operations = compiled
            .program()
            .nodes
            .iter()
            .map(|node| {
                node.operation()
                    .expect("ordinary source operation")
                    .canonical_name()
            })
            .collect::<Vec<_>>();
        assert!(
            operations
                .iter()
                .any(|operation| operation == "core/assign/whole-value"),
            "{source}"
        );
        assert!(
            !operations
                .iter()
                .any(|operation| operation == "access/range"),
            "{source}: {operations:?}"
        );
        compiled.compile_artifact().unwrap();
    }
}

#[test]
fn document_bindings_preserve_empty_errors_and_contextual_optional_state() {
    for source in [
        "x := _\nx\n",
        "~x := _\nx\n",
        "~x := 1\nx = _\nx\n",
        "_\n1\n",
        "```mech\n_\n1\n```\n",
    ] {
        let error = CanonicalSourceFrontend
            .compile_document(&document(source))
            .err()
            .expect("an unresolved binding must not become an executable value");
        assert_eq!(error.code, "source-semantics/unresolved-empty-expression");
        assert_eq!(error.anchor.document, DocumentId(0x570));
        assert_eq!(error.anchor.revision, Revision(7));
        assert_eq!(
            &source[error.anchor.range.start.0 as usize..error.anchor.range.end.0 as usize],
            "_",
        );
    }
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for source in ["~x<u8?> := _\nx\n", "~x<u8?> := 1u8\nx = _\nx\n"] {
        let program = compiled(source);
        assert!(program.program().inputs.is_empty());
        let artifact = program.compile_artifact().unwrap();
        let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x578, 0),
            &decoded,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        for _ in 0..2 {
            instance.turn(&[]).unwrap();
            assert!(
                matches!(
                    instance.copied_output(0).unwrap().data(),
                    ValueData::Option(None)
                ),
                "{source}"
            );
        }
    }
}

#[test]
fn discarded_candidate_does_not_advance_document_state() {
    let compiled = compiled("~answer := 0\nanswer += 1\nanswer\n");
    let artifact = compiled.compile_artifact().unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x571, 0),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    {
        let candidate = instance.prepare_turn(&[]).unwrap();
        let output = candidate.copied_output(0).unwrap();
        let ValueData::F64(value) = output.data() else {
            panic!("scalar candidate")
        };
        assert_eq!(value.to_f64(), 1.0);
    }
    for expected in [1.0, 2.0] {
        instance.turn(&[]).unwrap();
        let output = instance.copied_output(0).unwrap();
        let ValueData::F64(value) = output.data() else {
            panic!("scalar published output")
        };
        assert_eq!(value.to_f64(), expected);
    }
}

#[test]
fn indexed_candidates_abort_without_mutating_published_state() {
    for failing in [false, true] {
        let source = if failing {
            "~numbers := [1, 2]\nnumbers[2] += 1\nnumbers[0] = 9\nnumbers[2]\n"
        } else {
            "~numbers := [1, 2]\nnumbers[2] += 1\nnumbers[2]\n"
        };
        let compiled = compiled(source);
        let bytes =
            mech_engine::encode_program_artifact_bytecode_v1(&compiled.compile_artifact().unwrap())
                .unwrap();
        let artifact = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x572, 0),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        let before = instance.published_state_hash();
        if failing {
            assert!(instance.turn(&[]).is_err());
            assert_eq!(instance.published_state_hash(), before);
            assert!(instance.turn_without_summary(&[]).is_err());
            assert_eq!(instance.published_state_hash(), before);
        } else {
            {
                let candidate = instance.prepare_turn(&[]).unwrap();
                let output = candidate.copied_output(0).unwrap();
                let ValueData::F64(value) = output.data() else {
                    panic!("scalar candidate")
                };
                assert_eq!(value.to_f64(), 3.0);
            }
            assert_eq!(instance.published_state_hash(), before);
            instance.turn_without_summary(&[]).unwrap();
            let output = instance.copied_output(0).unwrap();
            let ValueData::F64(value) = output.data() else {
                panic!("scalar output")
            };
            assert_eq!(value.to_f64(), 3.0);
        }
    }
}

#[test]
fn sequential_updates_read_the_preceding_candidate_and_keep_one_writer() {
    turns(
        "~answer := 0\nanswer += 1\nanswer *= 2\nanswer\n",
        &[2.0, 6.0],
    );
    turns(
        "~answer := 1\nanswer += 1\nanswer += answer\nanswer\n",
        &[4.0, 10.0],
    );
    turns(
        "~answer := 0\nanswer = 3\nanswer += 1\nanswer\n",
        &[4.0, 4.0],
    );
    turns(
        "~left := 0\n~right := 1\nleft += right\nright += left\nright\n",
        &[2.0, 5.0],
    );
}

#[test]
fn immutable_reads_retain_their_source_order_value() {
    turns(
        "~answer := 0\nbefore := answer\nanswer += 1\nbefore\n",
        &[0.0, 1.0],
    );
    turns(
        "~answer := 0\nanswer += 1\nafter := answer\nanswer += 1\nafter\n",
        &[1.0, 3.0],
    );
}

#[test]
fn each_assignment_operator_uses_maintained_arithmetic() {
    for (source, expected) in [
        ("~answer := 8\nanswer -= 2\nanswer\n", [6.0, 4.0]),
        ("~answer := 8\nanswer /= 2\nanswer\n", [4.0, 2.0]),
        ("~answer := 2\nanswer ^= 2\nanswer\n", [4.0, 16.0]),
    ] {
        turns(source, &expected);
    }
}

#[test]
fn assignment_errors_are_anchored_to_the_target_or_value() {
    for (source, code, anchor_text) in [
        (
            "answer += 1\n",
            "source-semantics/unknown-assignment-target",
            "answer",
        ),
        (
            "answer := 0\nanswer += 1\n",
            "source-semantics/immutable-assignment-target",
            "answer",
        ),
        (
            "~answer := 0\ncopy := answer\ncopy += 1\n",
            "source-semantics/immutable-assignment-target",
            "copy",
        ),
        (
            "~answer := 0\nanswer = true\n",
            "source-semantics/incompatible-assignment-kind",
            "true",
        ),
        (
            "~answer := 0\nanswer[1] += 1\n",
            "source-semantics/unsupported-assignment-target",
            "[1]",
        ),
    ] {
        let error = CanonicalSourceFrontend
            .compile_document(&document(source))
            .err()
            .expect("invalid assignment must fail");
        #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
        {
            let checked = CanonicalSourceFrontend
                .check_module(&document(source), "main", &[], None)
                .err()
                .expect("checked assignment must fail");
            assert_eq!(checked.code, code, "{source:?}: {checked}");
            assert_eq!(checked.anchor, error.anchor, "{source:?}: {checked}");
        }
        assert_eq!(error.code, code, "{source:?}");
        assert_eq!(error.anchor.document, DocumentId(0x570));
        assert_eq!(error.anchor.revision, Revision(7));
        assert_eq!(
            &source[error.anchor.range.start.0 as usize..error.anchor.range.end.0 as usize],
            anchor_text
        );
    }
}

#[test]
fn document_display_and_child_scopes_do_not_execute_updates() {
    turns(
        "~answer := 0\n\nDisplayed {{answer += 100}}.\n\nanswer += 1\nanswer\n",
        &[1.0, 2.0],
    );
    turns(
        "~answer := 0\n~∘~⸢answer += 100\n⸥\nanswer += 1\nanswer\n",
        &[1.0, 2.0],
    );
    turns_for_output(
        "~answer := 0\nanswer += 1\n\nEvaluated {answer + 10}.\n",
        &[11.0, 12.0],
        mech_engine::SourceDocumentOutputKind::Inline,
    );
}

#[test]
fn comprehension_reads_the_source_order_state_candidate_after_writer_reordering() {
    let compiled = compiled("~answer := 0\nanswer += 1\n[answer + x | x <- [1 2]]\n");
    let bytes =
        mech_engine::encode_program_artifact_bytecode_v1(&compiled.compile_artifact().unwrap())
            .unwrap();
    let artifact = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x571, 0),
        &artifact,
        &catalog.build().unwrap(),
        &ActivationFacts::default(),
    )
    .unwrap();
    let output = compiled
        .document_outputs()
        .iter()
        .find(|binding| binding.kind == mech_engine::SourceDocumentOutputKind::Program)
        .unwrap()
        .output as usize;
    for expected in [[2.0, 3.0], [3.0, 4.0]] {
        instance.turn(&[]).unwrap();
        assert_eq!(
            instance
                .copied_output(output)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            mech_core::ValueDataDraft::Matrix(
                expected
                    .into_iter()
                    .map(|value| mech_core::ValueDataDraft::F64(
                        mech_core::snapshot::F64Bits::from_f64(value)
                    ))
                    .collect()
            )
        );
    }
}

#[test]
fn named_document_scopes_execute_separately_and_share_repeated_fences() {
    let source = "~counter := 100\ncounter += 10\ncounter\n\n```mech:left\n~counter := 0\ncounter += 1\ncounter\n```\n\n```mech:right\n~counter := 10\ncounter += 5\ncounter\n```\n\n```mech:left\ncounter += 2\ncounter\n```\n";
    turns(source, &[110.0, 120.0]);
    for (name, expected, fences) in [("left", [3.0, 6.0], 2), ("right", [15.0, 20.0], 1)] {
        let program = CanonicalSourceFrontend
            .compile_named_document_scope(&document(source), name)
            .unwrap();
        assert_eq!(program.document_outputs().len(), fences + 1);
        assert_eq!(program.program().states.len(), 1);
        compiled_turns(
            program,
            source,
            &expected,
            mech_engine::SourceDocumentOutputKind::Program,
        );
    }
}

#[test]
fn absent_named_scopes_never_fall_back_to_the_root_program() {
    let source = "answer := 42\n\n```mech:disabled\nanswer := 99\n```\n";
    for name in ["missing", "disabled", "hidden", ""] {
        let error = CanonicalSourceFrontend
            .compile_named_document_scope(&document(source), name)
            .err()
            .expect("missing scope has no executable units");
        assert_eq!(error.code, "source-semantics/empty-document");
    }
}

#[test]
fn derived_updates_compare_final_output_to_the_value_before_seeding() {
    use mech_core::{
        BoundResidentKernel, ChangeDetectionPolicy, OutputConstruction, ResidentKernelError,
        ResidentKernelInputs, ResidentValueMut,
    };
    use mech_engine::resident::ActivatedTurnStep;

    fn leave_seed_unchanged(
        _: &BoundResidentKernel,
        _: &dyn ResidentKernelInputs,
        _: ResidentValueMut<'_>,
    ) -> Result<bool, ResidentKernelError> {
        Ok(false)
    }

    for (exact_scalar, source) in [
        (
            false,
            "~tick := 0\ntick += 1\n~values := [0]\nvalues[1] = tick\nvalues[1] = 0\nvalues[1]\n",
        ),
        (
            false,
            "~tick := 0\ntick += 1\n~values := {value: 0}\nvalues.value = tick\nvalues.value = 0\nvalues.value\n",
        ),
        (
            true,
            "~values := [0]\nvalues[1] += 1\nvalues[1] += 1\nvalues[1]\n",
        ),
    ] {
        let artifact = compiled(source).compile_artifact().unwrap();
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let mut instances = (0..2)
            .map(|id| {
                activate(
                    ReactiveInstanceId::new(0x580, id),
                    &artifact,
                    &catalog,
                    &ActivationFacts::default(),
                )
                .unwrap()
            })
            .collect::<Vec<_>>();
        let mut summaries = Vec::new();
        for (forced, instance) in instances.iter_mut().enumerate() {
            instance.turn(&[]).unwrap();
            let update = instance
                .plan
                .steps
                .iter()
                .enumerate()
                .filter_map(|(index, step)| match step {
                    ActivatedTurnStep::Kernel(node)
                        if artifact.slots()[node.write.slot.get() as usize].role
                            == mech_engine::SlotRole::Derived
                            && matches!(
                                node.construction,
                                OutputConstruction::ReadModifyWrite { .. }
                            ) =>
                    {
                        Some(index)
                    }
                    _ => None,
                })
                .last()
                .unwrap();
            if exact_scalar {
                instance.plan.replace_kernel_for_test(
                    update,
                    BoundResidentKernel::new(leave_seed_unchanged, Box::new([])),
                );
            }
            instance.plan.set_change_detection_for_test(
                update,
                if forced == 1 {
                    ChangeDetectionPolicy::AlwaysChanged
                } else if exact_scalar {
                    ChangeDetectionPolicy::ExactScalar
                } else {
                    ChangeDetectionPolicy::KernelReported
                },
            );
            summaries.push(instance.turn(&[]).unwrap());
            let output = instance.copied_output(0).unwrap();
            let ValueData::F64(value) = output.data() else {
                panic!("scalar result")
            };
            assert_eq!(value.to_f64(), if exact_scalar { 3.0 } else { 0.0 });
        }
        if !exact_scalar {
            assert!(
                summaries[0].dirty_nodes < summaries[1].dirty_nodes,
                "an unchanged final update must not dirty its consumers"
            );
        }
    }
}

#[test]
fn sequential_derived_updates_share_only_the_largest_rmw_backup_region() {
    use mech_core::{AllocationRole, MemoryLifetime, MemoryObjectOwner};

    let source = "~tick := 0\ntick += 1\n~small := [0, 0]\nsmall[1] = tick\nsmall[1] = 0\n~large := [0, 0, 0, 0]\nlarge[1] = tick\nlarge[1] = 0\nsmall[1] + large[1]\n";
    let artifact = compiled(&source).compile_artifact().unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x582, 0),
        &artifact,
        &catalog.build().unwrap(),
        &ActivationFacts::default(),
    )
    .unwrap();
    let backups = instance
        .plan
        .memory_plan
        .allocations
        .iter()
        .filter(|allocation| {
            allocation.role == AllocationRole::Scratch
                && matches!(allocation.owner, MemoryObjectOwner::TransactionStage { .. })
                && matches!(allocation.lifetime, MemoryLifetime::Turn { .. })
        })
        .collect::<Vec<_>>();
    assert!(backups.len() >= 4, "{:#?}", instance.plan.memory_plan);
    let group = backups[0].reuse_group.unwrap();
    let arena_id = backups[0].placement.arena;
    assert!(backups.iter().all(|backup| {
        backup.reuse_group == Some(group)
            && backup.placement.arena == arena_id
            && backup.placement.offset == 0
    }));
    let maximum = backups
        .iter()
        .map(|backup| backup.capacity_bytes)
        .max()
        .unwrap();
    let sum = backups
        .iter()
        .map(|backup| backup.capacity_bytes)
        .sum::<u64>();
    assert!(sum > maximum);
    let arena = instance
        .plan
        .memory_plan
        .arenas
        .iter()
        .find(|arena| arena.id == arena_id)
        .unwrap();
    assert_eq!(arena.capacity_bytes, maximum);
    instance.turn(&[]).unwrap();
    let output = instance.copied_output(0).unwrap();
    let ValueData::F64(value) = output.data() else {
        panic!("scalar result")
    };
    assert_eq!(value.to_f64(), 0.0);
}

#[test]
fn derived_snapshot_updates_release_budgeted_prior_outputs_on_abort_and_drop() {
    use mech_engine::resident::{ResidentActivationOptions, activate_with_options};
    let artifact =
        compiled("~record := {values: [1, 2]}\nrecord.values[2] += 1\nrecord.values[2]\n")
            .compile_artifact()
            .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let budget = mech_core::ManagedMemoryBudget::new(1 << 24);
    let mut instance = activate_with_options(
        ReactiveInstanceId::new(0x581, 0),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
        ResidentActivationOptions {
            memory_budget: Some(budget.clone()),
            ..Default::default()
        },
    )
    .unwrap();
    let before = instance.published_state_hash();
    for _ in 0..3 {
        drop(instance.prepare_turn(&[]).unwrap());
        assert_eq!(instance.published_state_hash(), before);
    }
    for expected in [3.0, 4.0, 5.0] {
        instance.turn_without_summary(&[]).unwrap();
        let output = instance.copied_output(0).unwrap();
        let ValueData::F64(value) = output.data() else {
            panic!("scalar result")
        };
        assert_eq!(value.to_f64(), expected);
    }
    drop(instance);
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn configured_fences_execute_updates_when_their_result_is_hidden() {
    for suffix in ["", ":worker"] {
        let source = format!(
            "```mech{suffix}{{output: false, color: red}}\n~counter := 0\ncounter += 1\ncounter\n```\n"
        );
        let document = document(&source);
        let compiled = if suffix.is_empty() {
            CanonicalSourceFrontend.compile_document(&document)
        } else {
            CanonicalSourceFrontend.compile_named_document_scope(&document, "worker")
        }
        .unwrap();
        assert_eq!(
            compiled.document_outputs().len(),
            1,
            "only the program result is published"
        );
        compiled_turns(
            compiled,
            &source,
            &[1.0, 2.0],
            mech_engine::SourceDocumentOutputKind::Program,
        );
    }
    let source = "```mech:hidden{output: true}\n~counter := 0\ncounter += 1\ncounter\n```\n";
    let compiled = compiled(source);
    assert_eq!(
        compiled.document_outputs().len(),
        1,
        "a hidden fence executes without a presentation output"
    );
    compiled_turns(
        compiled,
        source,
        &[1.0, 2.0],
        mech_engine::SourceDocumentOutputKind::Program,
    );
}

#[test]
fn colonless_named_fences_execute_and_share_state_with_colon_spelling() {
    for info in ["mechworker", "mecworker", "🤖worker", "mechmechmec🤖worker"] {
        let source = format!(
            "~counter := 100\ncounter\n\n```{info}\n~counter := 0\ncounter += 1\ncounter\n```\n\n```mech:worker\ncounter += 2\ncounter\n```\n"
        );
        turns(&source, &[100.0, 100.0]);
        let program = CanonicalSourceFrontend
            .compile_named_document_scope(&document(&source), "worker")
            .unwrap();
        compiled_turns(
            program,
            &source,
            &[3.0, 6.0],
            mech_engine::SourceDocumentOutputKind::Program,
        );
    }
}

#[test]
fn mika_bodies_execute_independently_of_parent_sibling_and_nested_state() {
    let source = "~counter := 100\ncounter += 10\ncounter\n\n~∘~⸢~counter := 0\ncounter += 1\ncounter\n\n╭◉╮⸢~counter := 20\ncounter += 2\ncounter\n⸥\n⸥\n\n~∘~⸢~counter := 40\ncounter += 4\ncounter\n⸥\n";
    let document = document(source);
    compiled_turns(
        CanonicalSourceFrontend.compile_document(&document).unwrap(),
        source,
        &[110.0, 120.0],
        mech_engine::SourceDocumentOutputKind::Program,
    );
    let scopes = document.mika_scopes();
    assert_eq!(scopes.len(), 3);
    for (scope, expected) in scopes.iter().zip([[1.0, 2.0], [22.0, 24.0], [44.0, 48.0]]) {
        let program = CanonicalSourceFrontend
            .compile_mika_section(&scope.section)
            .unwrap();
        compiled_turns(
            program,
            source,
            &expected,
            mech_engine::SourceDocumentOutputKind::Program,
        );
    }
}

#[test]
fn mika_named_fences_share_only_their_local_owner_and_keep_output_options() {
    let source = "```mech:worker\n~counter := 100\ncounter += 10\ncounter\n```\n\n~∘~⸢```mechworker{output: false}\n~counter := 0\ncounter += 1\ncounter\n```\n\n```mech:worker\ncounter += 2\ncounter\n```\n⸥\n";
    let document = document(source);
    let root = CanonicalSourceFrontend
        .compile_named_document_scope(&document, "worker")
        .unwrap();
    compiled_turns(
        root,
        source,
        &[110.0, 120.0],
        mech_engine::SourceDocumentOutputKind::Program,
    );
    let scopes = document.mika_scopes();
    assert_eq!(scopes.len(), 1);
    let local = CanonicalSourceFrontend
        .compile_named_mika_scope(&scopes[0].section, "worker")
        .unwrap();
    assert_eq!(local.document_outputs().len(), 2);
    compiled_turns(
        local,
        source,
        &[3.0, 6.0],
        mech_engine::SourceDocumentOutputKind::Program,
    );
}

#[test]
fn finalized_streams_execute_configured_root_and_normalized_named_scopes() {
    use mech_syntax::document::{DocumentStream, StreamProgress};
    for scope in ["", "worker"] {
        let source = format!(
            "```mech{scope}{{output: false, color: red}}\n~counter := 0\ncounter += 1\ncounter\n```\n"
        );
        let mut stream = DocumentStream::new(DocumentId(826), ParseConfig::default());
        for ch in source.chars() {
            let mut progress = stream.append(&ch.to_string(), 17).unwrap().progress;
            for _ in 0..100_000 {
                if progress != StreamProgress::NeedsProcessing {
                    break;
                }
                progress = stream.advance(17).progress;
            }
            assert_eq!(progress, StreamProgress::NeedInput);
        }
        let mut progress = stream.finish(17).progress;
        for _ in 0..100_000 {
            if progress != StreamProgress::NeedsProcessing {
                break;
            }
            progress = stream.advance(17).progress;
        }
        assert_eq!(progress, StreamProgress::Finished);
        let snapshot = stream.materialize().unwrap();
        assert!(snapshot.is_strictly_clean());
        let document = DocumentSyntax::cast(snapshot.syntax()).unwrap();
        let program = if scope.is_empty() {
            CanonicalSourceFrontend.compile_document(&document)
        } else {
            CanonicalSourceFrontend.compile_named_document_scope(&document, scope)
        }
        .unwrap();
        assert_eq!(program.document_outputs().len(), 1);
        compiled_turns(
            program,
            &source,
            &[1.0, 2.0],
            mech_engine::SourceDocumentOutputKind::Program,
        );
    }
}

fn streamed_document(source: &str) -> DocumentSyntax {
    use mech_syntax::document::{DocumentStream, StreamProgress};
    let mut stream = DocumentStream::new(DocumentId(826), ParseConfig::default());
    for ch in source.chars() {
        let mut progress = stream.append(&ch.to_string(), 19).unwrap().progress;
        while progress == StreamProgress::NeedsProcessing {
            progress = stream.advance(19).progress;
        }
        assert_eq!(progress, StreamProgress::NeedInput);
    }
    let mut progress = stream.finish(19).progress;
    while progress == StreamProgress::NeedsProcessing {
        progress = stream.advance(19).progress;
    }
    assert_eq!(progress, StreamProgress::Finished);
    let snapshot = stream.materialize().unwrap();
    assert!(snapshot.is_strictly_clean());
    DocumentSyntax::cast(snapshot.syntax()).unwrap()
}

#[test]
fn finalized_streams_mika_bodies_execute_independently_of_parent_sibling_and_nested_state() {
    let source = "~counter := 100\ncounter += 10\ncounter\n\n~∘~⸢~counter := 0\ncounter += 1\ncounter\n\n╭◉╮⸢~counter := 20\ncounter += 2\ncounter\n⸥\n⸥\n\n~∘~⸢~counter := 40\ncounter += 4\ncounter\n⸥\n";
    let document = streamed_document(source);
    compiled_turns(
        CanonicalSourceFrontend.compile_document(&document).unwrap(),
        source,
        &[110.0, 120.0],
        mech_engine::SourceDocumentOutputKind::Program,
    );
    let scopes = document.mika_scopes();
    assert_eq!(scopes.len(), 3);
    for (scope, expected) in scopes.iter().zip([[1.0, 2.0], [22.0, 24.0], [44.0, 48.0]]) {
        let program = CanonicalSourceFrontend
            .compile_mika_section(&scope.section)
            .unwrap();
        compiled_turns(
            program,
            source,
            &expected,
            mech_engine::SourceDocumentOutputKind::Program,
        );
    }
}

#[test]
fn finalized_streams_mika_named_fences_share_only_their_local_owner_and_keep_output_options() {
    let source = "```mech:worker\n~counter := 100\ncounter += 10\ncounter\n```\n\n~∘~⸢```mechworker{output: false}\n~counter := 0\ncounter += 1\ncounter\n```\n\n```mech:worker\ncounter += 2\ncounter\n```\n⸥\n";
    let document = streamed_document(source);
    let root = CanonicalSourceFrontend
        .compile_named_document_scope(&document, "worker")
        .unwrap();
    compiled_turns(
        root,
        source,
        &[110.0, 120.0],
        mech_engine::SourceDocumentOutputKind::Program,
    );
    let scopes = document.mika_scopes();
    assert_eq!(scopes.len(), 1);
    let local = CanonicalSourceFrontend
        .compile_named_mika_scope(&scopes[0].section, "worker")
        .unwrap();
    assert_eq!(local.document_outputs().len(), 2);
    compiled_turns(
        local,
        source,
        &[3.0, 6.0],
        mech_engine::SourceDocumentOutputKind::Program,
    );
}

#[test]
fn repeated_matrix_compound_selectors_accumulate_in_occurrence_order() {
    for (source, expected) in [
        (
            "~a := [10 20; 30 40]\na[[1 1],:] += [1 2; 3 4]\na[1,1]\n",
            vec![14.0, 18.0],
        ),
        (
            "~a := [10 20; 30 40]\na[:,[1 1]] += [1 2; 3 4]\na[2,1]\n",
            vec![37.0, 44.0],
        ),
        (
            "~a := [10 20; 30 40]\na[[1 1],[2 2]] += [1 2; 3 4]\na[1,2]\n",
            vec![30.0, 40.0],
        ),
        (
            "~a := [10 20; 30 40]\na[[1 1]] += [1; 3]\na[1,1]\n",
            vec![14.0, 18.0],
        ),
        (
            "~a := [10 20; 30 40]\na[[1 1],:] += 2\na[1,2]\n",
            vec![24.0, 28.0],
        ),
        (
            "~a := [60 60; 30 40]\na[[1 1],:] /= [2 2; 3 3]\na[1,1]\n",
            vec![10.0],
        ),
        (
            "~a := [10 20; 30 40]\na[[1 1],:] *= [2 2; 3 3]\na[1,1]\n",
            vec![60.0, 360.0],
        ),
        (
            "~a := [10 20; 30 40]\na[[1 1],:] -= [1 2; 3 4]\na[1,1]\n",
            vec![6.0, 2.0],
        ),
        (
            "~a := [2 2; 3 4]\na[[1 1],:] ^= [2 2; 3 3]\na[1,1]\n",
            vec![64.0],
        ),
    ] {
        turns(source, &expected);
    }
}

#[test]
fn coordinate_pair_selectors_preserve_relative_axes_and_repeated_updates() {
    turns(
        "~a := [0 1; 2 0]\npairs := [(1,1) (1,1) (-1,-1)]\na[pairs] += [1 2 7]\npicked := a[[(1,1) (-1,-1)]]\npicked[1] + picked[2]\n",
        &[10.0, 20.0],
    );
}

#[test]
fn repeated_compound_selections_preserve_exact_numeric_kinds() {
    for kind in ["i32", "u32", "f32"] {
        for selection in ["[1 1],:", ":,[1 1]", "[1 1],[2 2]", "[1 1]"] {
            let source = format!(
                "~a := [10<{kind}> 20<{kind}>; 30<{kind}> 40<{kind}>]\na[{selection}] += 2<{kind}>\ntotal := a[1,1] + a[1,2] + a[2,1] + a[2,2]\nanswer := total<f64>\nanswer\n"
            );
            let increment = if selection == "[1 1]" { 4.0 } else { 8.0 };
            turns(&source, &[100.0 + increment, 100.0 + 2.0 * increment]);
        }
    }
}

#[test]
fn repeated_compound_overflow_rejects_without_publishing_and_valid_retry_succeeds() {
    use mech_core::ResidentKernelError;
    use mech_core::snapshot::{SnapshotValidationContext, ValueDataDraft, ValueDraft};
    use mech_engine::resident::{CapturedValueInput, ResidentExecutionError};
    let source = "changes := signal<[i8]:2,2>\n~a := [120<i8> 0<i8>; 0<i8> 0<i8>]\na[[1 1],:] += changes\nselected := a[1,1]\nanswer := selected<f64>\nanswer\n";
    let artifact = compiled(source).compile_artifact().unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let mut instance = activate(
            ReactiveInstanceId::new(0x589, 0),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        let before = instance.published_state_hash();
        for (deltas, expected) in [([1i8, 0, 20, 0], None), ([1, 0, 2, 0], Some(123.0))] {
            let value = ValueDraft {
                schema: artifact.inputs()[0].schema,
                shape_values: Box::new([]),
                data: ValueDataDraft::Matrix(deltas.into_iter().map(ValueDataDraft::I8).collect()),
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap();
            let input = CapturedValueInput {
                slot: instance.plan.inputs[0].slot,
                value: &value,
            };
            let result = instance
                .prepare_turn_values(&[input])
                .and_then(|prepared| prepared.publish());
            if let Some(expected) = expected {
                result.unwrap();
                let value = instance.copied_output(0).unwrap();
                assert!(matches!(value.data(), ValueData::F64(bits) if bits.to_f64() == expected));
            } else {
                assert!(
                    matches!(
                        result,
                        Err(ResidentExecutionError::Kernel {
                            error: ResidentKernelError::Arithmetic,
                            ..
                        })
                    ),
                    "{result:?}"
                );
                assert_eq!(instance.published_state_hash(), before);
                assert_eq!(instance.published_epoch(), mech_core::InstanceEpoch::ZERO);
            }
        }
    }
}

/// Each failure is checked on both direct and decoded artifacts. Even if
/// a later occurrence could produce a whole value, the first fractional
/// store must abort before that occurrence can use a truncated value.
fn failed_arithmetic_turn(source: &str, successful_turns: usize) {
    let artifact = compiled(source).compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x59c, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap_or_else(|err| panic!("{source}: {err:?}"));
        for _ in 0..successful_turns {
            instance.turn(&[]).unwrap();
        }
        let before = instance.published_state_hash();
        for _ in 0..2 {
            let err = instance.turn(&[]).expect_err("invalid store or division");
            assert!(
                matches!(
                    err,
                    mech_engine::resident::ResidentExecutionError::Kernel {
                        error: mech_core::ResidentKernelError::Arithmetic,
                        ..
                    }
                ),
                "{source}: {err:?}"
            );
            assert_eq!(instance.published_state_hash(), before, "{source}");
        }
    }
}

#[test]
fn fractional_promotion_checks_every_selected_occurrence() {
    for (start, op, rhs) in [
        (-1, "+=", "0.5"),
        (2, "*=", "1.5"),
        (60, "/=", "2.5"),
        (10, "-=", "2.5"),
    ] {
        let source = format!(
            "~a := [{start}<i32> 20<i32>; 30<i32> 40<i32>]\na[[1 1],:] {op} {rhs}<f64>\na\n"
        );
        failed_arithmetic_turn(&source, 0);
    }
    for (selection, rhs) in [
        ("a[[1 2],:]", "[1.5 2.5 3.5]"),
        ("a[:,[1 2 3]]", "[1.5;2.5]"),
        ("a[[1 1],:][:,[1 2 3]]", "[1.5;2.5]"),
        ("a[[1 1],:][:,[1 2 3]]", "[1.5 2.5 3.5]"),
        ("a[[true;false],:]", "[1.5 2.5 3.5;10.5 20.5 30.5]"),
        ("a[[2 1],:][[true;false],:]", "[1.5 2.5 3.5;10.5 20.5 30.5]"),
    ] {
        failed_arithmetic_turn(
            &format!(
                "~a := [10<i32> 20<i32> 30<i32>;40<i32> 50<i32> 60<i32>]\n{selection} += {rhs}\na\n"
            ),
            0,
        );
    }
}

#[test]
fn fractional_literal_cannot_fit_an_integer_peer() {
    let source = "~a := -1<i32>\na += 0.5\na\n";
    let err = CanonicalSourceFrontend
        .compile_document(&document(source))
        .err()
        .expect("fractional integer update");
    assert_eq!(
        err.code, "source-semantics/non-numeric-arithmetic-kind",
        "{source}: {err}"
    );
    assert!(
        err.message
            .contains("fractional result cannot be stored as i32"),
        "{source}: {err}"
    );

    for selection in [
        "a[[1 1],:]",
        "a[[1 1],:][:,1]",
        "a[[false true;false false]]",
    ] {
        let source = format!("~a := [10<i32> 20<i32>; 30<i32> 40<i32>]\n{selection} += 2.5\na\n");
        let err = CanonicalSourceFrontend
            .compile_document(&document(&source))
            .err()
            .expect("invalid numeric literal");
        assert_eq!(
            err.code, "source-semantics/invalid-number-literal",
            "{source}: {err}"
        );
        assert!(err.message.contains("2.5"), "{source}: {err}");
    }
}

#[test]
fn live_zero_divisor_cannot_publish_infinity() {
    for initial in ["~a := [-0.0 0.0]", "~a := [0.0 0.0]"] {
        failed_arithmetic_turn(&format!("{initial}\na[1] += 0.0\n1 / a[1]\n"), 0);
    }
}

#[test]
fn selected_compound_assignment_preserves_arithmetic_before_destination_conversion() {
    // Converting the multiplier first would reject it. The actual product
    // is an exact integer and must be stored successfully.
    for (target, source) in [("a", "~a := -2<i32>"), ("a[[1]]", "~a := [-2<i32>]")] {
        let result = if target == "a" { "a" } else { "a[1]" };
        turns(
            &format!(
                "{source}\n{target} *= 0.5<f64>\nselected := {result}\nanswer := selected<f64>\nanswer\n"
            ),
            &[-1.0],
        );
    }
}

fn retained_root(identity: usize, source: &str) -> mech_engine::CanonicalOrderedDocument {
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0x700 + identity as u64), Revision(1), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(
        parsed.diagnostics.is_empty(),
        "{source}: {:?}",
        parsed.diagnostics
    );
    mech_engine::CanonicalOrderedDocument {
        document: DocumentSyntax::cast(parsed.syntax()).unwrap(),
        identity,
        publish_result: true,
        nominal_origin: None,
        nominal_package_id: None,
        input_schemas: Default::default(),
        resource_writes: Default::default(),
        imports: Default::default(),
        resolved_modules: Default::default(),
    }
}

fn retained_program(
    roots: &[mech_engine::CanonicalOrderedDocument],
) -> Result<CanonicalSourceProgram, mech_engine::SourceSemanticError> {
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    CanonicalSourceFrontend.compile_ordered_documents_with_catalog(
        roots,
        std::sync::Arc::new(catalog.build().unwrap()),
    )
}

#[test]
fn ordered_documents_use_the_same_integer_and_callback_decisions_as_standalone() {
    for source in [
        "n<u32> := 5\nanswer := n / 2\nanswer<f64>\n",
        "half(n<u32>) => <u32> := n / 2.\napply(f<(u32) => u32>, v<u32>) => <u32> := f(v).\nanswer := apply(half, 5)\nanswer<f64>\n",
    ] {
        let root = retained_root(7, source);
        for program in [compiled(source), retained_program(&[root]).unwrap()] {
            compiled_turns(
                program,
                source,
                &[2.0, 2.0],
                mech_engine::SourceDocumentOutputKind::Program,
            );
        }
    }
}

#[test]
fn ordered_hidden_exports_reuse_checked_bodies_and_live_edges_in_their_defining_scope() {
    use mech_engine::CanonicalOrderedImport::RootExport;
    let mut owner = retained_root(
        42,
        "~count := 0\ncount += 1\nfactor := 10\nscale(x<f64>) => <f64> := x * factor.\n<+ count\n<+ scale\n",
    );
    owner.publish_result = false;
    let mut bridge = retained_root(9, "<+ current\n<+ times\n");
    bridge.publish_result = false;
    for (local, name) in [("current", "count"), ("times", "scale")] {
        bridge.imports.insert(
            local.into(),
            RootExport {
                root: 42,
                name: name.into(),
            },
        );
    }
    let mut main = retained_root(
        17,
        "factor := 3\nanswer := times(current) + factor\nanswer\n",
    );
    for name in ["current", "times"] {
        main.imports.insert(
            name.into(),
            RootExport {
                root: 9,
                name: name.into(),
            },
        );
    }
    let program = retained_program(&[owner, bridge, main]).unwrap();
    assert_eq!(program.program().states.len(), 1);
    assert_eq!(program.program().outputs.len(), 1);
    compiled_turns(
        program,
        "ordered re-export",
        &[13.0, 23.0, 33.0],
        mech_engine::SourceDocumentOutputKind::Program,
    );
}

#[test]
fn ordered_documents_reject_a_missing_or_forged_export_at_the_importing_root() {
    use mech_engine::CanonicalOrderedImport::RootExport;
    for root in [1, 22] {
        let mut consumer = retained_root(2, "unavailable\n");
        consumer.imports.insert(
            "unavailable".into(),
            RootExport {
                root,
                name: "private".into(),
            },
        );
        let error = retained_program(&[retained_root(1, "private := 4\nprivate\n"), consumer])
            .err()
            .unwrap();
        assert_eq!(error.anchor.document, DocumentId(0x702));
        assert!(
            error.message.contains("no preceding export private"),
            "{error:?}"
        );
    }
}

#[test]
fn ordered_results_preserve_the_same_quantity_identity_as_a_single_root_after_decode() {
    let source = "a<m_f64> := 1\nb<m_f64> := 2\ndistance := a + b\ndistance\n";
    let direct = compiled(source).compile_artifact().unwrap();
    let expected = direct.slot_unit_key(direct.outputs()[0].source).unwrap();
    let graph = retained_program(&[retained_root(11, source)]).unwrap();
    let artifact = graph.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    for product in [&artifact, &decoded] {
        assert_eq!(product.outputs()[0].name, "distance");
        assert_eq!(
            product.slot_unit_key(product.outputs()[0].source),
            Some(expected)
        );
    }
}

#[test]
fn ordered_imported_values_are_bound_to_their_own_root_even_with_the_same_local_name() {
    let make = |id, source: &str, constant: &str| {
        let template = compiled(constant);
        let mech_engine::SourceValue::Constant(key) = template.program().outputs[0].source else {
            panic!("expected constant")
        };
        let mut root = retained_root(id, source);
        let value = template.constants().get(key).unwrap().clone();
        root.imports.insert(
            "amount".into(),
            mech_engine::CanonicalOrderedImport::Value(value),
        );
        root
    };
    let left = make(31, "x := amount + 2\nx\n", "10\n");
    let right = make(12, "y := amount + x\ny\n", "30\n");
    let result = retained_program(&[left, right]).unwrap();
    assert_eq!(result.program().outputs[0].name, "y");
    compiled_turns(
        result,
        "ordered constants",
        &[42.0, 42.0],
        mech_engine::SourceDocumentOutputKind::Program,
    );
}

#[test]
fn ordered_input_drafts_preserve_the_host_dimension_bounds_across_roots() {
    use mech_core::{
        DimensionExpr, DimensionLifetime, DimensionParameterDeclaration, DimensionParameterId,
        DimensionParameterOrigin, FloatWidth, SchemaDraft,
    };
    use mech_engine::CanonicalOrderedDocument;
    let axis = DimensionParameterId::new(0);
    let make = |id, maximum| {
        let root = retained_root(id, "samples\n");
        let schema = SchemaDraft {
            dimension_parameters: vec![DimensionParameterDeclaration {
                id: axis,
                origin: DimensionParameterOrigin::Explicit,
                lifetime: DimensionLifetime::Turn,
                lower_bound: DimensionExpr::Constant(0),
                upper_bound: Some(DimensionExpr::Constant(maximum)),
            }]
            .into_boxed_slice(),
            body: SchemaBody::Matrix {
                element: Box::new(SchemaBody::FloatingPoint(FloatWidth::W64)),
                dimensions: Box::new([DimensionExpr::Constant(1), DimensionExpr::Parameter(axis)]),
            },
        };
        CanonicalOrderedDocument {
            input_schemas: [("samples".into(), schema)].into(),
            identity: id,
            document: root.document,
            nominal_origin: None,
            nominal_package_id: None,
            publish_result: true,
            imports: Default::default(),
            resource_writes: Default::default(),
            resolved_modules: Default::default(),
        }
    };
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let graph = CanonicalSourceFrontend
        .compile_ordered_documents_with_catalog_schema_drafts(
            &[make(31, 2), make(12, 6)],
            std::sync::Arc::new(catalog.build().unwrap()),
        )
        .unwrap();
    assert_eq!(graph.program().inputs.len(), 2);
    for (index, (id, bound)) in [(31, 2), (12, 6)].into_iter().enumerate() {
        let input = &graph.program().inputs[index];
        assert_eq!(input.name, format!("root:{id}/samples"));
        let schema = graph.schemas().get(input.schema).unwrap();
        assert_eq!(
            schema.dimension_parameters()[0].upper_bound(),
            Some(&DimensionExpr::Constant(bound))
        );
        assert_eq!(
            graph.program().outputs[1 - index].name,
            format!("root:{id}:result")
        );
        assert_eq!(graph.program().outputs[1 - index].schema, input.schema);
    }
    let artifact = graph.compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
}

#[test]
fn ordered_providers_keep_each_roots_own_observation_and_write_grant() {
    use mech_core::{
        ApplicationRequirement, ExecutionResourceRequest, IntegerWidth, ResourceDelivery,
        ResourceIntent,
    };
    let make = |id| {
        let mut root = retained_root(
            id,
            "@read := test-resource://unit/frame{:read(sample<u64>)}\n@read/sample\n@out/line <- \"value\"\n",
        );
        root.input_schemas.insert(
            "@read/sample".into(),
            SchemaBody::UnsignedInteger(IntegerWidth::W64),
        );
        root.resource_writes.insert(
            "@out/line".into(),
            ExecutionResourceRequest {
                base_uri: format!("test://destination{id}"),
                path: "line".into(),
                context_name: format!("destination{id}"),
                operation: "send".into(),
                intent: ResourceIntent::Send,
                delivery: ResourceDelivery::Snapshot,
            },
        );
        root
    };
    let first = make(4);
    let mut second = make(1);
    let graph = retained_program(&[first.clone(), second.clone()]).unwrap();
    assert_eq!(
        graph
            .program()
            .inputs
            .iter()
            .map(|input| input.name.as_str())
            .collect::<Vec<_>>(),
        ["root:4/@read/sample", "root:1/@read/sample"]
    );
    for root in [&first, &second] {
        let target = ApplicationRequirement::Resource(root.resource_writes["@out/line"].clone());
        assert!(
            graph
                .program()
                .requirements
                .iter()
                .any(|(_, r)| r == &target)
        );
    }
    second.resource_writes.clear();
    let error = retained_program(&[first, second])
        .err()
        .expect("a previous grant must not carry to this root");
    assert_eq!(error.anchor.document, DocumentId(0x701));
}

#[test]
fn ordered_snapshot_cannot_impersonate_a_later_definition_with_the_same_name() {
    use mech_engine::{CanonicalOrderedImport, SourceValue};
    let template = compiled("10\n");
    let SourceValue::Constant(key) = template.program().outputs[0].source else {
        panic!("expected constant")
    };
    let mut original = retained_root(31, "<+ amount\namount\n");
    original.imports.insert(
        "amount".into(),
        CanonicalOrderedImport::Value(template.constants().get(key).unwrap().clone()),
    );
    let mut consumer = retained_root(30, "amount + 1\n");
    consumer.imports.insert(
        "amount".into(),
        CanonicalOrderedImport::RootExport {
            root: 31,
            name: "amount".into(),
        },
    );
    let valid = retained_program(&[original.clone(), consumer.clone()]).unwrap();
    compiled_turns(
        valid,
        "ordered snapshot",
        &[11.0, 11.0],
        mech_engine::SourceDocumentOutputKind::Program,
    );
    let shadow = retained_root(32, "amount := 20\namount\n");
    let error = retained_program(&[original, shadow, consumer])
        .err()
        .expect("the import conflicts with a distinct declaration");
    assert!(error.message.contains("amount"), "{error:?}");
}

#[test]
fn isolated_scopes_preserve_the_owners_and_checked_units_of_their_results() {
    let source = "a<m_f64> := 1\nb<m_f64> := 2\ndistance := a + b\ndistance\n";
    let direct = compiled(source).compile_artifact().unwrap();
    let expected = direct.slot_unit_key(direct.outputs()[0].source).unwrap();
    let doc = document(&format!(
        "a := 20\n\n```mech:worker\n{source}```\n\n~∘~⸢{source}\n\n```mech:worker\n{source}```\n⸥\n"
    ));
    let scopes = doc.mika_scopes();
    let section = &scopes[0].section;
    for (graph, owner) in [
        (
            CanonicalSourceFrontend
                .compile_named_document_scope(&doc, "worker")
                .unwrap(),
            doc.scope_id(),
        ),
        (
            CanonicalSourceFrontend
                .compile_mika_section(section)
                .unwrap(),
            section.scope_id(),
        ),
        (
            CanonicalSourceFrontend
                .compile_named_mika_scope(section, "worker")
                .unwrap(),
            section.scope_id(),
        ),
    ] {
        assert_eq!(graph.document_owner(), Some(owner));
        let artifact = graph.compile_artifact().unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for product in [&artifact, &decoded] {
            assert_eq!(
                product.slot_unit_key(product.outputs()[0].source),
                Some(expected)
            );
        }
    }
}

fn mixed_sections(
    source: &str,
    names: &[&str],
) -> Result<mech_engine::CanonicalMixedSourcePrograms, mech_engine::SourceSemanticError> {
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    CanonicalSourceFrontend.compile_mixed_document_with_planning_contract(
        &document(source),
        std::sync::Arc::new(catalog.build().unwrap()),
        Default::default(),
        Default::default(),
        &Default::default(),
        &names.iter().map(|name| name.to_string()).collect(),
        &Default::default(),
    )
}

#[test]
fn mixed_sections_preserve_independent_checked_quantity_results_after_decode() {
    let body = "a<m_f64> := 1\nb<m_f64> := 2\ndistance := a + b\ndistance\n";
    let source = format!("{body}\ncalculation @compute\n-------------------\n{body}");
    let single = compiled(body).compile_artifact().unwrap();
    let expected = single.slot_unit_key(single.outputs()[0].source).unwrap();
    let graphs = mixed_sections(&source, &[]).unwrap();
    assert!(graphs.compute_initializers.program().outputs.is_empty());
    for graph in [graphs.compute, graphs.coordinator] {
        assert_eq!(graph.document_owner(), Some(document(&source).scope_id()));
        let artifact = graph.compile_artifact().unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for product in [&artifact, &decoded] {
            assert_eq!(
                product.slot_unit_key(product.outputs()[0].source),
                Some(expected)
            );
        }
    }
}

#[test]
fn mixed_sections_distinguish_a_lexical_result_from_the_program_result() {
    let source = "left := 1\nleft\n\ncalculation @compute\n-------------------\nresult := 7\nother := 3\nother\n";
    let graphs = mixed_sections(source, &["result"]).unwrap();
    let outputs = &graphs.compute.program().outputs;
    assert_eq!(outputs.len(), 2);
    assert_eq!(outputs[0].name, "result");
    assert_eq!(outputs[1].interactive_symbol.as_deref(), Some("result"));
    assert_ne!(outputs[0].source, outputs[1].source);
    let implicit = mixed_sections(&source.replace("result := 7\n", ""), &["result"]).unwrap();
    assert_eq!(implicit.compute.program().outputs.len(), 1);
    let missing = mixed_sections(source, &["left"])
        .err()
        .expect("coordinator values stay local");
    assert_eq!(missing.code, "source-semantics/unknown-published-binding");
}

#[test]
fn ordered_retained_roots_link_live_exports_and_preserve_caller_output_order() {
    use mech_engine::{CanonicalOrderedDocument, CanonicalOrderedImport};
    use std::collections::{BTreeMap, BTreeSet};
    let root = |identity, source: &str| {
        let parsed = parse_canonical_document(
            TextSnapshot::new(DocumentId(0x590 + identity as u64), Revision(1), source).unwrap(),
            ParseConfig::default(),
        );
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        CanonicalOrderedDocument {
            identity,
            publish_result: true,
            document: DocumentSyntax::cast(parsed.syntax()).unwrap(),
            nominal_origin: None,
            nominal_package_id: None,
            input_schemas: BTreeMap::new(),
            resource_writes: BTreeMap::new(),
            imports: BTreeMap::new(),
            resolved_modules: BTreeSet::new(),
        }
    };
    let dependency = root(1, "~counter := 0\ncounter += 1\n<+ counter\ncounter\n");
    let mut main = root(0, "answer := dep/counter + 1\nanswer\n");
    main.imports.insert(
        "dep/counter".to_owned(),
        CanonicalOrderedImport::RootExport {
            root: 1,
            name: "counter".to_owned(),
        },
    );
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = std::sync::Arc::new(catalog.build().unwrap());
    let program = CanonicalSourceFrontend
        .compile_ordered_documents_with_catalog(
            &[dependency, main],
            std::sync::Arc::clone(&catalog),
        )
        .unwrap();
    let mut first_hidden = root(2, "value := 1\n<+ value\nvalue\n");
    first_hidden.publish_result = false;
    let mut second_hidden = root(2, "value := 2\n<+ value\nvalue\n");
    second_hidden.publish_result = false;
    let error = CanonicalSourceFrontend
        .compile_ordered_documents_with_catalog(&[first_hidden, second_hidden], catalog)
        .err()
        .unwrap();
    assert!(error.message.contains("ordered root identity is repeated"));
    assert_eq!(
        program
            .program()
            .outputs
            .iter()
            .map(|output| output.name.as_str())
            .collect::<Vec<_>>(),
        ["answer", "counter"]
    );
    assert_eq!(program.program().states.len(), 1);
    assert!(
        program
            .source_map()
            .nodes
            .iter()
            .any(|anchor| anchor.anchor.document == DocumentId(0x590))
    );
    assert!(
        program
            .source_map()
            .nodes
            .iter()
            .any(|anchor| anchor.anchor.document == DocumentId(0x591))
    );
    compiled_turns(
        program,
        "ordered live roots",
        &[2.0, 3.0, 4.0],
        mech_engine::SourceDocumentOutputKind::Program,
    );
}

#[test]
fn ordered_root_registers_declared_fsm_before_its_invocation() {
    use mech_engine::CanonicalOrderedDocument;
    use std::collections::{BTreeMap, BTreeSet};

    let source = "#Deferred() => <u64>\n  | :Start\n  | :Done(value<u64>).\n#Deferred() -> :Start\n  :Start ~> :Done(42u64)\n  :Done(value) => value.\n#Deferred()\n";
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0x591), Revision(1), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let root = CanonicalOrderedDocument {
        identity: 0,
        publish_result: true,
        document: DocumentSyntax::cast(parsed.syntax()).unwrap(),
        nominal_origin: None,
        nominal_package_id: None,
        input_schemas: BTreeMap::new(),
        resource_writes: BTreeMap::new(),
        imports: BTreeMap::new(),
        resolved_modules: BTreeSet::new(),
    };
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let program = CanonicalSourceFrontend
        .compile_ordered_documents_with_catalog(
            &[root],
            std::sync::Arc::new(catalog.build().unwrap()),
        )
        .unwrap();
    let artifact = program.compile_artifact().unwrap();
    assert!(artifact.nodes().iter().any(|node| matches!(
        &node.body,
        mech_engine::ExecutableNodeBody::Match(control) if control.arms.iter().any(|arm| {
            arm.body.operations.iter().any(|operation| {
                matches!(operation.body, mech_engine::ControlOperationBody::Suspend)
            })
        })
    )));
}

#[test]
fn ordered_roots_namespace_same_named_fsm_state_schemas() {
    use mech_engine::CanonicalOrderedDocument;
    use std::collections::{BTreeMap, BTreeSet};

    let root = |identity, source: &str| {
        let parsed = parse_canonical_document(
            TextSnapshot::new(DocumentId(0x598 + identity as u64), Revision(1), source).unwrap(),
            ParseConfig::default(),
        );
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        CanonicalOrderedDocument {
            identity,
            publish_result: true,
            document: DocumentSyntax::cast(parsed.syntax()).unwrap(),
            nominal_origin: None,
            nominal_package_id: None,
            input_schemas: BTreeMap::new(),
            resource_writes: BTreeMap::new(),
            imports: BTreeMap::new(),
            resolved_modules: BTreeSet::new(),
        }
    };
    let first = root(
        1,
        "#Machine() => <u64>\n  | :First\n  | :Done.\n#Machine() -> :First\n  :First -> :Done\n  :Done => 1u64.\n#Machine()\n",
    );
    let second = root(
        2,
        "#Machine() => <u64>\n  | :Second(value<u64>)\n  | :Done(value<u64>).\n#Machine() -> :Second(2u64)\n  :Second(value) -> :Done(value)\n  :Done(value) => value.\n#Machine()\n",
    );
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    CanonicalSourceFrontend
        .compile_ordered_documents_with_catalog(
            &[first, second],
            std::sync::Arc::new(catalog.build().unwrap()),
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
}

#[test]
fn ordered_root_imports_preserve_activation_state_ownership() {
    use mech_engine::{CanonicalOrderedDocument, CanonicalOrderedImport};
    use std::collections::{BTreeMap, BTreeSet};

    let root = |identity, source: &str| {
        let parsed = parse_canonical_document(
            TextSnapshot::new(DocumentId(0x596 + identity as u64), Revision(1), source).unwrap(),
            ParseConfig::default(),
        );
        assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
        CanonicalOrderedDocument {
            identity,
            publish_result: true,
            document: DocumentSyntax::cast(parsed.syntax()).unwrap(),
            nominal_origin: None,
            nominal_package_id: None,
            input_schemas: BTreeMap::new(),
            resource_writes: BTreeMap::new(),
            imports: BTreeMap::new(),
            resolved_modules: BTreeSet::new(),
        }
    };
    let owner = root(1, "left := 0\n~x := 0\n~> left { x = x + 1 }\n<+ x\nx\n");
    let mut second = root(2, "right := 0\n~> right { x = x + 10 }\nx\n");
    second.imports.insert(
        "x".to_owned(),
        CanonicalOrderedImport::RootExport {
            root: 1,
            name: "x".to_owned(),
        },
    );
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let error = CanonicalSourceFrontend
        .compile_ordered_documents_with_catalog(
            &[owner, second],
            std::sync::Arc::new(catalog.build().unwrap()),
        )
        .err()
        .expect("an imported mutable state retains its first activation owner");
    assert_eq!(
        error.code,
        "source-semantics/multiple-activation-state-owners"
    );
}

#[test]
fn ordered_roots_reject_same_nominal_path_from_distinct_sources() {
    use mech_engine::CanonicalOrderedDocument;
    use std::collections::{BTreeMap, BTreeSet};
    let origin = CanonicalNominalPath::new(vec!["shared".to_owned(), "events".to_owned()]).unwrap();
    let root = |identity, package_id: &str| {
        let parsed = parse_canonical_document(
            TextSnapshot::new(
                DocumentId(0x5a0 + identity as u64),
                Revision(1),
                "<event> := :idle | :busy\nvalue<event> := :idle\nvalue\n",
            )
            .unwrap(),
            ParseConfig::default(),
        );
        assert!(parsed.diagnostics.is_empty());
        CanonicalOrderedDocument {
            identity,
            publish_result: true,
            document: DocumentSyntax::cast(parsed.syntax()).unwrap(),
            nominal_origin: Some(origin.clone()),
            nominal_package_id: Some(package_id.to_owned()),
            input_schemas: BTreeMap::new(),
            resource_writes: BTreeMap::new(),
            imports: BTreeMap::new(),
            resolved_modules: BTreeSet::new(),
        }
    };
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = std::sync::Arc::new(catalog.build().unwrap());
    for second_package in ["package-one", "package-two"] {
        let error = CanonicalSourceFrontend
            .compile_ordered_documents_with_catalog(
                &[root(1, "package-one"), root(2, second_package)],
                catalog.clone(),
            )
            .err()
            .expect("distinct documents must not share a nominal declaration path");
        assert_eq!(
            error.code,
            "source-semantics/ambiguous-nominal-declaration-v1"
        );
    }
}

#[test]
fn ordered_roots_reject_same_fsm_path_from_distinct_sources() {
    use mech_engine::CanonicalOrderedDocument;
    use std::collections::{BTreeMap, BTreeSet};
    let shared =
        CanonicalNominalPath::new(vec!["shared".to_owned(), "machines".to_owned()]).unwrap();
    let root = |identity, package_id: &str, origin: &CanonicalNominalPath| {
        let source = format!(
            "#Drive() => <f64>\n  | :Done.\n#Drive() -> :Done\n  :Done => 1.0.\nresult{identity} := #Drive()\nresult{identity}\n"
        );
        let parsed = parse_canonical_document(
            TextSnapshot::new(DocumentId(0x5c0 + identity as u64), Revision(1), source).unwrap(),
            ParseConfig::default(),
        );
        assert!(parsed.diagnostics.is_empty());
        CanonicalOrderedDocument {
            identity,
            publish_result: true,
            document: DocumentSyntax::cast(parsed.syntax()).unwrap(),
            nominal_origin: Some(origin.clone()),
            nominal_package_id: Some(package_id.to_owned()),
            input_schemas: BTreeMap::new(),
            resource_writes: BTreeMap::new(),
            imports: BTreeMap::new(),
            resolved_modules: BTreeSet::new(),
        }
    };
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = std::sync::Arc::new(catalog.build().unwrap());
    for second_package in ["package-one", "package-two"] {
        let error = CanonicalSourceFrontend
            .compile_ordered_documents_with_catalog(
                &[
                    root(1, "package-one", &shared),
                    root(2, second_package, &shared),
                ],
                catalog.clone(),
            )
            .err()
            .expect("distinct documents must not share an FSM declaration path");
        assert_eq!(
            error.code,
            "source-semantics/ambiguous-nominal-declaration-v1"
        );
        assert!(error.message.contains("shared/machines/fsm/Drive"));
        assert_eq!(error.anchor.document, DocumentId(0x5c2));
    }

    let independent =
        CanonicalNominalPath::new(vec!["independent".to_owned(), "machines".to_owned()]).unwrap();
    let product = CanonicalSourceFrontend
        .compile_ordered_documents_with_catalog(
            &[
                root(1, "package-one", &shared),
                root(2, "package-one", &independent),
            ],
            catalog,
        )
        .expect("the same FSM name in distinct nominal origins remains independent");
    let artifact = product.compile_artifact().unwrap();
    let declarations = artifact.source_nominal_declarations();
    assert_eq!(declarations.len(), 2);
    let keys = declarations
        .iter()
        .map(
            |declaration| match artifact.schemas().get(declaration.schema).unwrap().body() {
                SchemaBody::Enum { key, .. } => *key,
                _ => panic!("FSM declaration must retain its state enum schema"),
            },
        )
        .collect::<Vec<_>>();
    assert_ne!(keys[0], keys[1]);
}

#[test]
fn ordered_imports_match_enum_arms_from_the_value_schema() {
    use mech_engine::{CanonicalOrderedDocument, CanonicalOrderedImport};
    use std::collections::{BTreeMap, BTreeSet};
    let root = |identity, source: &str| {
        let parsed = parse_canonical_document(
            TextSnapshot::new(DocumentId(0x5b0 + identity as u64), Revision(1), source).unwrap(),
            ParseConfig::default(),
        );
        assert!(
            parsed.diagnostics.is_empty(),
            "{source:?}: {:?}",
            parsed.diagnostics
        );
        CanonicalOrderedDocument {
            identity,
            publish_result: true,
            document: DocumentSyntax::cast(parsed.syntax()).unwrap(),
            nominal_origin: Some(
                CanonicalNominalPath::new(vec!["sample".to_owned(), format!("module{identity}")])
                    .unwrap(),
            ),
            nominal_package_id: Some("sample-package".to_owned()),
            input_schemas: BTreeMap::new(),
            resource_writes: BTreeMap::new(),
            imports: BTreeMap::new(),
            resolved_modules: BTreeSet::new(),
        }
    };
    let dependency = root(
        1,
        "<event> := :idle | :busy\nvalue<event> := :idle\n<+ value\nvalue\n",
    );
    let mut consumer = root(
        2,
        "result := dep/value?\n  | :idle => true\n  | * => false.\nresult\n",
    );
    consumer.imports.insert(
        "dep/value".to_owned(),
        CanonicalOrderedImport::RootExport {
            root: 1,
            name: "value".to_owned(),
        },
    );
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    CanonicalSourceFrontend
        .compile_ordered_documents_with_catalog(
            &[dependency, consumer],
            std::sync::Arc::new(catalog.build().unwrap()),
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
}

#[test]
fn terminal_logical_updates_do_not_require_a_gather_population_at_activation() {
    for target in ["a[mask,:]", "a[:,mask]", "a[mask,mask]", "a[mask]"] {
        let mask = if target == "a[mask]" {
            "[1 2; 3 4] <= n"
        } else {
            "[1; 2] <= n"
        };
        for (operator, expected) in [("=", [10.0, 10.0, 10.0]), ("+=", [11.0, 21.0, 31.0])] {
            let source = format!(
                "~a := [1 2; 3 4]\n~n := 0\nn += 1\nmask := {mask}\n{target} {operator} 10\na[1,1]\n"
            );
            turns(&source, &expected);
        }
    }
}

#[test]
fn promoted_repeated_compound_selectors_accumulate_each_occurrence() {
    turns(
        "~a := [10<i32> 20<i32>; 30<i32> 40<i32>]\na[[1 1],:] += 2.0<f64>\nselected := a[1,1]\nanswer := selected<f64>\nanswer\n",
        &[14.0, 18.0],
    );
}

#[test]
fn nested_repeated_compound_selectors_accumulate_each_occurrence() {
    turns(
        "~a := [10 20; 30 40]\na[[1 1],:][:,1] += 2\na[1,1]\n",
        &[14.0, 18.0],
    );
}

#[test]
fn promoted_repeated_updates_use_canonical_conversion_after_each_operation() {
    for (kind, right) in [
        ("i8", "2.0<f64>"),
        ("i16", "2.0<f64>"),
        ("i32", "2.0<f64>"),
        ("u8", "2.0<f64>"),
        ("u16", "2.0<f64>"),
        ("u32", "2.0<f64>"),
        // The maintained Number contract intentionally has no lossless
        // i64/u64/i128/u128 + f64 promotion. Exercise their integer promotions.
        ("i64", "2<i128>"),
        ("i128", "2<i64>"),
        ("u64", "2<u128>"),
        ("u128", "2<u64>"),
    ] {
        let source = format!(
            "~a := [10<{kind}> 20<{kind}>; 30<{kind}> 40<{kind}>]\na[[1 1],:] += {right}\nselected := a[1,1]\nanswer := selected<f64>\nanswer\n"
        );
        turns(&source, &[14.0, 18.0]);
    }
    for (start, operation, right, expected) in [
        ("-1", "+=", "1.0<f64>", 1.0),
        ("4", "*=", "1.5<f64>", 9.0),
        ("25", "/=", "2.5<f64>", 4.0),
        ("10", "-=", "2.0<f64>", 6.0),
    ] {
        let source = format!(
            "~a := [{start}<i32> {start}<i32>; 30<i32> 40<i32>]\na[[1 1],:] {operation} {right}\nselected := a[1,1]\nanswer := selected<f64>\nanswer\n"
        );
        turns(&source, &[expected]);
    }
}

#[test]
fn nested_compound_updates_keep_row_major_occurrence_order_and_promotions() {
    for (source, expected) in [
        (
            "~a := [10 20; 30 40]\na[[1 1],:][:,1] += [1;3]\na[1,1]\n",
            14.0,
        ),
        (
            "~a := [10 20; 30 40]\na[[1 1],[2 2]][:,:] += [1 2;3 4]\na[1,2]\n",
            30.0,
        ),
        (
            "~a := [60 20; 30 40]\na[[1 1],:][:,1] /= [2;3]\na[1,1]\n",
            10.0,
        ),
        (
            "~a := [10 20; 30 40]\na[[1 1],:][:,1][:] += [1;3]\na[1,1]\n",
            14.0,
        ),
        (
            "~a := [10<i32> 20<i32>; 30<i32> 40<i32>]\na[[1 1],:][:,1] += 2.0<f64>\nselected := a[1,1]\nanswer := selected<f64>\nanswer\n",
            14.0,
        ),
        (
            "~a := [10<i32> 20<i32>; 30<i32> 40<i32>]\na[[1 1],[2 2]][:,:] += [1<i32> 2<i32>;3<i32> 4<i32>]\nselected := a[1,2]\nanswer := selected<f64>\nanswer\n",
            30.0,
        ),
    ] {
        turns(source, &[expected]);
    }
}

#[test]
fn nested_promoted_failure_preserves_state_and_valid_retry_accumulates() {
    use mech_core::snapshot::{SnapshotValidationContext, ValueDataDraft, ValueDraft};
    use mech_engine::resident::CapturedValueInput;
    let source = "divisors := signal<[i16]:2,1>\n~a := [120<i8> 0<i8>;0<i8> 0<i8>]\na[[1 1],:][:,1] /= divisors\nselected := a[1,1]\nanswer := selected<f64>\nanswer\n";
    let artifact = compiled(source).compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x595, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        let before = instance.published_state_hash();
        for (values, succeeds) in [([2i16, 0], false), ([2i16, 3], true)] {
            let value = ValueDraft {
                schema: artifact.inputs()[0].schema,
                shape_values: Box::new([]),
                data: ValueDataDraft::Matrix(values.into_iter().map(ValueDataDraft::I16).collect()),
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap();
            let input = CapturedValueInput {
                slot: instance.plan.inputs[0].slot,
                value: &value,
            };
            let result = instance
                .prepare_turn_values(&[input])
                .and_then(|prepared| prepared.publish());
            if succeeds {
                result.unwrap();
                assert!(
                    matches!(instance.copied_output(0).unwrap().data(), ValueData::F64(v) if v.to_f64() == 20.0)
                );
            } else {
                assert!(
                    matches!(
                        result,
                        Err(mech_engine::resident::ResidentExecutionError::Kernel {
                            error: mech_core::ResidentKernelError::Arithmetic,
                            ..
                        })
                    ),
                    "{result:?}"
                );
                assert_eq!(instance.published_state_hash(), before);
            }
        }
    }
}

#[test]
fn nested_selected_rational_power_keeps_its_integer_exponent_contract() {
    turns(
        "~a := [2<r64> 3<r64>;4<r64> 5<r64>]\na[[1 1],:][1,1] ^= 2<i32>\nselected := a[1,1]\nanswer := selected<f64>\nanswer\n",
        &[4.0, 16.0],
    );
}

#[test]
fn promoted_boolean_masks_preserve_canonical_destination_coordinates() {
    turns(
        "~a := [10<i32> 20<i32>;30<i32>40<i32>]\na[[false true;false false]] += 2.0<f64>\nselected := a[1,2]\nanswer := selected<f64>\nanswer\n",
        &[22.0, 24.0],
    );
}

#[test]
fn promoted_selected_updates_preserve_row_and_column_broadcasts() {
    for (selection, rhs, expected) in [
        (
            "a[[1 2],:]",
            "[1.0 2.0 3.0]",
            [[11, 22, 33, 41, 52, 63], [12, 24, 36, 42, 54, 66]],
        ),
        (
            "a[:,[1 2 3]]",
            "[1.0;2.0]",
            [[11, 21, 31, 42, 52, 62], [12, 22, 32, 44, 54, 64]],
        ),
        (
            "a[[1 1],:][:,[1 2 3]]",
            "[1.0 2.0 3.0]",
            [[12, 24, 36, 40, 50, 60], [14, 28, 42, 40, 50, 60]],
        ),
        (
            "a[[1 1],:][:,[1 2 3]]",
            "[1.0;2.0]",
            [[13, 23, 33, 40, 50, 60], [16, 26, 36, 40, 50, 60]],
        ),
        (
            "a[[1 1],:]",
            "[1<i64> 2<i64> 3<i64>]",
            [[12, 24, 36, 40, 50, 60], [14, 28, 42, 40, 50, 60]],
        ),
        (
            "a[[1 1],:][:,[1 2 3]]",
            "[1<i32>;2<i32>]",
            [[13, 23, 33, 40, 50, 60], [16, 26, 36, 40, 50, 60]],
        ),
    ] {
        let source = format!(
            "~a := [10<i32> 20<i32> 30<i32>;40<i32> 50<i32> 60<i32>]\n{selection} += {rhs}\na\n"
        );
        let artifact = compiled(&source).compile_artifact().unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        for artifact in [
            artifact,
            mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
        ] {
            let mut catalog = FunctionCatalogBuilder::new();
            mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
            let mut instance = activate(
                ReactiveInstanceId::new(0x599, 0),
                &artifact,
                &catalog.build().unwrap(),
                &ActivationFacts::default(),
            )
            .unwrap();
            for expected in expected {
                instance.turn(&[]).unwrap();
                let output = instance.copied_output(0).unwrap();
                let ValueData::Matrix(matrix) = output.data() else {
                    panic!("expected complete matrix: {output:?}")
                };
                let mech_core::snapshot::SequenceView::I32(values) = matrix.elements() else {
                    panic!("expected i32 matrix: {output:?}")
                };
                assert_eq!(
                    values, &expected,
                    "complete source/decoded matrix for {source:?}"
                );
            }
        }
    }
}

#[test]
fn promoted_broadcast_failure_preserves_the_complete_state_before_retry() {
    use mech_core::snapshot::{SnapshotValidationContext, ValueDataDraft, ValueDraft};
    use mech_engine::resident::CapturedValueInput;
    let source = "divisors := signal<[i16]:1,3>\n~a := [120<i8> 120<i8> 120<i8>;60<i8> 60<i8> 60<i8>]\na[[1 1],:][:,[1 2 3]] /= divisors\na\n";
    let artifact = compiled(source).compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x59a, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        let before = instance.published_state_hash();
        for (values, succeeds) in [([2i16, 0, 3], false), ([2i16, 3, 4], true)] {
            let value = ValueDraft {
                schema: artifact.inputs()[0].schema,
                shape_values: Box::new([]),
                data: ValueDataDraft::Matrix(values.into_iter().map(ValueDataDraft::I16).collect()),
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap();
            let input = CapturedValueInput {
                slot: instance.plan.inputs[0].slot,
                value: &value,
            };
            let result = instance
                .prepare_turn_values(&[input])
                .and_then(|prepared| prepared.publish());
            if succeeds {
                result.unwrap();
                let output = instance.copied_output(0).unwrap();
                let ValueData::Matrix(matrix) = output.data() else {
                    panic!("expected complete matrix: {output:?}")
                };
                let mech_core::snapshot::SequenceView::I8(values) = matrix.elements() else {
                    panic!("expected i8 matrix: {output:?}")
                };
                assert_eq!(values, &[30, 13, 7, 60, 60, 60]);
            } else {
                assert!(
                    matches!(
                        result,
                        Err(mech_engine::resident::ResidentExecutionError::Kernel {
                            error: mech_core::ResidentKernelError::Arithmetic,
                            ..
                        })
                    ),
                    "{result:?}"
                );
                assert_eq!(instance.published_state_hash(), before);
            }
        }
    }
}

#[test]
fn review_nested_composite_matrix_field_update() {
    turns(
        "~a := [{value: 1} {value: 4}]\na[1].value += 1\na[1].value + a[2].value\n",
        &[6.0, 7.0],
    );
}

fn matrix_turns(source: &str, expected: &[Vec<f64>]) {
    let artifact = compiled(source).compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x59b, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        for expected in expected {
            instance.turn(&[]).unwrap();
            let output = instance.copied_output(0).unwrap();
            let ValueData::Matrix(matrix) = output.data() else {
                panic!("{output:?}")
            };
            let actual: Vec<f64> = match matrix.elements() {
                mech_core::snapshot::SequenceView::I32(values) => {
                    values.iter().map(|v| f64::from(*v)).collect()
                }
                mech_core::snapshot::SequenceView::F64(values) => {
                    values.iter().map(|v| v.to_f64()).collect()
                }
                _ => panic!("{output:?}"),
            };
            assert_eq!(
                &actual, expected,
                "complete source/decoded output for {source:?}"
            );
        }
    }
}

#[test]
fn turn_mask_broadcast_uses_live_population_and_preserves_complete_matrices() {
    for (selection, columns) in [
        ("a[mask,:]", false),
        ("a[:,mask]", true),
        ("a[mask,[1 2 3]]", false),
        ("a[mask,:][:,[1 2 3]]", false),
    ] {
        let thresholds = if columns { "[1 2 2]" } else { "[1;2]" };
        for (kind, [a, b, c], rejects_store) in [
            ("i32", [1.0, 2.0, 3.0], false),
            ("f64", [1.5, 2.5, 3.5], false),
            ("i32", [1.5, 2.5, 3.5], true),
        ] {
            let (rhs, increments) = if columns {
                (format!("[{a:.1};{b:.1}]"), [a, a, a, b, b, b])
            } else {
                (format!("[{a:.1} {b:.1} {c:.1}]"), [a, b, c, a, b, c])
            };
            let source = format!(
                "~a := [10<{kind}> 20<{kind}> 30<{kind}>;40<{kind}> 50<{kind}> 60<{kind}>]\n~n := -1\nn += 1\nmask := {thresholds} <= n\n{selection} += {rhs}\na\n"
            );
            // The empty selection is a no-op. Only the next turn attempts a store.
            if rejects_store {
                failed_arithmetic_turn(&source, 1);
                continue;
            }
            let initial = vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
            let mut next = initial.clone();
            let mut expected = vec![initial];
            for population in 1..=2 {
                for index in 0..6 {
                    let selected = if columns {
                        index % 3 == 0 || population == 2
                    } else {
                        index < 3 || population == 2
                    };
                    if selected {
                        next[index] += increments[index];
                    }
                }
                expected.push(next.clone());
            }
            matrix_turns(&source, &expected);
        }
    }
}

#[test]
fn logical_selected_updates_route_full_base_rhs_by_destination_position() {
    for (masks, selection, expected) in [
        (
            "rmask := [true;false]",
            "a[rmask,:]",
            vec![11.0, 22.0, 33.0, 40.0, 50.0, 60.0],
        ),
        (
            "cmask := [true false true]",
            "a[:,cmask]",
            vec![11.0, 20.0, 33.0, 50.0, 50.0, 90.0],
        ),
        (
            "rmask := [true;false]\ncmask := [false true true]",
            "a[rmask,cmask]",
            vec![10.0, 22.0, 33.0, 40.0, 50.0, 60.0],
        ),
    ] {
        let source = format!(
            "~a := [10<i32> 20<i32> 30<i32>;40<i32> 50<i32> 60<i32>]\n{masks}\nrhs := [1.0 2.0 3.0;10.0 20.0 30.0]\n{selection} += rhs\na\n"
        );
        matrix_turns(&source, &[expected]);
    }
}

#[test]
fn nested_logical_routing_uses_immediate_view_coordinates() {
    for (selection, rhs, expected) in [
        (
            "a[[2 1],:][[true;false],:]",
            "[1.0 2.0;10.0 20.0]",
            vec![10.0, 20.0, 31.0, 42.0],
        ),
        (
            "a[:,[2 1]][:,[true false]]",
            "[1.0 2.0;10.0 20.0]",
            vec![10.0, 21.0, 30.0, 50.0],
        ),
        (
            "a[[4 1]][[true;false]]",
            "[1.0;10.0]",
            vec![10.0, 20.0, 30.0, 41.0],
        ),
    ] {
        let source = format!(
            "~a := [10<i32> 20<i32>;30<i32> 40<i32>]\nrhs := {rhs}\n{selection} += rhs\na\n"
        );
        matrix_turns(&source, &[expected]);
    }
    matrix_turns(
        "~a := [10<i32> 20<i32>;30<i32> 40<i32>;50<i32> 60<i32>]\n\
         rhs := [1.0 2.0;10.0 20.0]\n\
         a[[3 1],:][[true;false],:] += rhs\n\
         a\n",
        &[vec![10.0, 20.0, 30.0, 40.0, 51.0, 62.0]],
    );
}

#[test]
fn sparse_nested_update_does_not_materialize_base_sized_addresses() {
    // Keep the executable witness at the resident target's 65,536-element
    // output ceiling. The artifact assertions are the scale-independent proof
    // that no base-sized identity/address helper survives at larger sizes.
    const SIZE: usize = 256;
    let row = std::iter::repeat_n("1<f64>", SIZE)
        .collect::<Vec<_>>()
        .join(" ");
    let rows = std::iter::repeat_n("row", SIZE)
        .collect::<Vec<_>>()
        .join(";");
    let source = format!("row := [{row}]\n~a := [{rows}]\na[1,:][1] += 1\na[1,1]\n");
    let artifact = compiled(&source).compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let operations = artifact
            .nodes()
            .iter()
            .filter_map(|node| node.as_operation())
            .map(|operation| {
                (
                    operation.operation.module_path.as_ref(),
                    operation.operation.operation_name.as_str(),
                )
            })
            .collect::<Vec<_>>();
        assert!(
            operations
                .iter()
                .any(|(path, name)| { *path == ["core", "assign", "nested"] && *name == "add" })
        );
        assert!(!operations.iter().any(|(path, name)| {
            *path == ["core", "assign"]
                && matches!(*name, "identity-indices" | "broadcast" | "selection-order")
        }));
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x59d, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        instance.turn(&[]).unwrap();
        assert!(
            matches!(instance.copied_output(0).unwrap().data(), ValueData::F64(value) if value.to_f64() == 2.0)
        );
    }
}

#[test]
fn nested_snapshot_helpers_report_signed_zero_representation_changes() {
    use mech_core::snapshot::{F32Bits, SnapshotValidationContext, ValueDataDraft, ValueDraft};
    use mech_engine::resident::CapturedValueInput;

    let source = "delta := signal<[f32]:1,1>\n~a := [-1<f32> 2<f32>;-1<f32> 2<f32>]\na[[1 2],:][:,1] *= delta\nselected := a[1,1]\nanswer := selected<f64>\nanswer\n";
    let artifact = compiled(source).compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x59e, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        for (delta, expected) in [(0.0_f32, -0.0_f64), (-0.0, 0.0_f64)] {
            let value = ValueDraft {
                schema: artifact.inputs()[0].schema,
                shape_values: Box::new([]),
                data: ValueDataDraft::Matrix(
                    vec![ValueDataDraft::F32(F32Bits::from_f32(delta))].into_boxed_slice(),
                ),
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap();
            let input = CapturedValueInput {
                slot: instance.plan.inputs[0].slot,
                value: &value,
            };
            instance
                .prepare_turn_values(&[input])
                .unwrap()
                .publish()
                .unwrap();
            let output = instance.copied_output(0).unwrap();
            let ValueData::F64(actual) = output.data() else {
                panic!("expected f64 output: {output:?}")
            };
            assert_eq!(
                actual.to_f64().to_bits(),
                expected.to_bits(),
                "delta {delta:?}"
            );
        }
    }
}

#[test]
fn review_asymmetric_rectangle_admission() {
    let row = std::iter::repeat_n("10<i32>", 1000)
        .collect::<Vec<_>>()
        .join(" ");
    let columns = (1..=1000)
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    turns(
        &format!(
            "~a := [{row}]\na[[1],[{columns}]] += 2.0<f64>\nselected := a[1,1000]\nanswer := selected<f64>\nanswer\n"
        ),
        &[12.0, 14.0],
    );
}

#[test]
fn selected_f64_matrix_updates_propagate_signed_zero_changes() {
    use mech_core::snapshot::{SnapshotValidationContext, ValueDataDraft, ValueDraft};
    use mech_engine::resident::CapturedValueInput;

    fn checked_update(
        kernel: &mech_core::BoundResidentKernel,
        inputs: &dyn mech_core::ResidentKernelInputs,
        output: mech_core::ResidentValueMut<'_>,
    ) -> Result<bool, mech_core::ResidentKernelError> {
        struct Inputs<'a>(&'a dyn mech_core::ResidentKernelInputs);
        impl mech_core::ResidentKernelInputs for Inputs<'_> {
            fn len(&self) -> usize {
                self.0.len()
            }
            fn get(&self, index: usize) -> Option<mech_core::ResidentValueRef<'_>> {
                self.0.get(index)
            }
        }
        let mech_core::ResidentValueMut::F64(target) = output else {
            panic!("expected dense F64 selected update")
        };
        let before: Vec<_> = target.iter().map(|x| x.to_bits()).collect();
        let changed = kernel
            .retained_state::<mech_core::BoundResidentKernel>()
            .unwrap()
            .execute(&Inputs(inputs), mech_core::ResidentValueMut::F64(target))?;
        assert_eq!(
            changed,
            before
                .iter()
                .zip(target.iter())
                .any(|(old, new)| *old != new.to_bits()),
            "kernel must report representation changes"
        );
        Ok(changed)
    }

    for selection in ["a[1,:]", "a[:,1]", "a[[1],[1 2]]"] {
        let source = format!(
            "delta := signal<f64>\n~a := [-0.0 -0.0;-0.0 -0.0]\n{selection} += [delta]\na[1,1]\n"
        );
        let artifact = compiled(&source).compile_artifact().unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        for artifact in [
            artifact,
            mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
        ] {
            let mut catalog = FunctionCatalogBuilder::new();
            mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
            let mut instance = activate(
                ReactiveInstanceId::new(0x59c, 0),
                &artifact,
                &catalog.build().unwrap(),
                &ActivationFacts::default(),
            )
            .unwrap();
            let updates: Vec<_> = instance
                .plan
                .steps
                .iter()
                .enumerate()
                .filter_map(|(index, step)| match step {
                    mech_engine::resident::ActivatedTurnStep::Kernel(node)
                        if matches!(
                            node.construction,
                            mech_core::OutputConstruction::ReadModifyWrite { .. }
                        ) =>
                    {
                        Some((index, node.kernel.clone()))
                    }
                    _ => None,
                })
                .collect();
            assert!(!updates.is_empty());
            for (index, kernel) in updates {
                instance.plan.replace_kernel_for_test(
                    index,
                    mech_core::BoundResidentKernel::new(checked_update, Box::new([]))
                        .with_retained_state(std::sync::Arc::new(kernel)),
                );
            }
            for (delta, expected) in [(-0.0, -0.0_f64), (0.0, 0.0_f64), (-0.0, 0.0_f64)] {
                let value = ValueDraft {
                    schema: artifact.inputs()[0].schema,
                    shape_values: Box::new([]),
                    data: ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(delta)),
                }
                .finalize(&SnapshotValidationContext::new(artifact.schemas()))
                .unwrap();
                let input = CapturedValueInput {
                    slot: instance.plan.inputs[0].slot,
                    value: &value,
                };
                instance
                    .prepare_turn_values(&[input])
                    .unwrap()
                    .publish()
                    .unwrap();
                let output = instance.copied_output(0).unwrap();
                let ValueData::F64(actual) = output.data() else {
                    panic!("{output:?}")
                };
                assert_eq!(
                    actual.to_f64().to_bits(),
                    expected.to_bits(),
                    "{selection}: delta {delta:?}"
                );
            }
        }
    }

    let source = "~a := [10 20; 30 40]\na[[1 1],:][:,1] += [1; -1]\na[1,1]\n";
    let artifact = compiled(source).compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x59c, 1),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        let updates = instance
            .plan
            .steps
            .iter()
            .enumerate()
            .filter_map(|(index, step)| match step {
                mech_engine::resident::ActivatedTurnStep::Kernel(node)
                    if matches!(
                        node.construction,
                        mech_core::OutputConstruction::ReadModifyWrite { .. }
                    ) =>
                {
                    Some((index, node.kernel.clone()))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(!updates.is_empty());
        for (index, kernel) in updates {
            instance.plan.replace_kernel_for_test(
                index,
                mech_core::BoundResidentKernel::new(checked_update, Box::new([]))
                    .with_retained_state(std::sync::Arc::new(kernel)),
            );
        }
        instance.turn(&[]).unwrap();
        let output = instance.copied_output(0).unwrap();
        let ValueData::F64(actual) = output.data() else {
            panic!("{output:?}")
        };
        assert_eq!(actual.to_f64(), 10.0);
    }
}

#[test]
fn closed_match_initializer_runs_once_before_state_turns() {
    turns(
        "x := (true ? | true => 1 | false => 2)\n~a := x\na += 1\na\n",
        &[2.0, 3.0],
    );
}

#[test]
fn closed_match_converts_dense_matrix_capture_to_snapshot_state() {
    closed_matrix_turns(
        "xs := [1 2]\nx := (true ? | true => xs | false => xs)\n~a := x\na\n",
        |actual| {
            assert_eq!(matrix_shape(actual), (1, 2));
            assert_eq!(matrix_values(actual), [1.0, 2.0]);
        },
    );
    variable_matrix_turns(
        "x := (true ? | true => signal<[f64]:1,2> | false => [0 0])\nx\n",
        &[
            (Some([1.0, 2.0]), (1, 2), &[1.0, 2.0]),
            (Some([3.0, 4.0]), (1, 2), &[3.0, 4.0]),
        ],
    );
    variable_matrix_turns(
        "input := signal<[f64]:1,2>\nmatched := (true ? | true => input | false => [0 0])\n~a := [0 0]\na = matched\n[a[1] a[2]]\n",
        &[
            (Some([0.0, 0.0]), (1, 2), &[0.0_f64, 0.0_f64]),
            (Some([-0.0, 0.0]), (1, 2), &[-0.0_f64, 0.0_f64]),
        ],
    );
}

#[test]
fn dense_match_snapshot_materialization_is_admitted_before_allocation() {
    use mech_engine::resident::{
        CapturedSignalInput, ResidentActivationOptions, ResidentExecutionError,
        activate_with_options,
    };

    let direct = compiled("signal<[string]:1,2>\n")
        .compile_artifact()
        .unwrap();
    let matched =
        compiled("x := (true ? | true => signal<[string]:1,2> | false => [\"\" \"\"])\nx\n")
            .compile_artifact()
            .unwrap();
    let matched_bytes = mech_engine::encode_program_artifact_bytecode_v1(&matched).unwrap();
    let large = ["x".repeat(64 * 1024), "y".repeat(64 * 1024)];
    let small = ["ok".to_owned(), "retry".to_owned()];
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();

    let fits = |artifact: &mech_engine::ProgramArtifact, limit: u64, turn: bool| {
        let budget = mech_core::ManagedMemoryBudget::new(limit);
        let result = activate_with_options(
            ReactiveInstanceId::new(0x5a1, 0),
            artifact,
            &catalog,
            &ActivationFacts::default(),
            ResidentActivationOptions {
                memory_budget: Some(budget.clone()),
                ..Default::default()
            },
        );
        let admitted = match result {
            Ok(mut instance) => {
                let admitted = if turn {
                    let slot = instance.plan.inputs[0].slot;
                    instance
                        .turn(&[CapturedSignalInput {
                            slot,
                            value: ResidentValueRef::String(&large),
                        }])
                        .is_ok()
                } else {
                    true
                };
                drop(instance);
                admitted
            }
            Err(_) => false,
        };
        assert_eq!(budget.used_bytes(), 0, "limit {limit} leaked ownership");
        admitted
    };
    let minimum = |artifact: &mech_engine::ProgramArtifact, turn| {
        let mut low = 0_u64;
        let mut high = 1_u64 << 24;
        assert!(fits(artifact, high, turn));
        while low < high {
            let middle = low + (high - low) / 2;
            if fits(artifact, middle, turn) {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        low
    };
    let direct_turn = minimum(&direct, true);
    let match_activation = minimum(&matched, false);
    let match_turn = minimum(&matched, true);
    let failure_limit = match_turn - 1;
    assert!(failure_limit >= direct_turn);
    assert!(failure_limit >= match_activation);

    for artifact in [
        matched,
        mech_engine::decode_program_artifact_bytecode_v1(&matched_bytes).unwrap(),
    ] {
        let budget = mech_core::ManagedMemoryBudget::new(failure_limit);
        let mut instance = activate_with_options(
            ReactiveInstanceId::new(0x5a1, 1),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
            ResidentActivationOptions {
                memory_budget: Some(budget.clone()),
                ..Default::default()
            },
        )
        .unwrap();
        let slot = instance.plan.inputs[0].slot;
        let error = instance
            .turn(&[CapturedSignalInput {
                slot,
                value: ResidentValueRef::String(&large),
            }])
            .unwrap_err();
        assert!(matches!(
            error,
            ResidentExecutionError::MemoryRuntime { .. }
        ));
        instance
            .turn(&[CapturedSignalInput {
                slot,
                value: ResidentValueRef::String(&small),
            }])
            .unwrap();
        let output = instance.copied_output(0).unwrap();
        let ValueData::Matrix(matrix) = output.data() else {
            panic!("expected String matrix: {output:?}")
        };
        let SequenceView::String(values) = matrix.elements() else {
            panic!("expected packed String matrix: {matrix:?}")
        };
        assert_eq!(
            values.iter().map(AsRef::as_ref).collect::<Vec<&str>>(),
            small.iter().map(String::as_str).collect::<Vec<_>>()
        );
        drop(output);
        drop(instance);
        assert_eq!(budget.used_bytes(), 0);
    }
}

#[test]
fn closed_comprehension_scalar_initializer_runs_once_before_state_turns() {
    turns(
        "samples := 1..=3\nvalues := [sample + 1 | sample <- samples]\n~a := values[1]\na += 1\na\n",
        &[3.0, 4.0],
    );
}

#[test]
fn activation_derived_range_endpoints_initialize_runtime_shaped_state() {
    variable_matrix_turns(
        "start := (true ? | true => 1 | false => 2)\nvalues := start..=3\n~state := values\nstate\n",
        &[
            (None, (1, 3), &[1.0, 2.0, 3.0]),
            (None, (1, 3), &[1.0, 2.0, 3.0]),
        ],
    );
}

#[test]
fn activation_derived_index_range_endpoints_initialize_runtime_shaped_state() {
    closed_matrix_turns(
        "start := (true ? | true => 1<index> | false => 2<index>)\nvalues := start..=3<index>\n~state := values\nstate\n",
        |actual| {
            assert_eq!(matrix_shape(actual), (1, 3));
            assert_eq!(index_matrix_values(actual), [1, 2, 3]);
        },
    );
}

#[test]
fn runtime_shaped_matrix_can_be_wrapped_in_an_option() {
    use mech_core::{
        ValueDataDraft,
        snapshot::{F64Bits, OptionDraft},
    };

    closed_matrix_turns(
        "values := [x | x <- [1 2 3]]\nwrapped<[f64]?> := values\nwrapped\n",
        |actual| {
            assert_eq!(
                actual.canonical_data_draft().unwrap(),
                ValueDataDraft::Option(OptionDraft {
                    present: true,
                    value: Some(Box::new(ValueDataDraft::Matrix(
                        [1.0, 2.0, 3.0]
                            .into_iter()
                            .map(|value| ValueDataDraft::F64(F64Bits::from_f64(value)))
                            .collect(),
                    ))),
                })
            );
        },
    );
}

#[test]
fn activation_match_compares_snapshot_backed_scalar_literals() {
    for source in [
        "selected := (1u8 ? | 1u8 => 2u8 | * => 3u8)\n~state := selected\nstate\n",
        "selected := (-0.0<f32> ? | 0.0<f32> => 2u8 | * => 3u8)\n~state := selected\nstate\n",
    ] {
        closed_matrix_turns(source, |actual| {
            assert_eq!(
                actual.canonical_data_draft().unwrap(),
                mech_core::ValueDataDraft::U8(2)
            );
        });
    }
}

#[test]
fn runtime_shaped_selection_resolves_complete_result_geometry() {
    for (selection, expected_shape, expected_values) in [
        ("a[1,:]", (1, 2), &[3.0, 4.0][..]),
        ("a[:,[1 2]]", (1, 2), &[3.0, 4.0][..]),
        ("a[[1],[1 2]]", (1, 2), &[3.0, 4.0][..]),
    ] {
        let source = format!(
            "samples := [1 2 3]\nvalues := [sample + 1 | sample <- samples, sample > 1]\n~a := values\n{selection}\n"
        );
        variable_matrix_turns(
            &source,
            &[
                (None, expected_shape, expected_values),
                (None, expected_shape, expected_values),
            ],
        );
    }

    variable_matrix_turns(
        "samples := signal<[f64]:1,2>\nvalues := [sample + 1 | sample <- samples, sample > 0]\nvalues[1,:]\n",
        &[
            (Some([1.0, 2.0]), (1, 2), &[2.0, 3.0]),
            (Some([-1.0, 2.0]), (1, 1), &[3.0]),
        ],
    );
}

#[test]
fn closed_set_comprehension_initializes_once_outside_the_turn_schedule() {
    let source = "samples := 1..=3\nvalues := {sample + 1 | sample <- samples}\n~a := values\na\n";
    let artifact = compiled(source).compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x59e, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        let control = artifact
            .nodes()
            .iter()
            .find(|node| matches!(node.body, mech_engine::ExecutableNodeBody::Comprehension(_)))
            .unwrap()
            .node;
        assert!(instance.plan.activation_nodes.contains(&control));
        assert!(
            instance
                .plan
                .topology
                .linear_node_order
                .iter()
                .all(|index| instance.plan.steps[index.get() as usize].artifact_node() != control)
        );
        for _ in 0..2 {
            instance.turn(&[]).unwrap();
            let output = instance.copied_output(0).unwrap();
            assert_eq!(
                output.canonical_data_draft().unwrap(),
                mech_core::ValueDataDraft::Set(
                    [2.0, 3.0, 4.0]
                        .into_iter()
                        .map(|value| mech_core::ValueDataDraft::F64(
                            mech_core::snapshot::F64Bits::from_f64(value)
                        ))
                        .collect()
                )
            );
        }
    }
}

#[test]
fn closed_comprehension_initializer_runs_once_before_state_turns() {
    turns(
        "samples := 1..=3\nx-row := [1.0 | sample <- samples]\ny-row := [2.0 | sample <- samples]\nx := x-row'\ny := y-row'\n~trail := [x y]\nnew-row := ([7.0 8.0])\nnext-trail := matrix/vertcat(trail[2..=3,:], new-row)\ntrail = next-trail\ntrail[3,2]\n",
        &[8.0, 8.0],
    );
}

#[test]
fn control_initializer_rejects_live_input_dependencies() {
    for source in [
        "condition := signal<bool>\nx := (condition ? | true => 1 | false => 2)\n~a := x\na\n",
        "items := signal<[f64]:1,3>\nx := [item + 1 | item <- items]\n~a := x\na\n",
    ] {
        assert_unavailable_control_initializer(source);
    }
}

#[test]
fn control_initializer_rejects_state_dependencies() {
    for source in [
        "~condition := true\nx := (condition ? | true => 1 | false => 2)\n~a := x\na\n",
        "~items := [1 2 3]\nx := [item + 1 | item <- items]\n~a := x\na\n",
    ] {
        assert_unavailable_control_initializer(source);
    }
}

fn assert_unavailable_control_initializer(source: &str) {
    let artifact = compiled(source).compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let error = activate(
            ReactiveInstanceId::new(0x59d, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .err()
        .expect("live-only control dependencies cannot initialize persistent state");
        assert!(matches!(error, mech_engine::resident::ResidentActivationError::InitializerUnavailableAtActivation { .. }), "{source:?}: {error:?}");
    }
}

#[test]
fn closed_control_activation_reports_budget_exhaustion_and_releases_ownership() {
    use mech_engine::resident::{
        ResidentActivationError, ResidentActivationOptions, activate_with_options,
    };
    let source = "samples := 1..=32\nvalues := {sample + 1 | sample <- samples}\n~a := values\na\n";
    let artifact = compiled(source).compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let mut admitted = false;
        // Exercise allocation failures both before and during control execution,
        // then admit that same artifact without changing its semantic contract.
        for limit in (512..=262_144).step_by(512) {
            let budget = mech_core::ManagedMemoryBudget::new(limit);
            let result = activate_with_options(
                ReactiveInstanceId::new(0x59f, 0),
                &artifact,
                &catalog,
                &ActivationFacts::default(),
                ResidentActivationOptions {
                    memory_budget: Some(budget.clone()),
                    ..Default::default()
                },
            );
            match result {
                Ok(instance) => {
                    assert!(budget.used_bytes() > 0);
                    drop(instance);
                    admitted = true;
                }
                Err(error) => assert!(
                    matches!(error, ResidentActivationError::MemoryRuntime { .. }),
                    "budget {limit}: {error:?}"
                ),
            }
            assert_eq!(budget.used_bytes(), 0, "budget {limit} leaked ownership");
            if admitted {
                break;
            }
        }
        assert!(
            admitted,
            "closed control must activate within its finite budget"
        );
    }
}

fn f32_matrix_values(value: &Value) -> Vec<f32> {
    let ValueData::Matrix(matrix) = value.data() else {
        panic!("expected matrix output: {value:?}")
    };
    match matrix.elements() {
        SequenceView::F32(values) => values.iter().map(|value| value.to_f32()).collect(),
        SequenceView::Values(values) => values
            .iter()
            .map(|value| match value {
                ValueData::F32(value) => value.to_f32(),
                other => panic!("expected f32 matrix element: {other:?}"),
            })
            .collect(),
        other => panic!("expected f32 matrix storage: {other:?}"),
    }
}

#[test]
fn runtime_shaped_arithmetic_accepts_dense_matrix_operands_in_both_orders() {
    for (source, expected_shape, expected_values) in [
        (
            "samples := 1..=3\nvalues := [x | x <- samples]\nvalues + [10 20 30]\n",
            (1, 3),
            &[11.0, 22.0, 33.0][..],
        ),
        (
            "samples := 1..=3\nvalues := [x | x <- samples]\n[10 20 30] + values\n",
            (1, 3),
            &[11.0, 22.0, 33.0],
        ),
        (
            "samples := 1..=3\nrow := [x | x <- samples]\nvalues := [row; row + 3]\nvalues + [10 20 30]\n",
            (2, 3),
            &[11.0, 22.0, 33.0, 14.0, 25.0, 36.0],
        ),
        (
            "samples := 1..=3\nrow := [x | x <- samples]\nvalues := [row; row + 3]\nvalues + [10; 20]\n",
            (2, 3),
            &[11.0, 12.0, 13.0, 24.0, 25.0, 26.0],
        ),
    ] {
        variable_matrix_turns(
            source,
            &[
                (None, expected_shape, expected_values),
                (None, expected_shape, expected_values),
            ],
        );
    }
}

#[test]
fn known_matrix_widths_reject_incompatible_operations_during_checking() {
    for (source, code, message) in [
        (
            "samples := 1..=3\nvalues := [x | x <- samples]\nvalues + [10 20]\n",
            "source-semantics/shape-mismatch",
            "different matrix shapes",
        ),
        (
            "samples := 1..=2\nvalues := [x | x <- samples]\nvalues === [1 2 3]\n",
            "source-semantics/incompatible-comparison-kinds",
            "compare/seq",
        ),
    ] {
        let err = CanonicalSourceFrontend
            .compile_document(&document(source))
            .err()
            .expect("known incompatible widths");
        assert_eq!(err.code, code, "{source}: {err}");
        assert!(err.message.contains(message), "{source}: {err}");
    }
}

#[test]
fn runtime_shaped_arithmetic_rejects_incompatible_dense_matrix_geometry() {
    let source =
        "samples := signal<[f64]:1,3>\nvalues := [x | x <- samples, x > 0]\nvalues + [10 20]\n";
    let program = compiled(source);
    let output = program
        .document_outputs()
        .iter()
        .find(|binding| binding.kind == mech_engine::SourceDocumentOutputKind::Program)
        .unwrap()
        .output as usize;
    let artifact = program.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x570, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        let slot = instance.plan.inputs[0].slot;
        for (values, expected) in [
            ([1., 2., -1.], Some([11., 22.])),
            ([1., 2., 3.], None),
            ([1., 2., 3.], None),
            ([3., -1., 4.], Some([13., 24.])),
        ] {
            let before = instance.published_state_hash();
            let result = instance.turn(&[CapturedSignalInput {
                slot,
                value: ResidentValueRef::F64(&values),
            }]);
            if let Some(expected) = expected {
                result.expect("compatible width");
                assert_eq!(
                    matrix_values(&instance.copied_output(output).unwrap()),
                    expected
                );
            } else {
                let err = result.expect_err("three values cannot fill two lanes");
                assert!(
                    matches!(
                        err,
                        mech_engine::resident::ResidentExecutionError::Kernel {
                            error: mech_core::ResidentKernelError::InvalidShape,
                            ..
                        }
                    ),
                    "{err:?}"
                );
                assert_eq!(instance.published_state_hash(), before);
                assert_eq!(
                    matrix_values(&instance.copied_output(output).unwrap()),
                    [11., 22.]
                );
            }
        }
    }
}

#[test]
fn runtime_shaped_binary_math_accepts_dense_matrix_operands_in_both_orders() {
    for (source, expected) in [
        (
            "samples := 1..=3\nvalues := [x | x <- samples]\nmath/atan2(values, [1 1 1])\n",
            [1.0_f64.atan2(1.0), 2.0_f64.atan2(1.0), 3.0_f64.atan2(1.0)],
        ),
        (
            "samples := 1..=3\nvalues := [x | x <- samples]\nmath/atan2([1 1 1], values)\n",
            [1.0_f64.atan2(1.0), 1.0_f64.atan2(2.0), 1.0_f64.atan2(3.0)],
        ),
    ] {
        variable_matrix_turns(
            source,
            &[(None, (1, 3), &expected), (None, (1, 3), &expected)],
        );
    }
}

#[test]
fn runtime_shaped_comparisons_accept_dense_matrix_operands_in_both_orders() {
    for (source, expected) in [
        (
            "samples := 1..=3\nrow := [x | x <- samples]\nvalues := [row; row + 3]\nvalues == [1 0 3; 4 5 0]\n",
            &[true, false, true, true, true, false][..],
        ),
        (
            "samples := 1..=3\nrow := [x | x <- samples]\nvalues := [row; row + 3]\nvalues < [2 2 4]\n",
            &[true, false, true, false, false, false],
        ),
        (
            "samples := 1..=3\nrow := [x | x <- samples]\nvalues := [row; row + 3]\n[2; 5] < values\n",
            &[false, false, true, false, false, true],
        ),
    ] {
        variable_bool_matrix_turns(
            source,
            &[(None, (2, 3), expected), (None, (2, 3), expected)],
        );
    }
}

#[test]
fn runtime_shaped_matrix_dot_accepts_fixed_dense_operands_in_both_orders() {
    turns(
        "samples := 1..=3\nvalues := [sample | sample <- samples]\nresult := matrix/dot(values, [1 2 3])\nresult\n",
        &[14.0, 14.0],
    );
    turns(
        "samples := 1..=3\nvalues := [sample | sample <- samples]\nresult := matrix/dot([1 2 3], values)\nresult\n",
        &[14.0, 14.0],
    );
}

#[test]
fn snapshot_unary_chain_preserves_the_selected_extents_each_turn() {
    variable_matrix_turns(
        "samples := signal<[f64]:1,2>\nvalues := [x | x <- samples, x < 0]\nmagnitudes := math/abs(values)\nrooted := math/sqrt(magnitudes)\nrooted[:]\n",
        &[
            (Some([-4., -9.]), (2, 1), &[2., 3.]),
            (Some([4., 9.]), (0, 1), &[]),
            (Some([1., -16.]), (1, 1), &[4.]),
            (Some([-25., -1.]), (2, 1), &[5., 1.]),
        ],
    );
}

#[test]
fn all_elements_access_flattens_the_live_snapshot_shape() {
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [sample | sample <- samples]\nflattened := values[:]\nflattened\n",
        &[
            (None, (3, 1), &[1.0, 2.0, 3.0]),
            (None, (3, 1), &[1.0, 2.0, 3.0]),
        ],
    );
}

#[test]
fn runtime_shaped_n_choose_k_accepts_a_dense_selection() {
    variable_matrix_turns(
        "samples := 1..=4\nvalues := [x | x <- samples]\ncombinations := combinatorics/n-choose-k(values, 2)\ncombinations\n",
        &[
            (
                None,
                (2, 6),
                &[1.0, 1.0, 1.0, 2.0, 2.0, 3.0, 2.0, 3.0, 4.0, 3.0, 4.0, 4.0],
            ),
            (
                None,
                (2, 6),
                &[1.0, 1.0, 1.0, 2.0, 2.0, 3.0, 2.0, 3.0, 4.0, 3.0, 4.0, 4.0],
            ),
        ],
    );
}

#[test]
fn runtime_shaped_n_choose_k_accepts_an_activation_derived_selection() {
    variable_matrix_turns(
        "selection := (true ? | true => 2 | false => 1)\ncombinations := combinatorics/n-choose-k([1 2 3 4], selection)\ncombinations\n",
        &[
            (
                None,
                (2, 6),
                &[1.0, 1.0, 1.0, 2.0, 2.0, 3.0, 2.0, 3.0, 4.0, 3.0, 4.0, 4.0],
            ),
            (
                None,
                (2, 6),
                &[1.0, 1.0, 1.0, 2.0, 2.0, 3.0, 2.0, 3.0, 4.0, 3.0, 4.0, 4.0],
            ),
        ],
    );
}

#[test]
fn activation_derived_selectors_gather_from_fixed_dense_matrices() {
    variable_matrix_turns(
        "samples := 1..=3\nselectors := [x | x <- samples, x != 2]\nvalues := [10 20 30]\nselected := values[selectors]\nselected\n",
        &[(None, (2, 1), &[10.0, 30.0]), (None, (2, 1), &[10.0, 30.0])],
    );
}

#[test]
fn runtime_shaped_matmul_accepts_asymmetric_dense_matrix_operands_in_both_orders() {
    variable_matrix_turns(
        "samples := 1..=3\nrow := [x | x <- samples]\nvalues := [row; row + 3]\nproduct := matrix/matmul(values, [7 8; 9 10; 11 12])\nproduct\n",
        &[
            (None, (2, 2), &[58.0, 64.0, 139.0, 154.0]),
            (None, (2, 2), &[58.0, 64.0, 139.0, 154.0]),
        ],
    );
    variable_matrix_turns(
        "samples := 1..=3\nrow := [x | x <- samples]\nvalues := [row; row + 3]\nproduct := matrix/matmul([7 8; 9 10], values)\nproduct\n",
        &[
            (None, (2, 3), &[39.0, 54.0, 69.0, 49.0, 68.0, 87.0]),
            (None, (2, 3), &[39.0, 54.0, 69.0, 49.0, 68.0, 87.0]),
        ],
    );
}

#[test]
fn runtime_shaped_f64_matrices_reach_the_existing_solve_semantics() {
    variable_matrix_turns(
        "solution := [1 2; 1 4] \\ [5; 9]\nsolution\n",
        &[(None, (2, 1), &[1.0, 2.0]), (None, (2, 1), &[1.0, 2.0])],
    );
    variable_matrix_turns(
        "first := [x | x <- [1 2]]\nsecond := [x | x <- [1 4]]\ncoefficients := [first; second]\nright-row := [x | x <- [5 9]]\nright := right-row'\nsolution := coefficients \\ right\n~state := solution\nstate\n",
        &[(None, (2, 1), &[1.0, 2.0]), (None, (2, 1), &[1.0, 2.0])],
    );
}

#[test]
fn runtime_shaped_matrix_solve_accepts_fixed_dense_operands_in_both_positions() {
    variable_matrix_turns(
        "first := [x | x <- [1 2]]\nsecond := [x | x <- [1 4]]\ncoefficients := [first; second]\nsolution := coefficients \\ [5; 9]\nsolution\n",
        &[(None, (2, 1), &[1.0, 2.0]), (None, (2, 1), &[1.0, 2.0])],
    );
    variable_matrix_turns(
        "right-row := [x | x <- [5 9]]\nright := right-row'\nsolution := [1 2; 1 4] \\ right\nsolution\n",
        &[(None, (2, 1), &[1.0, 2.0]), (None, (2, 1), &[1.0, 2.0])],
    );
}

#[test]
fn runtime_shaped_state_supports_whole_value_updates_after_initialization() {
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [x | x <- samples]\n~state := values\nstate += state\nstate\n",
        &[
            (None, (1, 3), &[2.0, 4.0, 6.0]),
            (None, (1, 3), &[4.0, 8.0, 12.0]),
        ],
    );
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [x | x <- samples]\n~state := values\nnext := state + 1\nstate = next\nstate\n",
        &[
            (None, (1, 3), &[2.0, 3.0, 4.0]),
            (None, (1, 3), &[3.0, 4.0, 5.0]),
        ],
    );
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [x | x <- samples]\n~state := values\nstate += 1\nstate\n",
        &[
            (None, (1, 3), &[2.0, 3.0, 4.0]),
            (None, (1, 3), &[3.0, 4.0, 5.0]),
        ],
    );
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [x | x <- samples]\n~state := values\nstate += [10 20 30]\nstate\n",
        &[
            (None, (1, 3), &[11.0, 22.0, 33.0]),
            (None, (1, 3), &[21.0, 42.0, 63.0]),
        ],
    );
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [x | x <- samples]\n~state := values\nstate = [10 20 30]\nstate\n",
        &[
            (None, (1, 3), &[10.0, 20.0, 30.0]),
            (None, (1, 3), &[10.0, 20.0, 30.0]),
        ],
    );
    variable_matrix_turns(
        "samples := 1..=3\nvalues := [x | x <- samples]\n~state := values\nstate[2] = 10\nstate\n",
        &[
            (None, (1, 3), &[1.0, 10.0, 3.0]),
            (None, (1, 3), &[1.0, 10.0, 3.0]),
        ],
    );
    variable_matrix_turns(
        "samples := 1..=2\nrow := [x | x <- samples]\nvalues := [row; row + 2]\n~state := values\nstate[2,:] = [10 20]\nstate\n",
        &[
            (None, (2, 2), &[1.0, 2.0, 10.0, 20.0]),
            (None, (2, 2), &[1.0, 2.0, 10.0, 20.0]),
        ],
    );
}

#[test]
fn runtime_shaped_state_resolves_snapshot_rhs_axes_for_indexed_assignment() {
    closed_matrix_turns(
        "samples := 1..=2\nraw-values := [x | x <- samples]\nvalues<[f32]> := raw-values\nreplacement-raw := [x | x <- [9]]\nreplacement-values<[f32]> := replacement-raw\nreplacement := replacement-values[1]\n~state := values\nstate[2] = replacement\nstate\n",
        |actual| {
            assert_eq!(matrix_shape(actual), (1, 2));
            assert_eq!(f32_matrix_values(actual), [1.0, 9.0]);
        },
    );
    let turn = std::cell::Cell::new(0);
    closed_matrix_turns(
        "samples := 1..=2\nrow := [x | x <- samples]\nvalues<[f32]> := [row; row + 2]\n~state := values\nstate[2,:] += [10 20]\nstate\n",
        |actual| {
            assert_eq!(matrix_shape(actual), (2, 2));
            let expected = if turn.get() % 2 == 0 {
                [1.0, 2.0, 13.0, 24.0]
            } else {
                [1.0, 2.0, 23.0, 44.0]
            };
            assert_eq!(f32_matrix_values(actual), expected);
            turn.set(turn.get() + 1);
        },
    );
}

#[test]
fn runtime_shaped_state_assigns_all_dense_primitive_rhs_kinds() {
    closed_matrix_turns(
        "samples := [true false]\nvalues := [x | x <- samples]\n~state := values\nstate = [false true]\nstate\n",
        |actual| {
            assert_eq!(matrix_shape(actual), (1, 2));
            assert_eq!(bool_matrix_values(actual), [false, true]);
        },
    );
    closed_matrix_turns(
        "samples := [1<index> 2<index>]\nvalues := [x | x <- samples]\n~state := values\nstate[2] = 7<index>\nstate\n",
        |actual| {
            assert_eq!(matrix_shape(actual), (1, 2));
            assert_eq!(index_matrix_values(actual), [1, 7]);
        },
    );
    closed_matrix_turns(
        "values := (true ? | true => [\"a\" \"b\"] | false => [\"c\" \"d\"])\n~state := values\nstate[2] = \"longer replacement\"\nstate\n",
        |actual| {
            assert_eq!(matrix_shape(actual), (1, 2));
            let ValueData::Matrix(matrix) = actual.data() else {
                panic!("expected String matrix: {actual:?}")
            };
            let SequenceView::String(values) = matrix.elements() else {
                panic!("expected packed String matrix: {matrix:?}")
            };
            assert_eq!(
                values.iter().map(AsRef::as_ref).collect::<Vec<&str>>(),
                ["a", "longer replacement"]
            );
        },
    );
}

#[test]
fn runtime_shaped_matrices_use_semantic_strict_equality_with_dense_operands() {
    for (source, expected) in [
        (
            "samples := 1..=3\nvalues := [x | x <- samples]\nvalues === [1 2 3]\n",
            true,
        ),
        (
            "samples := 1..=3\nvalues := [x | x <- samples]\n[1 2 3] !== values\n",
            false,
        ),
        (
            "samples := 1..=3\nvalues := [x | x <- samples, x < 3]\nvalues === [1 2 3]\n",
            false,
        ),
        (
            "values := [x | x <- [true false]]\nvalues === [true false]\n",
            true,
        ),
        (
            "values := [x | x <- [1<index> 2<index>]]\n[1<index> 2<index>] === values\n",
            true,
        ),
        (
            "values := (true ? | true => [\"a\" \"b\"] | false => [\"c\" \"d\"])\nvalues === [\"a\" \"b\"]\n",
            true,
        ),
    ] {
        let compiled = compiled(source);
        let output = compiled
            .document_outputs()
            .iter()
            .find(|binding| binding.kind == mech_engine::SourceDocumentOutputKind::Program)
            .unwrap()
            .output as usize;
        let artifact = compiled.compile_artifact().unwrap();
        let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        for artifact in [
            artifact,
            mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
        ] {
            let mut catalog = FunctionCatalogBuilder::new();
            mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
            let mut instance = activate(
                ReactiveInstanceId::new(0x570, 0),
                &artifact,
                &catalog.build().unwrap(),
                &ActivationFacts::default(),
            )
            .unwrap_or_else(|error| panic!("{source:?}: strict activation: {error:?}"));
            for _ in 0..2 {
                instance
                    .turn(&[])
                    .unwrap_or_else(|error| panic!("{source:?}: strict turn: {error:?}"));
                let actual = instance.copied_output(output).unwrap();
                let ValueData::Bool(actual) = actual.data() else {
                    panic!("{source:?}: expected Bool output: {actual:?}")
                };
                assert_eq!(*actual, expected, "{source:?}");
            }
        }
    }
}

#[test]
fn index_snapshot_comparisons_preserve_exact_values_and_broadcasting() {
    for (comparison, expected) in [
        ("values == 1<index>", &[true, false][..]),
        ("values != 1<index>", &[false, true]),
        ("values < 2<index>", &[true, false]),
        ("values > 1<index>", &[false, true]),
        ("values <= other", &[true, true]),
        ("values >= other", &[true, true]),
    ] {
        let source = format!(
            "xs := [1<index> 2<index>]\nvalues := [x | x <- xs]\nother := [x | x <- xs]\n{comparison}\n"
        );
        variable_bool_matrix_turns(
            &source,
            &[(None, (1, 2), expected), (None, (1, 2), expected)],
        );
    }
}
#[test]
fn selected_snapshot_matrix_updates_propagate_signed_zero_changes() {
    use mech_core::snapshot::{SnapshotValidationContext, ValueDataDraft, ValueDraft};
    use mech_engine::resident::CapturedValueInput;

    struct CheckedUpdate {
        kernel: mech_core::BoundResidentKernel,
        schemas: mech_core::SchemaTable,
    }

    fn checked_update(
        kernel: &mech_core::BoundResidentKernel,
        inputs: &dyn mech_core::ResidentKernelInputs,
        output: mech_core::ResidentValueMut<'_>,
    ) -> Result<bool, mech_core::ResidentKernelError> {
        struct Inputs<'a>(&'a dyn mech_core::ResidentKernelInputs);
        impl mech_core::ResidentKernelInputs for Inputs<'_> {
            fn len(&self) -> usize {
                self.0.len()
            }
            fn get(&self, index: usize) -> Option<mech_core::ResidentValueRef<'_>> {
                self.0.get(index)
            }
        }
        let checked = kernel.retained_state::<CheckedUpdate>().unwrap();
        let mech_core::ResidentValueMut::Snapshot(target) = output else {
            panic!("expected a snapshot selected update")
        };
        assert_eq!(target.len(), 1);
        let before = target[0].clone();
        let changed = checked.kernel.execute(
            &Inputs(inputs),
            mech_core::ResidentValueMut::Snapshot(target),
        )?;
        let expected = match (before.as_ref(), target[0].as_ref()) {
            (Some(before), Some(after)) => !before
                .snapshot_eq(&checked.schemas, after, &checked.schemas)
                .map_err(|_| mech_core::ResidentKernelError::InvalidOutput)?,
            (None, None) => false,
            _ => true,
        };
        assert_eq!(
            changed, expected,
            "kernel must report representation changes"
        );
        Ok(changed)
    }

    let source = "delta := signal<f32>\n~a := [-0.0<f32> -0.0<f32>; -0.0<f32> -0.0<f32>]\na[1,:] += [delta]\na[1,1]\n";
    let compiled = compiled(source);
    let artifact = compiled.compile_artifact().unwrap();
    let bytecode = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytecode).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x59d, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        let updates = instance
            .plan
            .steps
            .iter()
            .enumerate()
            .filter_map(|(index, step)| match step {
                mech_engine::resident::ActivatedTurnStep::Kernel(node)
                    if matches!(
                        node.construction,
                        mech_core::OutputConstruction::ReadModifyWrite { .. }
                    ) =>
                {
                    Some((index, node.kernel.clone()))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(!updates.is_empty());
        for (index, kernel) in updates {
            instance.plan.replace_kernel_for_test(
                index,
                mech_core::BoundResidentKernel::new(checked_update, Box::new([]))
                    .with_retained_state(std::sync::Arc::new(CheckedUpdate {
                        kernel,
                        schemas: artifact.schemas().clone(),
                    })),
            );
        }
        for (delta, expected) in [(-0.0_f32, -0.0_f32), (0.0, 0.0), (-0.0, 0.0)] {
            let value = ValueDraft {
                schema: artifact.inputs()[0].schema,
                shape_values: Box::new([]),
                data: ValueDataDraft::F32(mech_core::snapshot::F32Bits::from_f32(delta)),
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap();
            instance
                .prepare_turn_values(&[CapturedValueInput {
                    slot: instance.plan.inputs[0].slot,
                    value: &value,
                }])
                .unwrap()
                .publish()
                .unwrap();
            let output = instance.copied_output(0).unwrap();
            let ValueData::F32(value) = output.data() else {
                panic!("{output:?}")
            };
            assert_eq!(value.to_f32().to_bits(), expected.to_bits());
        }
    }
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
#[test]
fn checked_matrix_places_accumulate_in_the_immediate_view_after_decode() {
    for (update, expected) in [
        ("a[[1 1],:][:,1] += 2", [14., 18.]),
        ("a[[1 1],:][-2..=-1,1] += [1;3]", [14., 18.]),
        ("a[[2 1],:][[false;true],:] += [1 2;3 4]", [13., 16.]),
    ] {
        checked_turns(
            &format!("~a := [10 20; 30 40]\n{update}\na[1,1]\n"),
            expected,
        );
    }
}

#[test]
fn checked_block_return_keeps_fixed_width_through_machine_state() {
    use mech_core::{
        ValueDataDraft,
        snapshot::{SnapshotValidationContext, ValueDraft},
    };
    use mech_engine::resident::CapturedValueInput;
    let source = r#"columns(width<u64>) => <[f64]:2,2> :=
  [[1.0; 2.0] | j <- 1u64..=width].
#Pass(n<u64>) => <[f64]:2,2>
  | :Start
  | :End(a<[f64]:2,2>).
#Pass(n) -> :Start
  :Start -> :End(columns(n))
  :End(a) => a.
#Pass(len<u64>)
"#;
    let graph = compiled(source);
    let output = graph
        .document_outputs()
        .iter()
        .find(|item| item.kind == mech_engine::SourceDocumentOutputKind::Program)
        .unwrap()
        .output as usize;
    let original = graph.compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for artifact in [&original, &decoded] {
        let mut instance = activate(
            ReactiveInstanceId::new(0x59f, 0),
            artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        for width in [2, 1, 3, 0, 2] {
            let value = ValueDraft {
                schema: artifact.inputs()[0].schema,
                shape_values: Box::new([]),
                data: ValueDataDraft::U64(width),
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap();
            let prior = instance.published_state_hash();
            let result = instance
                .prepare_turn_values(&[CapturedValueInput {
                    slot: instance.plan.inputs[0].slot,
                    value: &value,
                }])
                .and_then(|prepared| prepared.publish());
            if width == 2 {
                result.unwrap();
            } else {
                assert!(result.is_err(), "accepted width {width}");
                assert_eq!(instance.published_state_hash(), prior);
            }
            let row = instance.copied_output(output).unwrap();
            assert_eq!(matrix_shape(&row), (2, 2));
            assert_eq!(matrix_values(&row), [1.0, 1.0, 2.0, 2.0]);
        }
    }
}

#[test]
fn checked_comprehensions_join_matrix_blocks_in_snapshot_order_after_decode() {
    use mech_engine::draft16::Optimizations;
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for (blocks, shape) in [
        ("[a[i,:] | i <- 1u64..=2u64]", (1, 6)),
        ("[a[:,i] | i <- 1u64..=3u64]", (2, 3)),
        ("[a[i,:]' | i <- 1u64..=2u64]'", (2, 3)),
    ] {
        let source = format!("~a := [1 2 3; 4 5 6]\na[2,3] += 1\nrow := {blocks}\nrow\n");
        let tree = document(&source);
        // Use the standalone language declarations, including transpose.
        // The intrinsic resident catalog supplies the execution kernels.
        for options in [Optimizations::NONE, Optimizations::ALL] {
            let (graph, _) = CanonicalSourceFrontend::default()
                .compile_document_projection_with_grants(
                    "app",
                    &tree,
                    None,
                    &Default::default(),
                    &Default::default(),
                    &Default::default(),
                    options,
                    None,
                    None,
                    None,
                    |_, _| Ok(None),
                )
                .unwrap_or_else(|e| panic!("{source}: {e}"));
            let output = graph
                .document_outputs()
                .iter()
                .find(|binding| binding.kind == mech_engine::SourceDocumentOutputKind::Program)
                .unwrap()
                .output as usize;
            let original = graph.compile_artifact().unwrap();
            let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
            let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
            for artifact in [&original, &decoded] {
                let mut instance = activate(
                    ReactiveInstanceId::new(0x599, 0),
                    artifact,
                    &catalog,
                    &ActivationFacts::default(),
                )
                .unwrap_or_else(|e| panic!("{source}: {e:?}"));
                for last in [7., 8.] {
                    instance
                        .turn(&[])
                        .unwrap_or_else(|e| panic!("{source}: {e:?}"));
                    let row = instance.copied_output(output).unwrap();
                    assert_eq!(matrix_shape(&row), shape, "{source}");
                    assert_eq!(matrix_values(&row), [1., 2., 3., 4., 5., last], "{source}");
                }
            }
        }
    }
}

#[test]
fn checked_field_updates_rebuild_parents_and_keep_rhs_order_after_decode() {
    for (source, expected) in [
        (
            "~r := {xs: [1 2; 3 4]}\nr.xs[1,2] += 2\nr.xs[1,2] + r.xs[2,1]\n",
            [7., 9.],
        ),
        (
            "~a := [{n: 1} {n: 4}]\na[1,2].n += 1\na[1].n + a[2].n\n",
            [6., 7.],
        ),
        (
            "~r := {a: 1, b: 2}\nr.b,a = r.a,b\nr.a * 10 + r.b\n",
            [21., 12.],
        ),
    ] {
        checked_turns(source, expected);
    }
}

fn checked_turns(source: &str, expected: [f64; 2]) {
    use mech_engine::draft16::{Optimizations, Program};
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = std::sync::Arc::new(catalog.build().unwrap());
    let frontend = CanonicalSourceFrontend::default();
    let tree = document(source);
    let module = frontend
        .check_module(&tree, "app", &[], Some(catalog.clone()))
        .unwrap();
    let mut program = Program::default();
    program.link(module).unwrap();
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let artifact = frontend
            .compile_resolved_sources(
                &[(0, "app", tree.clone())],
                1,
                &program,
                catalog.clone(),
                options,
            )
            .unwrap()
            .compile_artifact()
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for artifact in [&artifact, &decoded] {
            let mut instance = activate(
                ReactiveInstanceId::new(0x598, 0),
                artifact,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            for value in expected {
                instance.turn(&[]).unwrap();
                assert!(
                    matches!(instance.copied_output(0).unwrap().data(), ValueData::F64(v) if v.to_f64() == value),
                    "{source}"
                );
            }
        }
    }
}

#[test]
fn temporal_fixed_rate_through_identity_keeps_the_tick_counter_live() {
    let source = include_str!("fixtures/temporal/03-fixed-call.mec");
    let program = compiled(source);
    let output = program
        .document_outputs()
        .iter()
        .find(|binding| binding.kind == mech_engine::SourceDocumentOutputKind::Program)
        .unwrap()
        .output as usize;
    let artifact = program.compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    for artifact in [
        artifact,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x578, 0),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        // Resident outputs are published only by a committed turn.
        for tick in 1..=60 {
            instance.turn(&[]).unwrap();
            let result = instance.copied_output(output).unwrap();
            assert!(
                matches!(result.data(), ValueData::U64(n) if *n == (1 + tick) / 60),
                "tick {tick}: {result:?}"
            );
        }
    }
}

#[test]
fn temporal_fixed_call_rejects_the_writer_at_the_actual_argument() {
    let source = include_str!("fixtures/temporal/04-live-call.mec");
    let error = CanonicalSourceFrontend
        .compile_document(&document(source))
        .err()
        .expect("a tick-written state is never fixed");
    assert_eq!(error.code, "source-semantics/temporal-contract", "{error}");
    let range = error.anchor.range;
    assert_eq!(
        range.start.0 as usize,
        source.find("configure(count)").unwrap() + "configure(".len()
    );
    assert_eq!(
        &source[range.start.0 as usize..range.end.0 as usize],
        "count"
    );
    for expected in [":fixed", ":on(tick)", "line 6"] {
        assert!(error.to_string().contains(expected), "{error}");
    }
}

#[test]
fn temporal_incremental_argument_rechecks_both_versions() {
    use mech_syntax::document::{DocumentSession, TextEdit, TextRange, TextSize};
    for extra in ["", "\n<neighbor> := <u8>\n"] {
        let initial = format!(
            "{}{extra}",
            include_str!("fixtures/temporal/03-fixed-call.mec")
        );
        let mut session = DocumentSession::new_with_document(
            DocumentId(77),
            initial.as_str(),
            ParseConfig::default(),
        );
        let first = initial.find("configure(rate)").unwrap() + "configure(".len();
        for (old, new) in [("rate", "count"), ("count", "rate")] {
            session.apply_edits(&[TextEdit::replace(
                TextRange::new(TextSize(first as u32), TextSize((first + old.len()) as u32)),
                new,
            )]);
            let snapshot = session.snapshot();
            assert!(snapshot.is_strictly_clean());
            let doc = DocumentSyntax::cast(snapshot.syntax()).unwrap();
            let result = CanonicalSourceFrontend.compile_document(&doc);
            if new == "rate" {
                result.unwrap().compile_artifact().unwrap();
            } else {
                let error = result.err().unwrap();
                assert_eq!(error.code, "source-semantics/temporal-contract", "{error}");
                assert_eq!(error.anchor.range.start, TextSize(first as u32));
                assert_eq!(error.anchor.range.end, TextSize((first + new.len()) as u32));
                assert_eq!(error.anchor.revision, snapshot.source.revision());
            }
        }
    }
}

#[test]
fn temporal_unannotated_arithmetic_keeps_one_numeric_representation() {
    use mech_core::type_system::turn::temporal::{Contract, Event};
    use mech_engine::draft16::{Kind, Module};
    let source = include_str!("fixtures/temporal/14-inferred-minutes.mec");
    let module = Module::compile("clock", source, &[]).unwrap();
    let values = module.checked();
    for name in ["rate", "counter", "seconds", "minutes"] {
        let expected = if name == "rate" {
            Contract::Constant
        } else {
            Contract::On([Event::Tick].into())
        };
        assert_eq!(values.stability(name), Some(expected), "{name}");
        let Kind::Numeric(kind) = values.get(name).unwrap().kind() else {
            panic!("{name}")
        };
        assert_eq!(kind.repr, mech_core::type_system::quantity::Repr::U64);
    }
    compiled(source).compile_artifact().unwrap();
}

#[test]
fn temporal_inference_survives_identity_and_checks_each_writer() {
    use mech_core::type_system::turn::temporal::{Contract, Event};
    use mech_engine::draft16::Module;
    for source in [
        include_str!("fixtures/temporal/01-implicit.mec"),
        include_str!("fixtures/temporal/02-qualified.mec"),
        include_str!("fixtures/temporal/03-fixed-call.mec"),
    ] {
        let module = Module::compile("client", source, &[]).unwrap();
        let values = module.checked();
        assert_eq!(values.stability("rate"), Some(Contract::Constant));
        for name in ["count", "seconds"] {
            assert_eq!(
                values.stability(name),
                Some(Contract::On([Event::Tick].into())),
                "{source}"
            );
            for key in [name, "rate"] {
                let mech_engine::draft16::Kind::Numeric(kind) = values.get(key).unwrap().kind()
                else {
                    panic!("numeric {key}")
                };
                assert_eq!(kind.repr, mech_core::type_system::quantity::Repr::U64);
                assert!(kind.unit.is_scalar());
            }
        }
    }
    let prefix = "~count<u64> := 0\n~> tick { count += 1u64 }\n~> gps { count += 1u64 }\n";
    for bound in ["tick, gps", "gps, tick"] {
        let source = format!("{prefix}seconds<u64 ~ :on({bound})> := count\nseconds");
        Module::compile("client", &source, &[]).unwrap();
    }
    let bad = format!("{prefix}seconds<u64 ~ :on(tick)> := count\nseconds");
    let error = Module::compile("client", &bad, &[])
        .unwrap_err()
        .to_string();
    for reason in [":on(tick)", "gps writer at line 3"] {
        assert!(error.contains(reason), "{error}");
    }
}

#[test]
fn temporal_event_slots_use_the_complete_writer_set_in_either_order() {
    use mech_engine::draft16::Module;
    for bound in ["tick", "tick, gps", "gps, tick"] {
        let prefix = format!(
            r#"<reader> := <(x<u64 ~ :on({bound})>) => u64>
observe(x<u64>) => <u64> := x.
read<reader> := observe
~configuration := 60u64
~ticks := 0u64
~fixes := 0u64
~mixed := 0u64
~> tick {{
  ticks += 1u64
  mixed += 1u64
}}
~> gps {{
  fixes = 1u64
  mixed = 1u64
}}
"#
        );
        for (value, expected) in [
            ("configuration", true),
            ("ticks", true),
            ("fixes", bound != "tick"),
            ("mixed", bound != "tick"),
        ] {
            let source = format!("{prefix}read({value})");
            let check = Module::compile("client", &source, &[]);
            if expected {
                check.unwrap_or_else(|e| panic!("{source}: {e}"));
            } else {
                let error = check.unwrap_err().to_string();
                assert!(
                    error.contains("requires :on(tick)") && error.contains("gps writer"),
                    "{source}: {error}"
                );
            }
        }
        let source =
            format!("{prefix}forward(x<u64>, f<reader>) => <u64> := f(x).\nforward(60u64, read)");
        let error = Module::compile("client", &source, &[])
            .unwrap_err()
            .to_string();
        assert!(error.contains("inferred unrestricted"), "{source}: {error}");
    }
}

#[test]
fn temporal_named_result_rejects_a_live_arm_even_for_a_fixed_caller() {
    use mech_engine::draft16::Module;
    for bad in ["false => x", "true => x"] {
        let arms = if bad.starts_with("false") {
            format!("true => 2u64 | {bad}")
        } else {
            format!("{bad} | false => 2u64")
        };
        let source = format!(
            "pair(flag<bool ~ :fixed>, x<u64>) => (a<u64 ~ :constant>, b<u64 ~ :fixed>) :=\n  a := 1u64\n  b := flag? | {arms}.\n(left,right) := pair(true, 2u64)\nresult<u64 ~ :fixed> := right\nresult"
        );
        let error = Module::compile("client", &source, &[])
            .unwrap_err()
            .to_string();
        assert!(error.contains("requires :fixed"), "{source}: {error}");
        let good = source.replace("=> x", "=> 3u64");
        Module::compile("client", &good, &[]).unwrap_or_else(|e| panic!("{good}: {e}"));
    }
}

#[test]
fn temporal_host_input_cannot_use_its_constant_initializer_as_a_bound() {
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = std::sync::Arc::new(catalog.build().unwrap());
    for bound in [":on(tick)", ":on(gps, tick)", ":fixed", ":constant"] {
        let source = format!(
            "rate<u64> := 60\ngps := 1u64\n~> gps {{}}\nresult<u64 ~ {bound}> := rate\nresult"
        );
        let doc = document(&source);
        let compile = |external| {
            CanonicalSourceFrontend.compile_document_with_planning_contract(
                &doc,
                catalog.clone(),
                Default::default(),
                Default::default(),
                &external,
                &Default::default(),
                &Default::default(),
            )
        };
        compile(Default::default()).unwrap_or_else(|e| panic!("{source}: {e}"));
        let error = compile(["rate".into()].into())
            .err()
            .expect("a host can replace the default");
        assert_eq!(
            error.code, "source-semantics/temporal-contract",
            "{source}: {error}"
        );
        assert!(
            error.to_string().contains("inferred unrestricted"),
            "{source}: {error}"
        );
    }
}

#[test]
fn temporal_stale_client_rechecks_both_the_hidden_input_and_the_value_producer() {
    use mech_engine::draft16::{Interface, Module, Program};
    let source =
        "echo(x<u64>) => <u64> := x.\n~count := 0u64\n~> tick { count += 1u64 }\n<+ count\n<+ echo";
    let compile = |text: &str| Module::compile("rates", text, &[]).unwrap();
    let producer = compile(source);
    let decoded = Interface::decode(&producer.interface().encode().unwrap()).unwrap();
    for api in [producer.interface(), &decoded] {
        let client = Module::compile(
            "app",
            "+> rates\nresult<u64 ~ :on(tick)> := rates/echo(rates/count)\nresult",
            std::slice::from_ref(api),
        )
        .unwrap();
        for replacement in [
            source.replace("x<u64>", "x<u64 ~ :fixed>"),
            source.replace("~> tick", "~> gps"),
        ] {
            let mut program = Program::default();
            program.link(compile(&replacement)).unwrap();
            let error = program.link(client.clone()).unwrap_err().to_string();
            assert!(
                error.contains("incompatible implementation of rates"),
                "{replacement}: {error}"
            );
            // A failed link must leave the client name available for a
            // compatible replacement without restarting the linker.
            program
                .link(Module::compile("app", "result := 1u64", &[]).unwrap())
                .unwrap();
        }
        let mut program = Program::default();
        program.link(compile(source)).unwrap();
        program.link(client).unwrap();
    }
}

#[test]
fn temporal_outputs_and_unrestricted_formals_need_independent_proof() {
    for source in [
        include_str!("fixtures/temporal/05-strong-output.mec"),
        include_str!("fixtures/temporal/12-constant-call.mec"),
        "f(n<u64 ~ :fixed>) => <u64> := n.\ng(x<u64>) => <u64> := f(x).\ng(1u64)\n",
        "f(x<u64>) => <u64> := x.\n~v<u64> := 0\n~> tick { v += 1u64 }\nfixed<u64 ~ :fixed> := f(v)\nfixed\n",
    ] {
        let error = CanonicalSourceFrontend
            .compile_document(&document(source))
            .err()
            .expect(source);
        assert_eq!(
            error.code, "source-semantics/temporal-contract",
            "{source}: {error}"
        );
    }
}

#[test]
fn temporal_slot_replacement_and_bounded_unicode_reach_the_checker() {
    for source in [
        include_str!("fixtures/temporal/06-unicode.mec"),
        include_str!("fixtures/temporal/07-slot.mec"),
    ] {
        compiled(source).compile_artifact().unwrap();
    }
    let source = include_str!("fixtures/temporal/08-slot-reject.mec");
    let error = CanonicalSourceFrontend
        .compile_document(&document(source))
        .err()
        .expect("incompatible observer");
    assert!(
        error.to_string().contains("incompatible") || error.to_string().contains("expected"),
        "{error}"
    );
}

#[test]
fn temporal_forwarding_requires_data_from_every_return_path() {
    use mech_engine::draft16::Module;
    let gps = "\n~> gps {}\n";
    let consumer = include_str!("fixtures/temporal/10-fresh-consumer.mec");
    let ignore = include_str!("fixtures/temporal/11-guarded-literal.mec");
    let valid = format!("{consumer}{gps}");
    let module = Module::compile("navigation", &valid, &[]).unwrap();
    let mut program = mech_engine::draft16::Program::default();
    program.link(module).unwrap();
    assert!(
        Module::compile("navigation", consumer, &[])
            .unwrap_err()
            .to_string()
            .contains("unknown temporal producer")
    );
    for prior in ["m", "m ~ :fixed", "m ~ :on(tick)"] {
        let mix =
            format!("mix(x<m ~ :fresh(gps)>, old<{prior}>) => <m ~ :fresh(gps)> := x - old.{gps}");
        Module::compile("navigation", &mix, &[]).unwrap();
    }
    for invalid in [
        ignore,
        "ignore(x<m ~ :fresh(gps)>, old<m>) => <m ~ :fresh(gps)> := old.\n",
        "wrong(x<m ~ :fresh(imu)>) => <m ~ :fresh(gps)> := x.\n~> imu {}\n",
        "cycle(x<m>) => <m ~ :fresh(gps)> := cycle(x).\n",
    ] {
        let error = Module::compile("navigation", &format!("{invalid}{gps}"), &[])
            .unwrap_err()
            .to_string();
        assert!(error.contains("requires :fresh(gps)"), "{invalid}: {error}");
    }
}

#[test]
fn temporal_named_results_keep_distinct_obligations_and_selectors() {
    use mech_engine::draft16::Module;
    let unrelated = "pair(x<u64>) => (a<u64 ~ :constant>, b<u64>) :=\n  a := 1u64\n  b := x.\n";
    let good = format!(
        "{unrelated}~v := 2u64\n~> tick {{ v += 1u64 }}\n(first,second) := pair(v)\nresult<u64 ~ :fixed> := first\nresult"
    );
    Module::compile("demo", &good, &[]).unwrap();
    for source in [
        good.replace("b<u64>", "b<u64 ~ :fixed>"),
        good.replace(":= first", ":= second"),
        "choose(x<bool>) => <u64 ~ :fixed>\n  ├ true => 1u64\n  └ false => 2u64.\nchoose(true)"
            .to_owned(),
    ] {
        let error = Module::compile("demo", &source, &[])
            .err()
            .expect(&source)
            .to_string();
        assert!(error.contains("requires :fixed"), "{source}: {error}");
    }
}

#[test]
fn temporal_actual_order_and_specialized_identity_preserve_live_arguments() {
    use mech_engine::draft16::Module;
    let before = "pick(a<u64>, b<u64>) => <u64> := a.\nid(x<*T>) => <T> := x.\n~v := 1u64\n~> tick { v += 1u64 }\n";
    for (value, fixed) in [
        ("pick(b: v, a: 1u64)", true),
        ("pick(b: 1u64, a: v)", false),
        ("id(v)", false),
        ("id(1u64)", true),
    ] {
        let source = format!("{before}out<u64 ~ :fixed> := {value}\nout");
        let result = Module::compile("demo", &source, &[]);
        if fixed {
            result.unwrap();
        } else {
            let error = result.err().expect(&source).to_string();
            assert!(error.contains("inferred :on(tick)"), "{error}");
        }
    }
}

#[test]
fn temporal_lexical_dependencies_survive_arms_and_comprehensions() {
    use mech_core::type_system::turn::temporal::{Contract, Event};
    use mech_engine::draft16::Module;
    let prefix = "~n := 1u64\n~> tick { n += 1u64 }\nrow := [n 2u64]\npair := (2u64,n)\n";
    for (expr, known) in [
        ("[x + 1u64 | x <- row]", false),
        ("[y | x <- row, y := x + n]", false),
        ("[1u64 | x <- [1u64 2u64], x == n]", false),
        ("[x | x <- row, x > 1u64]", false),
        ("n ? | copy => copy.", false),
        ("pair.1", true),
        ("pair.2", false),
        ("row_length", true),
    ] {
        let source = format!("{prefix}out := {expr}\nout");
        let module =
            Module::compile("lexical", &source, &[]).unwrap_or_else(|e| panic!("{expr}: {e}"));
        let expected = if known {
            Contract::Constant
        } else {
            Contract::On([Event::Tick].into())
        };
        assert_eq!(module.checked().stability("out"), Some(expected), "{expr}");
        compiled(&source).compile_artifact().unwrap();
    }
}

#[test]
fn temporal_arm_data_and_loop_cardinality_control_freshness() {
    use mech_engine::draft16::Module;
    for (body, result, accept) in [
        ("x ? | copy => copy", "u64", true),
        ("x ? | copy => 0u64", "u64", false),
        ("[x | i <- [1 2]]", "[u64]:1,2", true),
        ("[x | i <- [1 2], i > 0]", "[u64]", false),
    ] {
        let source = format!(
            "pass(x<u64 ~ :fresh(gps)>) => <{result} ~ :fresh(gps)> := {body}.\n~> gps {{}}\n"
        );
        let check = Module::compile("lexical", &source, &[]);
        if accept {
            check.unwrap_or_else(|e| panic!("{body}: {e}"));
        } else {
            let error = check.unwrap_err().to_string();
            assert!(error.contains("requires :fresh(gps)"), "{body}: {error}");
        }
    }
    let bad = "once(x<u64 ~ :fixed>) => <u64> := x.\n[once(i) | i <- [1u64 2u64]]";
    let error = Module::compile("lexical", bad, &[])
        .unwrap_err()
        .to_string();
    assert!(error.contains("requires :fixed"), "{error}");
}

#[test]
fn checked_optional_blocks_preserve_payloads_for_horizontal_and_vertical_joins() {
    for source in ["[(1..3) _]", "[(1..3)' ; _]"] {
        closed_matrix_turns(source, |output| {
            let ValueData::Matrix(matrix) = output.data() else {
                panic!("{source}: expected a matrix");
            };
            let SequenceView::Values(cells) = matrix.elements() else {
                panic!("{source}: expected optional cells");
            };
            assert_eq!(cells.len(), 3);
            for (i, cell) in cells.iter().take(2).enumerate() {
                assert!(
                    matches!(cell, ValueData::Option(Some(x)) if matches!(x.as_ref(),
                    ValueData::F64(v) if v.to_f64() == (i+1) as f64)),
                    "{source}: {cell:?}"
                );
            }
            assert!(matches!(cells[2], ValueData::Option(None)));
        });
    }
}

#[test]
fn checked_empty_maps_and_atom_annotations_keep_their_declared_storage() {
    for source in [
        "m<{u8:bool}> := {:}\nm",
        ":ready<:ready?>",
        ":ready<*?>",
        "_<u8?>",
    ] {
        let artifact = compiled(source).compile_artifact().unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let roundtrip = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        assert_eq!(
            mech_engine::encode_program_artifact_bytecode_v1(&roundtrip).unwrap(),
            bytes
        );
    }
    for (source, code) in [
        (
            "x<{c64:bool}> := {:}",
            "source-semantics/non-keyable-map-key-kind",
        ),
        (
            ":ready<:other?>",
            "source-semantics/incompatible-literal-kind",
        ),
        ("_<u8>", "source-semantics/incompatible-literal-kind"),
    ] {
        let error = CanonicalSourceFrontend
            .compile_document(&document(source))
            .err()
            .expect(source);
        assert_eq!(error.code, code, "{source}: {error}");
    }
}

#[test]
fn temporal_host_selectable_constant_result_depends_on_the_target() {
    let control = r#"<reader> := <(x<u64>) => u64 ~ :constant>
first(x<u64>) => <u64 ~ :constant> := 11u64.
second(x<u64>) => <u64 ~ :constant> := 22u64.
<+ first
<+ second
read<reader> := first
n<u64 ~ :constant> := read(0u64)
n
"#;
    for extra in ["", "<neighbor> := <m>\n"] {
        let source = format!("{extra}{control}");
        compiled(&source).compile_artifact().unwrap();
        for timing in [":fixed", ":constant", ":on(tick)"] {
            let dynamic = source
                .replace("read<reader>", "~read<reader>")
                .replace(":constant> := read", &format!("{timing}> := read"));
            let error = CanonicalSourceFrontend
                .compile_document(&document(&dynamic))
                .err()
                .expect("host selection is unrestricted");
            assert_eq!(error.code, "source-semantics/temporal-contract", "{error}");
            assert!(error.to_string().contains(timing), "{error}");
            let range = error.anchor.range;
            assert!(dynamic[range.start.0 as usize..range.end.0 as usize].contains("read(0u64)"));
        }
    }
}

#[test]
fn activation_trigger_payloads_are_checked_before_lowering() {
    use mech_engine::draft16::Module;
    let mut failures = Vec::new();
    for (name, source) in [
        (
            "a-observers",
            include_str!("fixtures/activation/a-observers.mec"),
        ),
        (
            "b-variants",
            include_str!("fixtures/activation/b-variants.mec"),
        ),
        ("c-latest", include_str!("fixtures/activation/c-latest.mec")),
        ("d-guard", include_str!("fixtures/activation/d-guard.mec")),
        ("e-gps", include_str!("fixtures/activation/e-gps.mec")),
    ] {
        if let Err(error) = Module::compile(name, source, &[]) {
            failures.push((name, error));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn activation_trigger_refuses_incomplete_or_untyped_patterns() {
    use mech_engine::draft16::Module;
    let b = include_str!("fixtures/activation/b-variants.mec");
    let missing = b
        .lines()
        .filter(|line| !line.contains(":both"))
        .collect::<Vec<_>>()
        .join("\n");
    let d = include_str!("fixtures/activation/d-guard.mec");
    let e = include_str!("fixtures/activation/e-gps.mec");
    for source in [
        missing.clone(),
        b.replace(":a(n)", ":other(n)"),
        d.replace("z > limit", "limit"),
        d.replace("~> a,", "~> absent,"),
        e.replace("gps<m>", "gps<m/s^2>")
            .replace("imu<m/s^2>", "imu<m>"),
    ] {
        let message = Module::compile("negative", &source, &[]).expect_err(&source);
        if source == missing {
            assert!(message.contains(":both"), "{message}");
        }
        eprintln!("{message}");
        assert!(!message.contains("invalid Platform syntax"));
    }
    Module::compile(
        "fallback",
        &missing.replace("\n\nout", "\n  | * => { out = 99u64 }\n\nout"),
        &[],
    )
    .unwrap();
}

#[test]
fn activation_trigger_diagnostics_retain_operand_and_pattern_offsets() {
    // A document can supply the same ports directly without provider setup.
    let b = include_str!("fixtures/activation/b-variants.mec");
    let b = format!(
        "a := first-source<u64>\nb := second-source<bool>\n\n{}",
        b.split_once("\n\n").unwrap().1
    );
    let d = include_str!("fixtures/activation/d-guard.mec");
    let d = format!(
        "a := a-source<u64>\nb := b-source<u64>\nc := c-source<u64>\nlimit := bound<u64>\n\n{}",
        d.split_once("\n\n").unwrap().1
    );
    let mut mismatches = Vec::new();
    for (source, expected) in [
        (b.replace(":a(n)", ":other(n)"), "other"),
        (
            b.replace(":both((n, true))", ":both((n, true, *))"),
            "(n, true, *)",
        ),
        (b.replace(":both((n, true))", ":both((n, 3u64))"), "3u64"),
        (d.replace("~> a,", "~> absent,"), "absent"),
        (d.replace("z > limit", "limit"), "limit"),
    ] {
        let failure = CanonicalSourceFrontend
            .compile_document(&document(&source))
            .err()
            .expect("invalid trigger accepted");
        let range = failure.anchor.range;
        let point = &source[range.start.0 as usize..range.end.0 as usize];
        eprintln!(
            "activation refusal {} at {:?} {:?} {}",
            failure.code, range, point, failure
        );
        if point.trim() != expected {
            mismatches.push((expected, point.to_owned()));
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
}

#[test]
fn activation_trigger_review_tagged_projection_preserves_units() {
    use mech_engine::draft16::Module;
    let input = include_str!("fixtures/activation/e-gps.mec")
        .split_once("dt<s>")
        .unwrap()
        .0
        .replace(":read(gps<m>)", ":read(c<u64>), :read(gps<m>)")
        .replace("gps := @feed/gps", "c := @feed/c\ngps := @feed/gps");
    for (trigger, valid, invalid) in [
        ("gps || imu", ":gps(p)", ":both((p, accel))"),
        ("c, (gps || imu)", "(*, :gps(p))", "(*, :both((p, accel)))"),
    ] {
        let negative = format!(
            "{input}~total<f64> := 0\n~> {trigger}\n  | {invalid} => {{ total = p + accel }}\n  | * => {{ total = 0 }}\ntotal"
        );
        let positive = format!(
            "{input}~total<m> := 0\n~> {trigger}\n  | {valid} => {{ total = p }}\n  | * => {{ total = 0 }}\ntotal"
        );
        let err = Module::compile("negative", &negative, &[])
            .err()
            .expect("incompatible dimensions admitted");
        eprintln!("{trigger} dimensional refusal {err}");
        assert!(err.contains("matching dimensions"), "{err}");
        Module::compile("positive", &positive, &[]).unwrap();
    }
}

#[test]
fn activation_trigger_review_forward_tagged_meter() {
    use mech_engine::draft16::Module;
    let input = include_str!("fixtures/activation/e-gps.mec")
        .split_once("dt<s>")
        .unwrap()
        .0;
    let source = format!(
        "{input}~total<m> := 0\n~> gps || imu\n  | :gps(p) => {{ total = p }}\n  | * => {{ total = 0 }}\ntotal"
    );
    Module::compile("positive", &source, &[]).unwrap();
}

#[test]
fn temporal_imported_generic_binds_the_forwarded_argument_after_decode() {
    use mech_core::type_system::turn::temporal::{Contract, Event};
    use mech_engine::draft16::{Interface, Module, Program};
    let producer = |result| {
        Module::compile(
        "rates",
        &format!("pick(a<*T>, b<T>) => <T> := {result}.\nneighbor(a<*T>, b<T>) => <T> := a.\n<+ pick\n<+ neighbor"),
        &[],
    ).unwrap()
    };
    let rates = producer("b");
    let detached = Interface::decode(&rates.interface().encode().unwrap()).unwrap();
    for interface in [rates.interface(), &detached] {
        let client = Module::compile(
            "client",
            "+> rates\n~count := 0u64\n~> tick { count += 1u64 }\nfixed := rates/pick(count, 60u64)\nlive := rates/pick(b: count, a: 60u64)\n(fixed, live)",
            std::slice::from_ref(interface),
        ).unwrap();
        assert_eq!(
            client.checked().stability("fixed"),
            Some(Contract::Constant)
        );
        assert_eq!(
            client.checked().stability("live"),
            Some(Contract::On([Event::Tick].into()))
        );
        let mut program = Program::default();
        program.link(rates.clone()).unwrap();
        program.link(client.clone()).unwrap();
        let mut stale = Program::default();
        stale.link(producer("a")).unwrap();
        let error = stale.link(client).unwrap_err().to_string();
        assert!(
            error.contains("incompatible implementation of rates"),
            "{error}"
        );
    }
}

#[test]
fn temporal_imported_context_observations_wait_for_declaration_binding() {
    use mech_core::{
        BuiltinScalarKind, ExecutionResourceRequest, ResourceDelivery, ResourceIntent,
    };
    let mut frontend = CanonicalSourceFrontend::default();
    let base = "sensor://flight/events";
    frontend.register_context_import("sensors/flight".into(), base.into(), vec!["read".into()]);
    frontend.resolve_imported_read_paths(
        &[(
            "@feed/row".into(),
            ExecutionResourceRequest {
                base_uri: base.into(),
                path: "row".into(),
                context_name: "feed".into(),
                operation: "read".into(),
                intent: ResourceIntent::Read,
                delivery: ResourceDelivery::Live,
            },
        )]
        .into(),
    );
    let source = "+> @feed := sensors/flight\ngps := @feed/row\n~held<f64> := 0\n~> gps { held = gps }\nheld";
    let schemas = std::cell::Cell::new(0);
    let check = |source: &str| {
        frontend.check_module_with_read_schemas(
            &document(source),
            "main",
            &[],
            None,
            |uri, path| {
                assert_eq!((uri, path), (base, "row"));
                schemas.set(schemas.get() + 1);
                Ok(Some(("feed".into(), BuiltinScalarKind::F64)))
            },
        )
    };
    for bad in [
        source.replace("held<f64>", "held<f64 ~ :on(missing)>"),
        source.replace(
            "held = gps",
            "copy<f64 ~ :on(missing)> := gps\n held = copy",
        ),
        format!("{source}\naccept(x<f64 ~ :fresh(missing)>) => <f64> := x."),
    ] {
        let error = check(&bad)
            .err()
            .unwrap_or_else(|| panic!("accepted {bad}"));
        assert!(
            error
                .to_string()
                .contains("unknown temporal producer missing"),
            "{bad} {error}"
        );
        assert_eq!(schemas.get(), 0, "{bad}");
    }
    check(source).unwrap();
    assert_eq!(schemas.get(), 1);
}
