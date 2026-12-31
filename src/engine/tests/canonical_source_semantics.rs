#![cfg(feature = "source_default")]

#[cfg(all(
    feature = "compiler",
    feature = "artifact-codec",
    not(feature = "no_std")
))]
#[path = "draft16/kind_interfaces.rs"]
mod kind_interfaces;

use std::fs;
use std::path::PathBuf;

#[cfg(feature = "resident-artifact")]
use mech_core::snapshot::{ReifiedKind, ReifiedTypeDraft};
use mech_core::{
    CanonicalNominalPath, ChangeDetectionPolicy, IntegerInterval, IntegerWidth, OutputConstruction,
    SchemaBody, ShapeRule, ValueData,
};
#[cfg(feature = "resident-artifact")]
use mech_core::{
    FunctionCatalogBuilder, KindExpr, ManagedMemoryBudget, ReactiveInstanceId, ResidentValueRef,
    ValueDataDraft,
};
#[cfg(feature = "resident-artifact")]
use mech_engine::__resident::{
    ActivationFacts, CapturedSignalInput, ResidentActivationOptions, ResidentExternalAdmission,
    activate, activate_with_options,
};
use mech_engine::{
    CANONICAL_SEMANTIC_RULES, CanonicalSemanticDisposition, CanonicalSourceFrontend, SourceValue,
    canonical_semantic_disposition,
};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ExpressionSyntax, ParseConfig, Revision, SyntaxKind,
    SyntaxNode, TextSize, TextSnapshot, VariableDefineSyntax, parse_canonical_document,
};

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn expression(source: &str) -> ExpressionSyntax {
    let parsed = mech_syntax::document::parse_canonical_document(
        TextSnapshot::new(DocumentId(0x540), Revision(4), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean(), "{source:?}");
    let syntax = find(parsed.syntax(), SyntaxKind::Expression)
        .and_then(ExpressionSyntax::cast)
        .expect("canonical Expression");
    assert_eq!(syntax.syntax().range(), parsed.source.full_range());
    syntax
}

fn recovered_expression(source: &str) -> ExpressionSyntax {
    let parsed = mech_syntax::document::parse_canonical_document(
        TextSnapshot::new(DocumentId(0x540), Revision(4), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(!parsed.is_strictly_clean(), "{source:?}");
    let syntax = find(parsed.syntax(), SyntaxKind::Expression)
        .and_then(ExpressionSyntax::cast)
        .expect("recovered Expression");
    syntax
}

fn definition(source: &str) -> VariableDefineSyntax {
    let parsed = mech_syntax::document::parse_canonical_document(
        TextSnapshot::new(DocumentId(0x540), Revision(4), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean(), "{source:?}");
    let syntax = find(parsed.syntax(), SyntaxKind::VariableDefine)
        .and_then(VariableDefineSyntax::cast)
        .expect("canonical VariableDefine");
    assert_eq!(syntax.syntax().range(), parsed.source.full_range());
    syntax
}

fn find(node: SyntaxNode, kind: SyntaxKind) -> Option<SyntaxNode> {
    if node.kind() == kind {
        return Some(node);
    }
    node.children().find_map(|child| find(child, kind))
}

fn document(source: &str) -> DocumentSyntax {
    let snapshot = parse_canonical_document(
        TextSnapshot::new(DocumentId(0x541), Revision(5), source).unwrap(),
        ParseConfig::default(),
    );
    DocumentSyntax::cast(snapshot.syntax()).expect("canonical Document")
}

#[test]
fn root_state_mutations_include_mutable_definitions_and_destructures() {
    let names = CanonicalSourceFrontend
        .root_state_mutation_names(&document(
            "~counter := 0\nordinary := 1\n(left, right) := (2, 3)\ncounter += 1\n",
        ))
        .unwrap();
    assert_eq!(
        names,
        ["counter", "left", "right"]
            .into_iter()
            .map(str::to_owned)
            .collect()
    );
}

fn nominal_origin() -> CanonicalNominalPath {
    CanonicalNominalPath::new(vec!["mech-test".to_owned(), "canonical-source".to_owned()]).unwrap()
}

#[cfg(feature = "resident-artifact")]
fn execute_document<'a>(
    source: &str,
    turns: impl IntoIterator<Item = (Vec<ResidentValueRef<'a>>, ValueDataDraft)>,
) {
    execute_document_with_output_parameters(source, turns, None);
}

#[cfg(feature = "resident-artifact")]
fn execute_document_with_output_parameters<'a>(
    source: &str,
    turns: impl IntoIterator<Item = (Vec<ResidentValueRef<'a>>, ValueDataDraft)>,
    expected_parameters: Option<&[u64]>,
) {
    let compiled = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(&document(source), &nominal_origin())
        .unwrap_or_else(|error| panic!("canonical document did not compile: {error:?}"));
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut source_instance = activate(
        ReactiveInstanceId::new(0x540, 1),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    let mut decoded_instance = activate(
        ReactiveInstanceId::new(0x540, 2),
        &decoded,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    for (values, expected) in turns {
        for instance in [&mut source_instance, &mut decoded_instance] {
            assert_eq!(values.len(), instance.plan.inputs.len());
            let captured = values
                .iter()
                .copied()
                .zip(instance.plan.inputs.iter())
                .map(|(value, input)| CapturedSignalInput {
                    slot: input.slot,
                    value,
                })
                .collect::<Vec<_>>();
            instance.turn(&captured).unwrap();
            let output = instance.copied_output(0).unwrap();
            assert_eq!(output.schema_key(), instance.plan.outputs[0].schema_key);
            let parameters = expected_parameters
                .unwrap_or_else(|| instance.plan.outputs[0].shape.parameter_values());
            assert_eq!(output.shape().parameter_values(), parameters, "{source}");
            assert_eq!(output.canonical_data_draft().unwrap(), expected);
        }
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn sequence_annotations_collect_runtime_sized_set_algebra_results() {
    for (operator, right, expected) in [
        ("∖", "[2u64 4u64]", vec![1, 3]),
        ("∖", "[1u64 2u64 3u64]", vec![]),
        ("∪", "[2u64 4u64]", vec![1, 2, 3, 4]),
        ("∩", "[2u64 4u64]", vec![2]),
    ] {
        let source = format!(
            "left<{{u64}}> := [3u64 1u64 2u64 1u64]\nright<{{u64}}> := {right}\n\
             result<[u64]> := left {operator} right\nresult\n"
        );
        let expected_parameters = [expected.len() as u64];
        let expected = ValueDataDraft::Matrix(
            expected.into_iter().map(ValueDataDraft::U64).collect(),
        );
        execute_document_with_output_parameters(
            &source,
            [(Vec::new(), expected)],
            Some(&expected_parameters),
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn infix_logic_dispatches_by_scalar_operand_kind() {
    for (expr, expected) in [
        ("14u64 ∧ 11u64 ∧ 7u64 ∧ 3u64", 2),
        ("9223372036854775809u64 ∧ 9223372036854775808", 1u64 << 63),
        ("255 ∧ 257u64", 1),
        ("8u64 ∨ 5", 13),
        ("12u64 ⊕ 10u64", 6),
        ("(12u64 && 10u64) || (7u64 ^^ 3u64)", 12),
    ] {
        execute_document(expr, [(Vec::new(), ValueDataDraft::U64(expected))]);
    }
    for (expr, expected) in [
        ("true ∧ false", false),
        ("true ∨ false", true),
        ("true ⊕ true", false),
    ] {
        execute_document(expr, [(Vec::new(), ValueDataDraft::Bool(expected))]);
    }
}

#[test]
fn infix_logic_rejects_mixed_kinds_and_floats() {
    for expr in ["true ∧ 1u64", "0u64 ∨ false", "1.5 ⊕ 2u64", "1 ∧ 2"] {
        assert!(
            CanonicalSourceFrontend.compile_expression(&expression(expr)).is_err(),
            "{expr}"
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn unsigned_matrix_operators_contextualize_bare_integers() {
    for expression in ["6 * xs", "xs * 6"] {
        let source = format!("xs := [1u64 2u64]\n{expression}\n");
        execute_document(
            &source,
            [(
                Vec::new(),
                ValueDataDraft::Matrix(Box::new([
                    ValueDataDraft::U64(6),
                    ValueDataDraft::U64(12),
                ])),
            )],
        );
    }
    execute_document(
        "xs := [0u64 1u64]\nxs == 0\n",
        [(
            Vec::new(),
            ValueDataDraft::Matrix(Box::new([
                ValueDataDraft::Bool(true),
                ValueDataDraft::Bool(false),
            ])),
        )],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn logical_selection_uses_population_as_its_extent() {
    for (mask, expected) in [
        ("[true; false; true]", vec![1, 3]),
        ("[false; false; false]", vec![]),
        ("xs > 1u64", vec![2, 3]),
    ] {
        let source = format!(
            "n := 2u64 + 1u64\nxs := 1u64..=n\nxs[{mask}]\n"
        );
        let expected_parameters = [expected.len() as u64];
        let expected = ValueDataDraft::Matrix(
            expected.into_iter().map(ValueDataDraft::U64).collect(),
        );
        execute_document_with_output_parameters(
            &source,
            [(Vec::new(), expected)],
            Some(&expected_parameters),
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn comprehensions_can_generate_directly_from_floating_point_ranges() {
    for (range, expected) in [
        ("1..3", vec![1.0, 2.0]),
        ("1..=3", vec![1.0, 2.0, 3.0]),
        ("1.0..0.5..2.0", vec![1.0, 1.5]),
        ("1.0..0.5..=2.0", vec![1.0, 1.5, 2.0]),
    ] {
        let source = format!("[i | i <- {range}]\n");
        let expected = ValueDataDraft::Matrix(
            expected
                .into_iter()
                .map(mech_core::snapshot::F64Bits::from_f64)
                .map(ValueDataDraft::F64)
                .collect(),
        );
        execute_document(&source, [(Vec::new(), expected)]);
    }
    execute_document(
        "([i | i <- 1..=3])[1]\n",
        [(Vec::new(), ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(1.0)))],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn unsigned_set_comprehensions_deduplicate_exact_keys() {
    let values = "[9007199254740993u64 2u64 9007199254740992u64 2u64 0u64]";
    let elements = [2, 9_007_199_254_740_992, 9_007_199_254_740_993];
    execute_document(
        &format!("{{id | id <- {values}, id > 0u64}}\n"),
        [(
            Vec::new(),
            ValueDataDraft::Set(elements.into_iter().map(ValueDataDraft::U64).collect()),
        )],
    );
    execute_document(
        "{id | id <- [1u64 3u64], id == 2u64}\n",
        [(Vec::new(), ValueDataDraft::Set(Box::new([])))],
    );
    execute_document(
        &format!(
            "collect(xs<[u64]>) => output<{{u64}}> :=\n  \
             output := {{id | id <- xs, id > 0u64}}.\ncollect({values})\n"
        ),
        [(
            Vec::new(),
            ValueDataDraft::Set(elements.into_iter().map(ValueDataDraft::U64).collect()),
        )],
    );
}

#[test]
fn typed_document_compiles_definition_and_expression_units_in_source_order() {
    let document = document("answer := 40 + 2\nanswer\n");
    let compiled = CanonicalSourceFrontend
        .compile_document(&document)
        .expect("clean canonical document semantics");
    assert_eq!(compiled.program().outputs.len(), 1);
    assert_eq!(compiled.program().nodes.len(), 1);
    assert_eq!(compiled.source_map().nodes[0].operation, "math/add");
    assert_eq!(
        compiled.source_map().outputs[0].document,
        document.syntax().source().document()
    );
    compiled
        .compile_artifact()
        .expect("canonical document produces an artifact");
}

#[cfg(all(feature = "resident-artifact", feature = "string", feature = "tuple"))]
#[test]
fn canonical_live_tuple_pack_stages_complete_payloads_across_growth_and_shrink() {
    let payloads = [
        vec!["old".to_owned()],
        vec!["a substantially larger reactive tuple payload".to_owned()],
        vec!["new".to_owned()],
    ];
    execute_document(
        "(signal<string>, true)\n",
        payloads.iter().map(|values| {
            (
                vec![ResidentValueRef::String(values)],
                ValueDataDraft::Tuple(
                    vec![
                        ValueDataDraft::String(values[0].clone()),
                        ValueDataDraft::Bool(true),
                    ]
                    .into_boxed_slice(),
                ),
            )
        }),
    );
}

#[test]
fn interactive_ans_requires_a_preceding_value() {
    let error =
        match CanonicalSourceFrontend.compile_document(&document("-- result: {ans}\n1 + 1\n")) {
            Ok(_) => panic!("ans must not resolve from a later statement"),
            Err(error) => error,
        };
    assert_eq!(error.code, "source-semantics/missing-preceding-answer");
    assert!(error.message.contains("preceding interactive value"));
}

#[test]
fn document_kind_aliases_and_enum_variants_share_the_canonical_type_environment() {
    let alias = CanonicalSourceFrontend
        .compile_document(&document("<count> := <u8>\nx<count> := 1\nx\n"))
        .unwrap();
    assert!(matches!(
        alias
            .schemas()
            .get(alias.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::UnsignedInteger(IntegerWidth::W8)
    ));
    alias.compile_artifact().unwrap();

    let shaped_alias = CanonicalSourceFrontend
        .compile_document(&document("<row> := <[f64]>\nx<row> := [1 2]\nx\n"))
        .expect("an open matrix alias specializes at each use");
    shaped_alias.compile_artifact().unwrap();

    for source in [
        "<event> := :idle | :busy\nvalue<*> := :idle\nvalue\n",
        "<event> := :idle | :busy\nvalue<event?> := :idle\nvalue\n",
    ] {
        CanonicalSourceFrontend
            .compile_document_with_nominal_origin(&document(source), &nominal_origin())
            .unwrap_or_else(|error| panic!("permissive enum context {source:?}: {error:?}"))
            .compile_artifact()
            .unwrap();
    }

    let enumeration = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document("<color> := Red | Green\nx := :Red\nx\n"),
            &nominal_origin(),
        )
        .unwrap();
    let schema = enumeration
        .schemas()
        .get(enumeration.program().outputs[0].schema)
        .unwrap();
    let SchemaBody::Enum { variants, .. } = schema.body() else {
        panic!("declared enum output")
    };
    assert_eq!(
        variants
            .iter()
            .map(|variant| variant.name.as_str())
            .collect::<Vec<_>>(),
        ["Red", "Green"]
    );
    let artifact = enumeration.compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    assert_eq!(
        mech_engine::decode_program_artifact_bytecode_v1(&bytes)
            .unwrap()
            .revision(),
        artifact.revision()
    );

    let source = document("<color> := :red | :blue\nvalue := :red\nvalue\n");
    let compile_in = |package: &str, module: &str| {
        let origin =
            CanonicalNominalPath::new(vec![package.to_owned(), module.to_owned()]).unwrap();
        let compiled = CanonicalSourceFrontend
            .compile_document_with_nominal_origin(&source, &origin)
            .unwrap();
        let schema = compiled
            .schemas()
            .get(compiled.program().outputs[0].schema)
            .unwrap();
        let SchemaBody::Enum { key, .. } = schema.body() else {
            panic!("declared enum output");
        };
        *key
    };
    assert_ne!(
        compile_in("first-package", "colors"),
        compile_in("second-package", "colors")
    );
    assert_ne!(
        compile_in("first-package", "colors"),
        compile_in("first-package", "other")
    );
    assert_eq!(
        CanonicalSourceFrontend
            .compile_document(&source)
            .err()
            .expect("enum declarations require defining provenance")
            .code,
        "source-semantics/nominal-origin-required"
    );
}

#[test]
fn literal_owned_enum_annotation_conforms_to_optional_kind() {
    let source = "<event> := :idle | :busy\nvalue := :idle<event?>\nvalue\n";
    let compiled = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(&document(source), &nominal_origin())
        .expect("annotated enum atom conforms to its optional kind");
    assert!(matches!(
        compiled
            .schemas()
            .get(compiled.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Option(_)
    ));
    compiled.compile_artifact().unwrap();
}

#[test]
fn contextual_enum_atom_match_pattern_conforms_to_optional_scrutinee() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<event> := :idle | :busy\n\
                 value<event?> := :idle\n\
                 result := value? | :idle => 1 | * => 0.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("the contextual enum atom is wrapped to match the optional scrutinee")
        .compile_artifact()
        .unwrap();
}

#[cfg(feature = "resident-artifact")]
#[test]
fn contextual_enum_atom_match_pattern_executes_after_artifact_roundtrip() {
    execute_document(
        "<event> := :idle | :busy\n\
         value<event?> := :idle\n\
         result := value? | :idle => true | * => false.\n\
         result\n",
        [(vec![], ValueDataDraft::Bool(true))],
    );
}

#[test]
fn duplicate_parameters_are_rejected_before_the_first_call() {
    for tail in ["2.0", "bad(1u8,2u8)"] {
        let source = format!("bad(x<u8>, x<u8>) => <u8> := x.\nvalue := {tail}\nvalue\n");
        let error = CanonicalSourceFrontend
            .compile_document(&document(&source))
            .err()
            .expect("a duplicate parameter must not require invocation");
        assert_eq!(error.code, "source-semantics/duplicate-function-parameter");
        assert!(
            error.message.contains("duplicate parameter 'x'"),
            "{error:?}"
        );
    }
}

#[test]
fn unused_invalid_kind_declaration_fails_at_declaration() {
    let error = CanonicalSourceFrontend
        .compile_document(&document("<bad> := <{a<u8>,a<bool>}>\nvalue := 1\nvalue\n"))
        .err()
        .expect("duplicate record fields are invalid even when the alias is unused");
    assert_eq!(error.code, "source-semantics/invalid-kind-declaration");
}

#[test]
fn declared_scalar_aliases_type_literal_values_and_negation() {
    for source in [
        "<count> := <u8>\nx := 1<count>\nx\n",
        "<flag> := <bool>\nx := true<flag>\nx\n",
        "<word> := <string>\nx := \"hi\"<word>\nx\n",
        "<signed> := <i8>\nx := -1<signed>\nx\n",
    ] {
        CanonicalSourceFrontend
            .compile_document(&document(source))
            .unwrap_or_else(|error| panic!("declared literal alias {source:?}: {error:?}"))
            .compile_artifact()
            .unwrap();
    }
}

#[test]
fn declared_scalar_aliases_type_kind_extent_literals() {
    let source = "<count> := <u8>\n<row> := <[f64]:1<count>,3>\n<group> := <{u8}:2<count>>\n<ledger> := <|value<u8>|:2<count>>\nvalue := 1\nvalue\n";
    CanonicalSourceFrontend
        .compile_document(&document(source))
        .expect("declared integer alias is valid in matrix, set, and table extents")
        .compile_artifact()
        .unwrap();
}

#[test]
fn canonical_kind_values_preserve_open_axes_and_identity_kinds() {
    for (source, expected_axes, expected_kind) in [
        ("<[u8]>", 2, None),
        ("<[u8]:1,_>", 1, None),
        ("<[u8]:_,1>", 1, None),
        ("<{u8:f64}>", 1, None),
        ("<{u8}>", 1, None),
        ("<|a<u8>|>", 1, None),
        ("<id>", 0, Some(mech_core::KindExpr::Id)),
        ("<ix>", 0, Some(mech_core::KindExpr::Index)),
    ] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        let SourceValue::Constant(id) = compiled.program().outputs[0].source else {
            panic!("{source}: expected a constant kind value")
        };
        let ValueData::Type(mech_core::snapshot::ReifiedType::Kind(kind)) =
            compiled.constants().get(id).unwrap().data()
        else {
            panic!("{source}: expected a reified kind")
        };
        let (kind, dimensions, _) = kind.decoded_closed_kind().unwrap();
        assert_eq!(dimensions.len(), expected_axes, "{source}");
        if let Some(expected_kind) = expected_kind {
            assert_eq!(kind, expected_kind, "{source}");
        }
    }
}

#[test]
fn matrix_annotations_keep_fixed_axes_next_to_extent_holes() {
    for (source, fixed_axis) in [("matrix<[u8]:1,_>", 0), ("matrix<[u8]:_,1>", 1)] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source}: {error}"));
        let schema = compiled
            .schemas()
            .get(compiled.program().inputs[0].schema)
            .unwrap();
        let SchemaBody::Matrix { dimensions, .. } = schema.body() else {
            panic!("{source} did not produce a matrix schema");
        };
        assert_eq!(dimensions.len(), 2);
        assert_eq!(dimensions[fixed_axis], mech_core::DimensionExpr::Constant(1));
        assert!(matches!(
            dimensions[1 - fixed_axis],
            mech_core::DimensionExpr::Parameter(_)
        ));
        assert_eq!(schema.dimension_parameters().len(), 1);
        compiled.compile_artifact().unwrap();
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_enum_kind_values_reify_the_nominal_kind() {
    let compiled = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document("<color> := :red | :blue\n<color>\n"),
            &nominal_origin(),
        )
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for program in [&artifact, &decoded] {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 3),
            program,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        instance.turn(&[]).unwrap();
        let ValueDataDraft::Type(ReifiedTypeDraft::CanonicalKind(bytes)) = instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap()
        else {
            panic!("declared enum kind must produce a canonical kind value");
        };
        let reified = ReifiedKind::from_canonical_bytes(bytes).unwrap();
        let (kind, dimensions, _) = reified.decoded_closed_kind().unwrap();
        assert!(matches!(kind, KindExpr::Enum(_)));
        assert!(dimensions.is_empty());
    }
}

#[test]
fn contextual_and_qualified_enum_atoms_resolve_exact_nominal_kinds() {
    let contextual = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<first> := :none | :some<f64>\n\
             <second> := :none | :other<f64>\n\
             value<first> := :none\n\
             value\n",
            ),
            &nominal_origin(),
        )
        .unwrap();
    let contextual_schema = contextual
        .schemas()
        .get(contextual.program().outputs[0].schema)
        .unwrap();
    assert!(matches!(contextual_schema.body(), SchemaBody::Enum { .. }));
    contextual.compile_artifact().unwrap();

    let qualified = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document("<color> := :red | :green\nvalue<color> := :color/red\nvalue\n"),
            &nominal_origin(),
        )
        .unwrap();
    let qualified_schema = qualified
        .schemas()
        .get(qualified.program().outputs[0].schema)
        .unwrap();
    assert!(matches!(qualified_schema.body(), SchemaBody::Enum { .. }));
    qualified.compile_artifact().unwrap();
}

#[cfg(feature = "resident-artifact")]
#[test]
fn qualified_nominal_atoms_without_enum_context_retain_their_paths() {
    for source in [":foo/bar", ":foo/bar(1)"] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source}: {error}"));
        compiled.compile_artifact().unwrap();
        let schema = compiled
            .schemas()
            .get(compiled.program().outputs[0].schema)
            .unwrap();
        match source {
            ":foo/bar" => assert!(matches!(schema.body(), SchemaBody::Atom(_))),
            _ => assert!(matches!(schema.body(), SchemaBody::Tuple(_))),
        }
    }

    let compiled = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document("<foo> := <u8>\n:foo/bar\n"),
            &nominal_origin(),
        )
        .unwrap();
    compiled.compile_artifact().unwrap();
    let schema = compiled
        .schemas()
        .get(compiled.program().outputs[0].schema)
        .unwrap();
    assert!(matches!(schema.body(), SchemaBody::Atom(_)));
}

#[cfg(feature = "resident-artifact")]
#[test]
fn payload_free_enum_match_arms_lower_as_nominal_structural_patterns() {
    execute_document(
        "<event> := :idle | :timeout\n\
         value<event> := :timeout\n\
         result := value?\n\
           | :timeout => true\n\
           | * => false.\n\
         result\n",
        [(vec![], ValueDataDraft::Bool(true))],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn complete_enum_variant_arms_are_exhaustive_without_a_wildcard() {
    execute_document(
        "<event> := :idle | :timeout\n\
         value<event> := :timeout\n\
         result := value?\n\
           | :idle => false\n\
           | :timeout => true.\n\
         result\n",
        [(vec![], ValueDataDraft::Bool(true))],
    );
}

#[test]
fn refutable_enum_payload_arm_does_not_complete_variant_coverage() {
    let source = "<choice> := :some<f64> | :none\n\
                  value<choice> := :choice/none\n\
                  result := value?\n\
                    | :some(0) => 1\n\
                    | :none => 0.\n\
                  result\n";
    let error = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(&document(source), &nominal_origin())
        .err()
        .expect("a payload literal leaves the variant partly uncovered");
    assert_eq!(error.code, "source-semantics/non-exhaustive-match");
}

#[test]
fn narrowed_dynamic_enum_payload_binding_does_not_complete_variant_coverage() {
    let source = "<event> := :data<*>\n\
                  value<event> := :data(true)\n\
                  result := value?\n\
                    | :data(x<f64>) => x.\n\
                  result\n";
    let error = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(&document(source), &nominal_origin())
        .err()
        .expect("a typed binding cannot cover other Dynamic payload schemas");
    assert_eq!(error.code, "source-semantics/non-exhaustive-match");
}

#[test]
fn exact_enum_payload_binding_completes_variant_coverage() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<event> := :data<f64>\n\
                 value<event> := :data(1)\n\
                 result := value? | :data(x) => x.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("an exact payload binding covers the enum variant")
        .compile_artifact()
        .unwrap();
}

#[test]
fn exact_fixed_array_enum_payload_pattern_completes_variant_coverage() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<event> := :data<[f64]:1,2>\n\
                 value<event> := :data([1 2])\n\
                 result := value? | :data([*, *]) => true.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("an exact fixed array payload pattern covers the enum variant")
        .compile_artifact()
        .unwrap();
}

#[test]
fn fixed_array_rest_enum_payload_pattern_completes_variant_coverage() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<event> := :data<[f64]:1,2>\n\
                 value<event> := :data([1 2])\n\
                 result := value? | :data([*, ...]) => true.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("an irrefutable rest payload pattern covers the fixed enum variant")
        .compile_artifact()
        .unwrap();
}

#[test]
fn fixed_array_named_rest_keeps_turn_shape_and_completes_variant_coverage() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<event> := :data<[f64]:1,3>\n\
                 value<event> := :data([1 2 3])\n\
                 result := value? | :data([head | rest]) => head.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("a turn-shaped named rest binding covers the fixed enum payload")
        .compile_artifact()
        .unwrap();
}

#[test]
fn fixed_array_rest_preserves_its_residual_extent_for_nested_patterns() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<event> := :data<[f64]:1,3>\n\
                 value<event> := :data([1 2 3])\n\
                 result := value? | :data([* | [*, *]]) => true.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("the fixed parent determines the nested rest pattern's exact extent")
        .compile_artifact()
        .unwrap();
}

#[test]
fn singleton_enum_payload_pattern_completes_outer_variant_coverage() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<inner> := :only\n\
                 <outer> := :wrap<inner>\n\
                 value<outer> := :wrap(:only)\n\
                 result := value? | :wrap(:only) => true.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("the sole nested enum variant is irrefutable")
        .compile_artifact()
        .unwrap();
}

#[test]
fn enum_payload_coverage_combines_across_match_arms() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<inner> := :left | :right\n\
                 <outer> := :wrap<inner>\n\
                 value<outer> := :wrap(:left)\n\
                 result := value?\n\
                   | :wrap(:left) => 1\n\
                   | :wrap(:right) => 2.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("all nested enum variants collectively cover the outer payload")
        .compile_artifact()
        .unwrap();
}

#[test]
fn boolean_payload_coverage_combines_across_match_arms() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<outer> := :wrap<bool>\n\
                 value<outer> := :wrap(true)\n\
                 result := value?\n\
                   | :wrap(true) => 1\n\
                   | :wrap(false) => 2.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("both Boolean literals collectively cover the outer payload")
        .compile_artifact()
        .unwrap();
}

#[test]
fn tuple_payload_coverage_combines_as_a_finite_product() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<outer> := :wrap<(bool,bool)>\n\
                 value<outer> := :wrap((true,false))\n\
                 result := value?\n\
                   | :wrap((true,*)) => 1\n\
                   | :wrap((false,*)) => 2.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("the tuple arms collectively cover the Boolean product")
        .compile_artifact()
        .unwrap();
}

#[test]
fn tuple_payload_coverage_preserves_field_correlations() {
    let error = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<outer> := :wrap<(bool,bool)>\n\
                 value<outer> := :wrap((true,false))\n\
                 result := value?\n\
                   | :wrap((true,true)) => 1\n\
                   | :wrap((false,false)) => 2.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .err()
        .expect("diagonal tuple cases leave two Boolean combinations uncovered");
    assert_eq!(error.code, "source-semantics/non-exhaustive-match");
}

#[test]
fn fixed_matrix_payload_coverage_combines_as_a_finite_product() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<outer> := :wrap<[bool]:1,1>\n\
                 value<outer> := :wrap([true])\n\
                 result := value?\n\
                   | :wrap([true]) => 1\n\
                   | :wrap([false]) => 2.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("the fixed matrix arms collectively cover the Boolean product")
        .compile_artifact()
        .unwrap();
}

#[test]
fn fixed_matrix_rest_coverage_combines_without_enumerating_the_tail() {
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<outer> := :wrap<[bool]:1,2>\n\
                 value<outer> := :wrap([true false])\n\
                 result := value?\n\
                   | :wrap([true, ...]) => 1\n\
                   | :wrap([false, ...]) => 2.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .expect("the fixed matrix prefix cases cover every finite tail")
        .compile_artifact()
        .unwrap();
}

#[test]
fn fixed_matrix_payload_coverage_preserves_element_correlations() {
    let error = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<outer> := :wrap<[bool]:1,2>\n\
                 value<outer> := :wrap([true false])\n\
                 result := value?\n\
                   | :wrap([true true]) => 1\n\
                   | :wrap([false false]) => 2.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .err()
        .expect("diagonal matrix cases leave two Boolean sequences uncovered");
    assert_eq!(error.code, "source-semantics/non-exhaustive-match");
}

#[cfg(feature = "resident-artifact")]
#[test]
fn optional_enum_payload_pattern_binds_after_artifact_roundtrip() {
    execute_document(
        "<event> := :data<f64> | :idle\n\
         value<event?> := :data(3)\n\
         result := value? | :data(x) => x | * => 0.\n\
         result\n",
        [(
            vec![],
            ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(3.0)),
        )],
    );
    for value in [":idle", "_"] {
        execute_document(
            &format!(
                "<event> := :data<f64> | :idle\n\
                 value<event?> := {value}\n\
                 result := value? | :data(x) => x | * => 0.\n\
                 result\n"
            ),
            [(
                vec![],
                ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(0.0)),
            )],
        );
    }
}

#[test]
fn partial_finite_payload_coverage_remains_non_exhaustive() {
    let error = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<inner> := :left | :right\n\
                 <outer> := :wrap<inner>\n\
                 value<outer> := :wrap(:left)\n\
                 result := value? | :wrap(:left) => 1.\n\
                 result\n",
            ),
            &nominal_origin(),
        )
        .err()
        .expect("one nested enum variant leaves the outer payload uncovered");
    assert_eq!(error.code, "source-semantics/non-exhaustive-match");
}

#[test]
fn bare_enum_comprehension_pattern_uses_generator_element_schema() {
    let source = "<first> := :idle | :busy\n\
                  <second> := :idle | :done\n\
                  values := [:first/idle :first/busy]\n\
                  result := [true | :idle <- values]\n\
                  result\n";
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(&document(source), &nominal_origin())
        .expect("the generator element selects the first enum's idle variant")
        .compile_artifact()
        .unwrap();
}

#[test]
fn declared_annotations_in_comprehension_binding_prepasses_use_the_document_environment() {
    CanonicalSourceFrontend
        .compile_document(&document(
            "<count> := <u8>\n\
             values := [1u8 2u8]\n\
             result := [x | x<count> <- values]\n\
             result\n",
        ))
        .unwrap()
        .compile_artifact()
        .unwrap();
}

#[cfg(feature = "resident-artifact")]
#[test]
fn forward_comprehension_clauses_bind_and_guard_before_lookup() {
    execute_document(
        r###"
rows := ["##" "#"]
height := 2u64
widths := [2u64 1u64]
cells := [x |
  row := rows[y]
  width := widths[y]
  x <- 1..=(width + 1)
  y <- 1..=(height + 1)
  y <= height
  x <= width
  row[x] == "#"
]
cells[1] + cells[2] + cells[3]
"###,
        [(Vec::new(), ValueDataDraft::U64(4))],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn comprehension_forward_bindings_keep_an_existing_outer_value_visible() {
    execute_document(
        "x := 7u64\nvalues := [1u64 2u64]\nresult := [capture | capture := x, x <- values]\nresult[1] + result[2]\n",
        [(Vec::new(), ValueDataDraft::U64(14))],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn nested_forward_bindings_do_not_create_enclosing_dependencies() {
    execute_document(
        "counts := [2u64 1u64]\n\
         out := [limit | word <- [letter | letter <- 1..=limit, limit <- counts], limit := word + 1]\n\
         out[1] + out[2] + out[3]\n",
        [(Vec::new(), ValueDataDraft::U64(7))],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn nested_forward_bindings_keep_an_enclosing_capture_visible() {
    execute_document(
        "counts := [2u64 1u64]\n\
         out := [word | limit := max, word <- [letter | letter <- 1..=limit, limit <- counts], max <- [3u64]]\n\
         out[5] + out[6]\n",
        [(Vec::new(), ValueDataDraft::U64(6))],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn nested_generator_source_can_capture_an_enclosing_name_it_binds() {
    execute_document(
        "counts := [2u64 1u64]\n\
         out := [word | word <- [x | x <- x], x := counts]\n\
         out[1] + out[2]\n",
        [(Vec::new(), ValueDataDraft::U64(3))],
    );
}

#[test]
fn comprehension_reports_a_forward_dependency_cycle() {
    let error = CanonicalSourceFrontend
        .compile_document(&document("result := [x | x <- y, y <- x]\nresult\n"))
        .err()
        .expect("a cycle cannot produce the first generator source");
    assert_eq!(error.code, "source-semantics/cyclic-comprehension-qualifiers");
}

#[test]
fn enum_payload_patterns_retain_nominal_identity_through_bytecode() {
    let compiled = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(
                "<color> := :red<f64> | :green<f64>\n\
             my-color<color> := :red(300)\n\
             result := my-color?\n\
               | :red(x), x > 100 => x\n\
               | * => 0.\n\
             result\n",
            ),
            &nominal_origin(),
        )
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let match_node = artifact
        .nodes()
        .iter()
        .find_map(|node| match &node.body {
            mech_engine::ExecutableNodeBody::Match(control) => Some(control),
            _ => None,
        })
        .expect("enum source retains canonical match control");
    assert!(matches!(
        &match_node.arms[0].pattern,
        mech_engine::MatchPattern::Structural(mech_engine::CollectionPattern::Enum {
            ordinal: 0,
            payload: Some(_),
        })
    ));
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let decoded_match = decoded
        .nodes()
        .iter()
        .find_map(|node| match &node.body {
            mech_engine::ExecutableNodeBody::Match(control) => Some(control),
            _ => None,
        })
        .expect("decoded enum match control");
    assert_eq!(decoded_match, match_node);
}

#[cfg(feature = "resident-artifact")]
#[test]
fn qualified_enum_payload_pattern_matches_its_declared_variant() {
    execute_document(
        "<color> := :red<f64> | :green<f64>\n\
         value<color> := :color/red(3)\n\
         result := value?\n\
           | :color/red(x) => x\n\
           | * => 0.\n\
         result\n",
        [(
            vec![],
            ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(3.0)),
        )],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn dynamic_enum_payloads_wrap_constant_and_live_values() {
    let samples = [
        (
            "<event> := :data<*>\nvalue<event> := :data(1)\nvalue\n",
            None,
        ),
        (
            "<event> := :data<*>\nvalue<event> := :data(signal<f64>)\nvalue\n",
            Some(7.0),
        ),
    ];
    for (source, input) in samples {
        let compiled = CanonicalSourceFrontend
            .compile_document_with_nominal_origin(&document(source), &nominal_origin())
            .unwrap_or_else(|error| panic!("dynamic enum {source:?}: {error:?}"));
        let artifact = compiled.compile_artifact().unwrap();
        let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let sample = [input.unwrap_or_default()];
        for artifact in [&artifact, &decoded] {
            let mut instance = activate(
                ReactiveInstanceId::new(0x540, 8),
                artifact,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            let captured = input
                .map(|_| CapturedSignalInput {
                    slot: instance.plan.inputs[0].slot,
                    value: ResidentValueRef::F64(&sample),
                })
                .into_iter()
                .collect::<Vec<_>>();
            instance.turn(&captured).unwrap();
            let output = instance.copied_output(0).unwrap();
            let ValueData::Enum(enumeration) = output.data() else {
                panic!("declared enum output");
            };
            assert_eq!(enumeration.ordinal(), 0);
            let Some(ValueData::Dynamic(dynamic)) = enumeration.payload() else {
                panic!("enum payload must carry a Dynamic envelope");
            };
            let Some(value) = dynamic.value() else {
                panic!("dynamic payload must retain its concrete value");
            };
            assert!(
                matches!(value.data(), ValueData::F64(number) if number.to_f64() == input.unwrap_or(1.0))
            );
        }
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn nested_dynamic_option_keeps_the_integer_suffix_after_decoding() {
    let source = "<event> := :data<*>\nvalue<event> := :data(7u16<*?>)\nvalue\n";
    let artifact = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(&document(source), &nominal_origin())
        .unwrap()
        .compile_artifact()
        .unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for program in [&artifact, &decoded] {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 9),
            program,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        instance.turn(&[]).unwrap();
        let output = instance.copied_output(0).unwrap();
        let ValueData::Enum(event) = output.data() else {
            panic!("expected an enum")
        };
        let Some(ValueData::Dynamic(outer)) = event.payload() else {
            panic!("expected a dynamic payload")
        };
        let ValueData::Option(Some(payload)) = outer.value().unwrap().data() else {
            panic!("expected a present option")
        };
        let ValueData::Dynamic(inner) = payload.as_ref() else {
            panic!("expected a dynamic child")
        };
        assert!(matches!(inner.value().unwrap().data(), ValueData::U16(7)));
    }
}

#[test]
fn enum_payloads_materialize_nested_deferred_constants() {
    for source in [
        "<event> := :data<*?>\nvalue<event> := :data(1)\nvalue\n",
        "<event> := :data<*>\nvalue<event> := :data(1<*?>)\nvalue\n",
    ] {
        let compiled = CanonicalSourceFrontend
            .compile_document_with_nominal_origin(&document(source), &nominal_origin())
            .unwrap_or_else(|error| panic!("nested payload {source:?}: {error:?}"));
        let artifact = compiled.compile_artifact().unwrap();
        let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn live_enum_payloads_execute_after_artifact_roundtrip() {
    let first = [3.0];
    let second = [9.0];
    execute_document(
        "<color> := :red<f64> | :green<f64>\n\
         my-color<color> := :red(signal<f64>)\n\
         result := my-color?\n\
           | :red(x) => x + 1\n\
           | * => 0.\n\
         result\n",
        [
            (
                vec![ResidentValueRef::F64(&first)],
                ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(4.0)),
            ),
            (
                vec![ResidentValueRef::F64(&second)],
                ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(10.0)),
            ),
        ],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn live_structural_enum_payload_retains_its_declared_variant() {
    let first = [3.0];
    let second = [9.0];
    let expected = |value| {
        ValueDataDraft::Enum(mech_core::snapshot::EnumDraft {
            ordinal: 1,
            payload: Some(Box::new(ValueDataDraft::Tuple(
                vec![
                    ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(value)),
                    ValueDataDraft::Bool(true),
                ]
                .into_boxed_slice(),
            ))),
        })
    };
    execute_document(
        "<event> := :idle | :point<(f64,bool)>\n\
         value<event> := :point((signal<f64>,true))\n\
         value\n",
        [
            (vec![ResidentValueRef::F64(&first)], expected(3.0)),
            (vec![ResidentValueRef::F64(&second)], expected(9.0)),
        ],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn live_enum_publication_rolls_back_after_managed_allocation_failure() {
    let source = "<event> := :idle | :point<(f64,bool)>\n\
                  value<event> := :point((signal<f64>,true))\n\
                  value\n";
    let compiled = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(&document(source), &nominal_origin())
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let memory_budget = ManagedMemoryBudget::new(8 * 1024 * 1024);
    let mut instance = activate_with_options(
        ReactiveInstanceId::new(0x540, 3),
        &decoded,
        &catalog,
        &ActivationFacts::default(),
        ResidentActivationOptions {
            memory_budget: Some(memory_budget.clone()),
            ..ResidentActivationOptions::default()
        },
    )
    .unwrap();
    let turn = |instance: &mut mech_engine::__resident::ReactiveInstance, value: &[f64]| {
        let inputs = [CapturedSignalInput {
            slot: instance.plan.inputs[0].slot,
            value: ResidentValueRef::F64(value),
        }];
        instance.turn(&inputs)
    };

    turn(&mut instance, &[3.0]).unwrap();
    let published = instance
        .copied_output(0)
        .unwrap()
        .canonical_data_draft()
        .unwrap();
    let published_epoch = instance.published_epoch();

    memory_budget.inject_snapshot_import_failure_after(0);
    assert!(turn(&mut instance, &[9.0]).is_err());
    assert_eq!(instance.published_epoch(), published_epoch);
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        published
    );

    turn(&mut instance, &[9.0]).unwrap();
    let ValueData::Enum(value) = instance.copied_output(0).unwrap().data().clone() else {
        panic!("live constructor must publish its nominal enum")
    };
    assert_eq!(value.ordinal(), 1);
    let ValueData::Tuple(payload) = value.payload().unwrap() else {
        panic!("point payload must remain structural")
    };
    assert!(
        matches!(payload.as_ref(), [ValueData::F64(value), ValueData::Bool(true)] if value.to_f64() == 9.0)
    );
}

#[test]
fn document_type_environment_rejects_duplicates_cycles_and_unknown_kinds() {
    for (source, code) in [
        (
            "1u16⟨u8:1..10⟩",
            "source-semantics/incompatible-literal-kind",
        ),
        (
            "<count> := <u8>\n<count> := <u16>\nx := 1\nx\n",
            "source-semantics/duplicate-kind-declaration",
        ),
        (
            "<left> := <right>\n<right> := <left>\nx := 1\nx\n",
            "source-semantics/cyclic-kind-declaration",
        ),
        (
            "<outer> := <missing>\nx := 1\nx\n",
            "source-semantics/unsupported-kind-annotation",
        ),
        (
            "<color> := Red | Red\nx := 1\nx\n",
            "source-semantics/duplicate-enum-variant",
        ),
        (
            "<u8> := <string>\nx := 1\nx\n",
            "source-semantics/builtin-kind-declaration",
        ),
        (
            "<index> := <u8>\nx := 1\nx\n",
            "source-semantics/builtin-kind-declaration",
        ),
    ] {
        let error = CanonicalSourceFrontend
            .compile_document(&document(source))
            .err()
            .unwrap();
        assert_eq!(error.code, code, "{source}: {error:?}");
    }
}

#[test]
fn pattern_functions_lower_to_ordered_partial_control() {
    for source in [
        "first(n<f64>) => <f64>\n  | n => 42\n  | * => 99.\nfirst(7)\n",
        "plus(x<f64>, y<f64>) => <f64>\n  | (x, y) => x + y.\nplus(y: 2, x: 40)\n",
        "only-zero(n<f64>) => <f64>\n  | 0 => 42.\nonly-zero(0)\n",
        "twice(n<f64>) => <f64>\n  | n => n * 2.\ntwice([1 2 3; 4 5 6])\n",
        "positive(n<f64>) => <bool>\n  | n => n > 0.\npositive([-1 0 2])\n",
    ] {
        let compiled = CanonicalSourceFrontend
            .compile_document(&document(source))
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
        let artifact = compiled.compile_artifact().unwrap();
        let control = artifact
            .nodes()
            .iter()
            .find_map(|node| match &node.body {
                mech_engine::ExecutableNodeBody::Match(control) => Some(control),
                mech_engine::ExecutableNodeBody::Comprehension(control) => {
                    control.steps.iter().find_map(|step| match step {
                        mech_engine::ComprehensionStep::Operation(operation) => {
                            match &operation.body {
                                mech_engine::ControlOperationBody::Match(control) => Some(control),
                                _ => None,
                            }
                        }
                        _ => None,
                    })
                }
                _ => None,
            })
            .expect("pattern function call lowers to match control");
        assert!(control.partial);
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        assert_eq!(decoded.revision(), artifact.revision());
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn pattern_functions_apply_per_matrix_element_and_preserve_source_shape() {
    let source = "classify(n<f64>) => <f64>\n\
                    | 0 => 1\n\
                    | n => n.\n\
                  result := classify([0 2; 0 3])\n\
                  result\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let output = artifact
        .schemas()
        .get(artifact.outputs()[0].schema)
        .unwrap();
    assert!(matches!(
        output.body(),
        SchemaBody::Matrix { dimensions, .. }
            if dimensions.as_ref()
                == [
                    mech_core::DimensionExpr::Constant(2),
                    mech_core::DimensionExpr::Constant(2),
                ]
    ));
    execute_document(
        source,
        [(
            Vec::new(),
            ValueDataDraft::Matrix(
                [1.0, 2.0, 1.0, 3.0]
                    .into_iter()
                    .map(|value| ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(value)))
                    .collect(),
            ),
        )],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn pattern_function_lifts_conform_each_collection_element() {
    let function = "twice(n<f64>) => <f64>\n\
                    | n => n * 2.\n";
    execute_document(
        &format!("{function}twice([1<u8> 2<u8>])\n"),
        [(
            Vec::new(),
            ValueDataDraft::Matrix(
                [2.0, 4.0]
                    .into_iter()
                    .map(|value| ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(value)))
                    .collect(),
            ),
        )],
    );
    execute_document(
        &format!("{function}twice({{1<u8>, 2<u8>}})\n"),
        [(
            Vec::new(),
            ValueDataDraft::Set(
                [2.0, 4.0]
                    .into_iter()
                    .map(|value| ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(value)))
                    .collect(),
            ),
        )],
    );
}

#[test]
fn pattern_function_lifts_annotation_compatible_tuple_elements() {
    let source = "classify(x<(*,*)>) => <f64>\n\
                    | (a, b) => 1.\n\
                  classify(signal<[(f64,bool)]>)\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap();
    let schema = compiled
        .schemas()
        .get(compiled.program().outputs[0].schema)
        .unwrap();
    assert!(matches!(
        schema.body(),
        SchemaBody::Matrix { element, .. }
            if matches!(element.as_ref(), SchemaBody::FloatingPoint(_))
    ));
    compiled.compile_artifact().unwrap();
}

#[cfg(feature = "resident-artifact")]
#[test]
fn pattern_function_matrix_parameter_consumes_the_whole_matrix() {
    execute_document(
        "identity(n<[f64]>) => <[f64]>\n\
           | n => n.\n\
         identity([1 2])\n",
        [(
            Vec::new(),
            ValueDataDraft::Matrix(
                [1.0, 2.0]
                    .into_iter()
                    .map(|value| ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(value)))
                    .collect(),
            ),
        )],
    );
}

#[test]
fn pattern_function_lifts_keep_dynamic_collection_shape_ownership() {
    for source in [
        "twice(n<f64>) => <f64>\n  | n => n * 2.\ntwice(signal<[f64]>)\n",
        "positive(n<f64>) => <bool>\n  | n => n > 0.\npositive(signal<{f64}>)\n",
    ] {
        CanonicalSourceFrontend
            .compile_document(&document(source))
            .unwrap_or_else(|error| panic!("{source}: {error:?}"))
            .compile_artifact()
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn pattern_function_lift_uses_live_matrix_dimensions_on_each_turn() {
    let source =
        "identity(n<(f64,f64)>) => <(f64,f64)>\n  | n => n.\nidentity(signal<[(f64,f64)]>)\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let input_schema = artifact.inputs()[0].schema;
    let schema = artifact.schemas().get(input_schema).unwrap();
    let shape_for = |rows, columns| {
        mech_core::shape_for_schema_components(
            schema,
            &[(
                schema.body(),
                SchemaBody::Matrix {
                    element: Box::new(SchemaBody::Tuple(
                        vec![
                            SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
                            SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
                        ]
                        .into_boxed_slice(),
                    )),
                    dimensions: vec![
                        mech_core::DimensionExpr::Constant(rows),
                        mech_core::DimensionExpr::Constant(columns),
                    ]
                    .into_boxed_slice(),
                },
            )],
            None,
        )
        .unwrap()
    };
    let mut facts = ActivationFacts::default();
    facts
        .slot_shapes
        .insert(artifact.inputs()[0].slot, shape_for(1, 6));
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 16),
        &artifact,
        &catalog,
        &facts,
    )
    .unwrap();
    for (rows, columns) in [(1, 6), (2, 3), (2, 2)] {
        let shape = shape_for(rows, columns);
        let input = mech_core::ValueDraft {
            schema: input_schema,
            shape_values: shape.parameter_values().to_vec().into_boxed_slice(),
            data: ValueDataDraft::Matrix(
                (0..rows * columns)
                    .map(|value| {
                        ValueDataDraft::Tuple(
                            vec![
                                ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(
                                    value as f64,
                                )),
                                ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(1.0)),
                            ]
                            .into_boxed_slice(),
                        )
                    })
                    .collect(),
            ),
        }
        .finalize(&mech_core::snapshot::SnapshotValidationContext::new(
            artifact.schemas(),
        ))
        .unwrap();
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::Snapshot(&[Some(input)]),
            }])
            .unwrap();
        let output = instance.copied_output(0).unwrap();
        let SchemaBody::Matrix { dimensions, .. } = output
            .schemas()
            .unwrap()
            .get(output.schema())
            .unwrap()
            .closed_body(output.shape())
            .unwrap()
        else {
            panic!("lift must publish a matrix")
        };
        assert_eq!(
            dimensions.as_ref(),
            &[
                mech_core::DimensionExpr::Constant(rows),
                mech_core::DimensionExpr::Constant(columns)
            ]
        );
    }
}

#[test]
fn set_lift_rejects_results_the_resident_cannot_canonicalize() {
    let source = "render(n<f64>) => <string>\n  | n => \"item\".\nrender({1, 2})\n";
    let error = CanonicalSourceFrontend
        .compile_document(&document(source))
        .err()
        .expect("string set output cannot enter resident canonicalization");
    assert_eq!(
        error.code,
        "source-semantics/unsupported-lifted-set-result-kind"
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn pattern_function_arms_conform_to_the_declared_output_before_joining() {
    execute_document(
        "convert(n<f64>) => <f64>\n\
           | 0 => 1u8\n\
           | n => n.\n\
         convert(0)\n",
        [(
            Vec::new(),
            ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(1.0)),
        )],
    );
}

#[test]
fn refutable_enum_payload_pattern_does_not_make_a_variant_exhaustive() {
    let source = "<choice> := :some<f64> | :none\n\
                  classify(value<choice>) => <f64>\n\
                    | :some(0) => 1\n\
                    | :none => 0.\n\
                  classify(:choice/none)\n";
    let error = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(&document(source), &nominal_origin())
        .err()
        .unwrap();
    assert_eq!(error.code, "source-semantics/non-exhaustive-match");
}

#[cfg(feature = "resident-artifact")]
#[test]
fn pattern_functions_lift_over_sets_with_deduplication_and_distinct_output_kind() {
    let negative = [-2.0];
    let positive = [3.0];
    execute_document(
        "classify(n<f64>) => <bool>\n\
           | n => n > 0.\n\
         result := classify({signal<f64>, 0})\n\
         result\n",
        [
            (
                vec![ResidentValueRef::F64(&negative)],
                ValueDataDraft::Set(vec![ValueDataDraft::Bool(false)].into_boxed_slice()),
            ),
            (
                vec![ResidentValueRef::F64(&positive)],
                ValueDataDraft::Set(
                    vec![ValueDataDraft::Bool(false), ValueDataDraft::Bool(true)]
                        .into_boxed_slice(),
                ),
            ),
        ],
    );
    execute_document(
        "classify(n<f64>) => <bool>\n\
           | n => n > 0.\n\
         empty<{f64}> := {}\n\
         classify(empty)\n",
        [(Vec::new(), ValueDataDraft::Set(Box::new([])))],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn a_failed_set_lift_discards_the_whole_candidate_and_allows_retry() {
    let source = "only-zero(n<f64>) => <f64>\n\
                    | 0 => 42.\n\
                  result := only-zero({signal<f64>})\n\
                  result\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 4),
        &decoded,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    let turn = |instance: &mut mech_engine::__resident::ReactiveInstance, value: &[f64]| {
        let inputs = [CapturedSignalInput {
            slot: instance.plan.inputs[0].slot,
            value: ResidentValueRef::F64(value),
        }];
        instance.turn(&inputs)
    };

    turn(&mut instance, &[0.0]).unwrap();
    let published = instance
        .copied_output(0)
        .unwrap()
        .canonical_data_draft()
        .unwrap();
    let published_epoch = instance.published_epoch();
    assert!(turn(&mut instance, &[1.0]).is_err());
    assert_eq!(instance.published_epoch(), published_epoch);
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        published
    );
    turn(&mut instance, &[0.0]).unwrap();
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::Set(
            vec![ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(
                42.0
            ))]
            .into_boxed_slice()
        )
    );
}

#[test]
fn typed_document_rejects_recovered_source_before_semantics() {
    let document = document("answer :=\n");
    let error = match CanonicalSourceFrontend.compile_document(&document) {
        Ok(_) => panic!("recovered document must not enter source semantics"),
        Err(error) => error,
    };
    assert_eq!(error.code, "source-semantics/recovered-syntax");
}

#[test]
fn typed_document_rejects_an_assignment_without_a_mutable_definition() {
    let document = document("answer += 1\n");
    let error = match CanonicalSourceFrontend.compile_document(&document) {
        Ok(_) => panic!("assignment without a mutable target must not be skipped"),
        Err(error) => error,
    };
    assert_eq!(error.code, "source-semantics/unknown-assignment-target");
    assert!(error.message.contains("answer"));
}

#[test]
fn ordering_document_state_writers_preserves_semantic_node_references() {
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(
            "~answer := 0\nanswer += 1\nmatched := answer ? | *, true => 1 | * => 2\n",
        ))
        .unwrap();
    let writer = compiled.program().states[0].producer_node as usize;
    assert_eq!(writer, compiled.program().nodes.len() - 1);
    assert_eq!(
        compiled.program().nodes[writer].outputs.as_ref(),
        &[mech_engine::SourceNodeOutput::State(0)]
    );
    let (index, node) = compiled
        .program()
        .nodes
        .iter()
        .enumerate()
        .find(|(_, node)| matches!(node.body, mech_engine::SourceNodeBody::Match(_)))
        .unwrap();
    let mech_engine::SourceNodeBody::Match(control) = &node.body else {
        unreachable!()
    };
    assert_eq!(control.arms.len(), 2);
    assert!(usize::from(control.scrutinee) < node.inputs.len());
    assert_eq!(compiled.source_map().nodes[index].role, "match");
    compiled.compile_artifact().unwrap();
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(
            "~answer := 0\nanswer += 1\n[answer + x | x <- [1 2]]\n",
        ))
        .unwrap();
    let (index, node) = compiled
        .program()
        .nodes
        .iter()
        .enumerate()
        .find(|(_, node)| matches!(node.body, mech_engine::SourceNodeBody::Comprehension(_)))
        .unwrap();
    let mech_engine::SourceNodeBody::Comprehension(control) = &node.body else {
        unreachable!()
    };
    assert_eq!(
        control
            .steps
            .iter()
            .filter(|step| matches!(step, mech_engine::ComprehensionStep::Generator { .. }))
            .count(),
        1
    );
    assert!(
        !node.inputs.is_empty(),
        "the collection captures the current state candidate"
    );
    assert_eq!(compiled.source_map().nodes[index].role, "comprehension");
    compiled.compile_artifact().unwrap();
}

#[test]
fn typed_document_executes_only_eval_inline_mech_code() {
    let display_only = CanonicalSourceFrontend
        .compile_document(&document("Displayed {{x<u8> := 1}}.\n\ny := x\n"))
        .expect("display-only inline Mech must be ignored by execution");
    assert_eq!(display_only.program().inputs.len(), 1);
    assert_eq!(display_only.program().inputs[0].name, "x");
    assert_eq!(
        display_only.program().outputs[0].source,
        SourceValue::Input(0)
    );
    assert!(matches!(
        display_only
            .schemas()
            .get(display_only.program().inputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Dynamic
    ));

    let evaluated = CanonicalSourceFrontend
        .compile_document(&document("Evaluated {1 + 2}.\n"))
        .expect("eval inline Mech must enter document execution");
    assert_eq!(evaluated.source_map().nodes.len(), 1);
    assert_eq!(evaluated.source_map().nodes[0].operation, "math/add");

    let comment = CanonicalSourceFrontend
        .compile_document(&document("-- result: {1 + 2}\n"))
        .expect("comment-only evaluated output must compile for presentation");
    assert!(
        comment
            .document_outputs()
            .iter()
            .any(|output| { output.kind == mech_engine::SourceDocumentOutputKind::Inline })
    );
    assert!(comment.document_outputs().iter().any(|output| {
        output.kind == mech_engine::SourceDocumentOutputKind::Program && !output.visible
    }));
}

#[test]
fn numbered_compute_section_uses_its_logical_title_as_the_region_name() {
    let document = document("5. ekf-batch @compute\n--------------------\nanswer := 42\nanswer\n");
    assert_eq!(
        CanonicalSourceFrontend
            .document_compute_regions(&document)
            .unwrap(),
        vec![("ekf-batch".to_owned(), mech_core::ComputePlacement::Compute,)]
    );
}

#[test]
fn typed_document_excludes_mika_child_source_from_outer_execution() {
    let compiled = CanonicalSourceFrontend
        .compile_document(&document("~∘~⸢x := 1\n⸥\nx\n"))
        .expect("the enclosing document must compile independently of Mika contents");
    assert_eq!(compiled.program().inputs.len(), 1);
    assert_eq!(compiled.program().inputs[0].name, "x");
    assert_eq!(compiled.program().outputs[0].source, SourceValue::Input(0));
}

#[test]
fn canonical_document_fixture_corpus_has_an_explicit_engine_disposition() {
    let cases = [
        ("compiler.mec", Ok(())),
        ("config.mec", Ok(())),
        ("document.mec", Ok(())),
        ("empty.mec", Err("source-semantics/empty-document")),
        ("executable.mec", Ok(())),
        ("interactive.mec", Ok(())),
        ("malformed.mec", Err("source-semantics/recovered-syntax")),
        ("resolver-index.mec", Ok(())),
        ("wasm-document.mec", Ok(())),
    ];
    for (name, expected) in cases {
        let source = fs::read_to_string(
            repository_root()
                .join("tests/fixtures/syntax-source-boundary")
                .join(name),
        )
        .unwrap();
        let result = CanonicalSourceFrontend.compile_document(&document(&source));
        match (result, expected) {
            (Ok(_), Ok(())) => {}
            (Err(actual), Err(expected)) => assert_eq!(actual.code, expected, "{name}"),
            (Ok(_), Err(expected)) => panic!("{name} unexpectedly compiled; wanted {expected}"),
            (Err(actual), Ok(())) => panic!("{name} unexpectedly failed: {actual:?}"),
        }
    }
}

#[cfg(all(
    feature = "semantic-compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn live_exports_precede_inline_slots_in_declaration_order() {
    use mech_engine::draft16::{Optimizations, Program};
    let source = "<amount> := <f64>\nident(x<f64>) => <f64> := x.\nz := 2<m>\na := 1\n<+ z\n<+ ident\n<+ <amount>\n<+ a\n\nResult {a}.\n";
    let doc = document(source);
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = std::sync::Arc::new(catalog.build().unwrap());
    let frontend = CanonicalSourceFrontend::default();
    let module = frontend
        .check_module(&doc, "app", &[], Some(catalog.clone()))
        .unwrap();
    let mut program = Program::default();
    program.link(module).unwrap();
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let graph = frontend
            .compile_resolved_sources(
                &[(0, "app", doc.clone())],
                1,
                &program,
                catalog.clone(),
                options,
            )
            .unwrap();
        let exports = graph.document_exports();
        assert_eq!(exports.len(), 2);
        let inline = graph
            .document_outputs()
            .iter()
            .find(|out| out.kind == mech_engine::SourceDocumentOutputKind::Inline)
            .unwrap();
        assert_eq!(inline.output, 3);
        let artifact = graph.compile_artifact().unwrap();
        let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
        for (index, name) in [(1, "z"), (2, "a")] {
            assert_eq!(exports[index - 1].name, name);
            assert_eq!(exports[index - 1].output as usize, index);
            let range = graph.source_map().outputs[index].range;
            assert_eq!(
                range.start,
                TextSize((source.find(&format!("<+ {name}")).unwrap() + 3) as u32)
            );
            assert_eq!(decoded.outputs()[index].name, name);
        }
        assert!(decoded.slot_unit_key(decoded.outputs()[1].source).is_some());
        assert_eq!(decoded.outputs()[2].source, decoded.outputs()[3].source);
    }
}

#[test]
fn resolver_declarations_are_metadata_and_exports_have_artifact_outputs() {
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(
            "+> ./dependency.mec\n@local := @env\nvalue := 42\n<+ value\n",
        ))
        .unwrap();
    assert_eq!(compiled.document_exports().len(), 1);
    let export = &compiled.document_exports()[0];
    assert_eq!(export.name, "value");
    assert_eq!(
        compiled.program().outputs[export.output as usize].name,
        "value"
    );
    assert_eq!(
        compiled.program().outputs[export.output as usize].source,
        compiled.program().outputs[0].source
    );
    compiled.compile_artifact().unwrap();

    let error = CanonicalSourceFrontend
        .compile_document(&document("value := 42\n<+ missing\n"))
        .err()
        .unwrap();
    assert_eq!(error.code, "source-semantics/unknown-export");
    assert_eq!(error.anchor.document, DocumentId(0x541));
    assert_eq!(error.anchor.range.start, TextSize(12));
}

#[test]
fn interactive_declaration_metadata_prepares_an_exact_zero_work_program() {
    let catalog = std::sync::Arc::new(mech_core::FunctionCatalogBuilder::new().build().unwrap());
    let frontend = CanonicalSourceFrontend.with_nominal_origin(nominal_origin());
    for source in interactive_declaration_preparation_cases() {
        let document = document(source);
        let compiled = frontend
            .compile_interactive_document_with_catalog(&document, catalog.clone())
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
        assert_eq!(compiled.document_owner(), Some(document.scope_id()));
        let graph = compiled.program();
        assert!(graph.requirements.is_empty(), "{source:?}");
        assert!(graph.inputs.is_empty(), "{source:?}");
        assert!(graph.states.is_empty(), "{source:?}");
        assert!(graph.nodes.is_empty(), "{source:?}");
        assert!(graph.outputs.is_empty(), "{source:?}");
        assert!(graph.constraints.is_empty(), "{source:?}");
        assert!(compiled.document_outputs().is_empty(), "{source:?}");
        assert!(compiled.document_exports().is_empty(), "{source:?}");
        assert!(compiled.source_map().outputs.is_empty(), "{source:?}");
        assert_eq!(compiled.constants().len(), 0, "{source:?}");

        let artifact = compiled.compile_artifact().unwrap();
        let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
        for candidate in [&artifact, &decoded] {
            assert_eq!(candidate.revision(), artifact.revision(), "{source:?}");
            assert!(candidate.requirements().is_empty(), "{source:?}");
            assert!(candidate.inputs().is_empty(), "{source:?}");
            assert!(candidate.slots().is_empty(), "{source:?}");
            assert!(candidate.nodes().is_empty(), "{source:?}");
            assert!(candidate.bindings().is_empty(), "{source:?}");
            assert!(candidate.outputs().is_empty(), "{source:?}");
            assert!(candidate.constraints().is_empty(), "{source:?}");
            assert!(candidate.compute_regions().is_empty(), "{source:?}");
            assert_eq!(candidate.constants().len(), 0, "{source:?}");
        }
    }
}

fn interactive_declaration_preparation_cases() -> [&'static str; 9] {
    [
        "+> ./dep.mec\n",
        "```mech\n+> ./dep.mec\n```\n",
        "+> @out := cli/stdout\n",
        "@out := test://stdout\n",
        "```mech\n+> @out := cli/stdout\n```\n",
        "<count> := <u8>\n",
        "<event> := :idle | :busy\n",
        "identity(value<u8>) => <u8>\n  | value => value.\n",
        concat!(
            "#Machine(left<u64>, right<u64>) => <u64>\n",
            "  | :Start(left<u64>, right<u64>)\n",
            "  | :Done(value<u64>).\n",
            "#Machine(left, right) -> :Start(left, right)\n",
            "  :Start(left, right) -> :Done(left + right)\n",
            "  :Done(value) => value.\n",
        ),
    ]
}

#[test]
fn interactive_declaration_preparation_keeps_empty_and_inert_source_refused() {
    let catalog = std::sync::Arc::new(mech_core::FunctionCatalogBuilder::new().build().unwrap());
    for source in [
        "",
        "Just prose.\n",
        "Displayed {{+> @out := cli/stdout}}.\n",
        "```mech:disabled\n+> @out := cli/stdout\n```\n",
        "```mech:worker\n+> @out := cli/stdout\n```\n",
        "```mech:disabled\n+> ./dep.mec\n```\n",
        "```mech:worker\n+> ./dep.mec\n```\n",
        "```mech:worker\n<count> := <u8>\n```\n",
        "```mech:disabled\nidentity(value<u8>) => <u8>\n  | value => value.\n```\n",
        "```text\n+> @out := cli/stdout\n```\n",
        "-- literal comment\n",
    ] {
        let error = CanonicalSourceFrontend
            .compile_interactive_document_with_catalog(&document(source), catalog.clone())
            .err()
            .unwrap_or_else(|| panic!("{source:?} is not root preparation"));
        assert_eq!(error.code, "source-semantics/empty-document", "{source:?}");
    }
    let frontend = CanonicalSourceFrontend.with_nominal_origin(nominal_origin());
    for source in interactive_declaration_preparation_cases() {
        let error = frontend
            .compile_document_with_catalog(&document(source), catalog.clone())
            .err()
            .unwrap_or_else(|| panic!("{source:?} must not relax ordinary compilation"));
        assert_eq!(error.code, "source-semantics/empty-document", "{source:?}");
    }
}

#[test]
fn interactive_declaration_preparation_does_not_hide_validation_or_effects() {
    let catalog = std::sync::Arc::new(mech_core::FunctionCatalogBuilder::new().build().unwrap());
    for (source, code) in [
        (
            "+> @out := cli/stdout\n<+ missing\n",
            "source-semantics/empty-document",
        ),
        (
            "+> @out := cli/stdout\nvalid! := true\n",
            "source-semantics/empty-document",
        ),
        (
            "+> @out := cli/stdout\nvalid! := 1\n",
            "source-semantics/non-boolean-invariant",
        ),
        (
            "+> @out := cli/stdout\n@out/line <- \"never published\"\n",
            "source-semantics/unbound-resource-send",
        ),
        ("+> @out :=\n", "source-semantics/recovered-syntax"),
        (
            "<bad> := <{a<u8>,a<bool>}>\n",
            "source-semantics/invalid-kind-declaration",
        ),
        (
            "<count> := <u8>\n<count> := <u16>\n",
            "source-semantics/duplicate-kind-declaration",
        ),
        (
            "<event> := :idle | :idle\n",
            "source-semantics/duplicate-enum-variant",
        ),
        (
            "identity(value<u8>) => <u8>\n  | value => value.\nidentity(value<u8>) => <u8>\n  | value => value.\n",
            "source-semantics/duplicate-function",
        ),
        (
            "#Machine(left<u64>, right<u64>) => <u64>\n  | :Start(left<u64>, right<u64>)\n  | :Done(value<u64>).\n",
            "source-semantics/missing-fsm-implementation",
        ),
        (
            "#Machine(left, right) -> :Start(left, right)\n  :Start(left, right) -> :Done(left + right)\n  :Done(value) => value.\n",
            "source-semantics/missing-fsm-specification",
        ),
    ] {
        let error = CanonicalSourceFrontend
            .compile_interactive_document_with_catalog(&document(source), catalog.clone())
            .err()
            .unwrap_or_else(|| panic!("{source:?} must not become empty preparation"));
        assert_eq!(error.code, code, "{source:?}");
    }
    let error = CanonicalSourceFrontend
        .compile_interactive_document_with_catalog(
            &document("<event> := :idle | :busy\n"),
            catalog.clone(),
        )
        .err()
        .expect("interactive preparation cannot invent nominal provenance");
    assert_eq!(error.code, "source-semantics/nominal-origin-required");

    let effect = CanonicalSourceFrontend
        .compile_interactive_document_with_catalog_and_resources(
            &document("+> @out := cli/stdout\n@out/line <- \"not empty preparation\"\n"),
            catalog.clone(),
            Default::default(),
            Default::default(),
            std::collections::BTreeMap::from([(
                "@out/line".to_owned(),
                mech_core::ExecutionResourceRequest {
                    base_uri: "test://stdout".to_owned(),
                    path: "line".to_owned(),
                    context_name: "stdout".to_owned(),
                    operation: "send".to_owned(),
                    intent: mech_core::ResourceIntent::Send,
                    delivery: mech_core::ResourceDelivery::Snapshot,
                },
            )]),
        )
        .unwrap();
    assert_eq!(effect.program().requirements.len(), 1);
    assert_eq!(effect.program().nodes.len(), 1);
    assert_eq!(effect.source_map().nodes[0].operation, "resource/send");
    assert_eq!(effect.program().outputs.len(), 2);
    assert_eq!(effect.program().outputs[0].name, "result");
    assert_eq!(
        effect.program().outputs[1].name,
        mech_engine::encode_interactive_symbol_output_name("ans"),
    );
    assert_eq!(
        effect.program().outputs[1].source,
        effect.program().outputs[0].source,
    );
    assert_eq!(
        effect.program().outputs[1].schema,
        effect.program().outputs[0].schema,
    );
    assert_eq!(effect.document_outputs().len(), 1);
    assert_eq!(effect.document_outputs()[0].output, 0);
    assert_eq!(
        effect.document_outputs()[0].kind,
        mech_engine::SourceDocumentOutputKind::Program,
    );
    assert!(!effect.document_outputs()[0].visible);

    let compiled = CanonicalSourceFrontend
        .compile_interactive_document_with_catalog(
            &document("+> @out := cli/stdout\n42\n"),
            catalog,
        )
        .unwrap();
    assert_eq!(compiled.program().outputs.len(), 2);
    assert_eq!(compiled.program().outputs[0].name, "result");
    assert_eq!(
        compiled.program().outputs[1].name,
        mech_engine::encode_interactive_symbol_output_name("ans"),
    );
    assert_eq!(
        compiled.program().outputs[1].source,
        compiled.program().outputs[0].source,
    );
    assert_eq!(
        compiled.program().outputs[1].schema,
        compiled.program().outputs[0].schema,
    );
    assert_eq!(compiled.document_outputs().len(), 1);
    assert_eq!(compiled.document_outputs()[0].output, 0);
    assert!(compiled.document_outputs()[0].visible);
    assert_eq!(
        compiled.document_outputs()[0].kind,
        mech_engine::SourceDocumentOutputKind::Program,
    );
}

#[test]
fn interactive_declaration_preparation_preserves_requested_and_retained_results() {
    use std::collections::BTreeSet;
    let catalog = std::sync::Arc::new(mech_core::FunctionCatalogBuilder::new().build().unwrap());
    let source = document("+> @out := cli/stdout\n");
    let error = CanonicalSourceFrontend
        .compile_interactive_document_with_planning_contract(
            &source,
            catalog.clone(),
            Default::default(),
            Default::default(),
            &BTreeSet::new(),
            &BTreeSet::from(["missing".to_owned()]),
            &BTreeSet::new(),
        )
        .err()
        .expect("a requested output cannot be satisfied by empty preparation");
    assert_eq!(error.code, "source-semantics/empty-document");

    let error = CanonicalSourceFrontend
        .compile_interactive_document_with_retained_result(
            &source,
            catalog,
            Default::default(),
            Default::default(),
            &BTreeSet::new(),
            TextSize(0),
        )
        .err()
        .expect("a captured result cannot be fabricated for a declaration");
    assert_eq!(error.code, "source-semantics/empty-document");
}

#[test]
fn semantic_policy_covers_the_exact_generated_component() {
    let schema = fs::read_to_string(
        repository_root().join("docs/design/grammar-audit/recursive-core-syntax-schema.tsv"),
    )
    .unwrap();
    let names = schema
        .lines()
        .skip(1)
        .map(|line| line.split('\t').next().unwrap())
        .collect::<Vec<_>>();

    assert_eq!(CANONICAL_SEMANTIC_RULES.len(), 83);
    assert_eq!(
        CANONICAL_SEMANTIC_RULES
            .iter()
            .map(|rule| rule.grammar_name)
            .collect::<Vec<_>>(),
        names
    );
    assert!(
        CANONICAL_SEMANTIC_RULES
            .iter()
            .any(|rule| rule.disposition == CanonicalSemanticDisposition::Executable)
    );
    assert_eq!(
        canonical_semantic_disposition("kind"),
        Some(CanonicalSemanticDisposition::CompileTime)
    );
    assert_eq!(canonical_semantic_disposition("unknown"), None);
}

#[test]
fn expression_and_definition_keep_checked_quantity_results_without_a_document_owner() {
    let frontend = CanonicalSourceFrontend;
    for (text, definition_site) in [
        ("distance<m_f64> := 1", true),
        ("1<m_f64> + 25<cm_f64>", false),
    ] {
        let whole = frontend
            .compile(&document(text))
            .unwrap()
            .compile_artifact()
            .unwrap();
        let unit = whole.slot_unit_key(whole.outputs()[0].source).unwrap();
        let single = if definition_site {
            frontend.compile_definition(&definition(text))
        } else {
            frontend.compile_expression(&expression(text))
        }
        .unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(single.document_owner(), None);
        assert!(single.document_outputs().is_empty());
        assert_eq!(single.program().outputs.len(), 1);
        let artifact = single.compile_artifact().unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for product in [&artifact, &decoded] {
            assert_eq!(
                product.slot_unit_key(product.outputs()[0].source),
                Some(unit)
            );
        }
    }
}

#[test]
fn unknown_binding_kinds_keep_the_declaration_diagnostic_on_both_roots() {
    for name in ["month", "stride/period"] {
        let text = format!("x<{name}> := 1");
        let frontend = CanonicalSourceFrontend;
        for result in [
            frontend.compile(&document(&text)),
            frontend.compile_definition(&definition(&text)),
        ] {
            let error = result.err().expect("unbound kind");
            assert_eq!(error.code, "source-semantics/unsupported-kind-annotation");
            assert!(
                error.message.contains(&format!("unknown kind '{name}'")),
                "{error}"
            );
        }
    }
}

#[test]
fn standalone_reified_outputs_keep_the_document_type_witness_after_decode() {
    let frontend = CanonicalSourceFrontend;
    let mut identities = std::collections::BTreeSet::new();
    for text in ["<u8>", "<u16>", "(<*>, <_>)", "x<<u8>>"] {
        let whole = frontend
            .compile(&document(text))
            .unwrap()
            .compile_artifact()
            .unwrap();
        let single = frontend
            .compile_expression(&expression(text))
            .unwrap()
            .compile_artifact()
            .unwrap();
        let witness = whole
            .slot_unit_key(whole.outputs()[0].source)
            .expect("checked type witness");
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&single).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for artifact in [&single, &decoded] {
            assert_eq!(
                artifact.slot_unit_key(artifact.outputs()[0].source),
                Some(witness),
                "{text}"
            );
            assert_eq!(artifact.slots().len(), whole.slots().len(), "{text}");
        }
        identities.insert(witness);
    }
    assert_eq!(identities.len(), 4);
}

#[test]
fn typed_expression_builds_source_program_and_preserves_anchors() {
    let expression = expression("1 + 2 * 3");
    let compiled = CanonicalSourceFrontend
        .compile_expression(&expression)
        .unwrap();

    assert_eq!(compiled.program().inputs.len(), 0);
    assert_eq!(compiled.program().outputs.len(), 1);
    assert_eq!(compiled.constants().len(), 3);
    assert_eq!(compiled.program().nodes.len(), 2);
    assert_eq!(compiled.contracts().len(), 2);
    assert_eq!(compiled.source_map().nodes.len(), 2);
    assert_eq!(compiled.source_map().nodes[0].operation, "math/mul");
    assert_eq!(compiled.source_map().nodes[1].operation, "math/add");
    assert!(matches!(
        compiled
            .schemas()
            .get(compiled.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
    ));
    assert_eq!(
        compiled.contracts()[1].as_ref().unwrap().outputs[0].change_detection,
        ChangeDetectionPolicy::ExactScalar
    );
    assert_eq!(
        compiled.contracts()[1].as_ref().unwrap().outputs[0].construction,
        mech_core::OutputConstruction::FullWrite {
            shape: ShapeRule::Declared
        }
    );
    assert_eq!(compiled.source_map().outputs[0].document, DocumentId(0x540));
    assert_eq!(compiled.source_map().outputs[0].revision, Revision(4));
    assert_eq!(
        compiled.source_map().outputs[0].range,
        expression.syntax().range()
    );
    compiled
        .compile_artifact()
        .expect("typed source graph must be a canonical artifact input");
}

#[test]
fn identifiers_are_resolved_once_and_reused_as_source_inputs() {
    let compiled = CanonicalSourceFrontend
        .compile_expression(&expression("signal<u8> + signal<u8>"))
        .unwrap();
    assert_eq!(compiled.program().inputs.len(), 1);
    assert_eq!(compiled.program().inputs[0].name, "signal");
    assert_eq!(compiled.program().nodes.len(), 1);
    assert_eq!(
        compiled.program().nodes[0].inputs.as_ref(),
        &[SourceValue::Input(0), SourceValue::Input(0)]
    );
}

#[test]
fn structures_calls_comprehensions_and_fsm_enter_one_source_graph() {
    for (source, final_operation) in [
        ("{a: 1, b: 2}", "core/composite-pack"),
        ("{1: 2, 3: 4}", "core/composite-pack"),
        ("{1, 2}", "set/define"),
        ("(1, 2)", "core/composite-pack"),
        ("[1 2]", "matrix/horzcat"),
        ("|a<u8>|1|", "core/composite-pack"),
        ("math/add(left: 1, 2)", "math/add"),
        ("x[1].field", "access/column"),
        ("1..10", "range/exclusive"),
        ("x<bool> ? | * => 1", "match"),
        ("[x | x <- xs]", "matrix/comprehension"),
        ("{x | x <- xs}", "set/comprehension"),
        ("#controller() -> :ready", "source/fsm"),
    ] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        assert_eq!(
            compiled.source_map().nodes.last().unwrap().operation,
            final_operation,
            "{source:?}"
        );
        assert_eq!(compiled.program().nodes.len(), compiled.contracts().len());
    }
}

#[test]
fn fsm_pipe_owns_typed_arguments_stages_and_artifact_roundtrip() {
    let compiled = CanonicalSourceFrontend
        .compile_expression(&expression(
            "#machine(left: 1, 2) ~> (:next, [:head, :tail], :some(:payload), `some(:x, :y)) -> :ready => :value",
        ))
        .unwrap();
    assert_eq!(compiled.program().nodes.len(), 1);
    let mech_engine::SourceNodeBody::Fsm(fsm) = &compiled.program().nodes[0].body else {
        panic!("FSM source must retain a typed control body")
    };
    assert_eq!(fsm.machine, "machine");
    assert_eq!(fsm.arguments.len(), 2);
    assert_eq!(fsm.arguments[0].name.as_deref(), Some("left"));
    assert_eq!(fsm.arguments[0].input, 0);
    assert_eq!(fsm.arguments[1].name, None);
    assert_eq!(fsm.arguments[1].input, 1);
    assert_eq!(
        fsm.stages
            .iter()
            .map(|stage| stage.kind)
            .collect::<Vec<_>>(),
        [
            mech_engine::FsmStageKind::Async,
            mech_engine::FsmStageKind::State,
            mech_engine::FsmStageKind::Output,
        ]
    );
    assert_eq!(
        fsm.stages[0].value,
        mech_engine::FsmValue::Tuple(
            vec![
                mech_engine::FsmValue::Input(2),
                mech_engine::FsmValue::Array(
                    vec![
                        mech_engine::FsmValue::Input(3),
                        mech_engine::FsmValue::Input(4),
                    ]
                    .into_boxed_slice(),
                ),
                mech_engine::FsmValue::AtomStruct {
                    name: "some".to_owned(),
                    items: vec![mech_engine::FsmValue::Input(5)].into_boxed_slice(),
                },
                mech_engine::FsmValue::TupleStruct {
                    name: "some".to_owned(),
                    items: vec![
                        mech_engine::FsmValue::Input(6),
                        mech_engine::FsmValue::Input(7),
                    ]
                    .into_boxed_slice(),
                },
            ]
            .into_boxed_slice(),
        )
    );
    assert_eq!(fsm.stages[1].value, mech_engine::FsmValue::Input(8));
    assert_eq!(fsm.stages[2].value, mech_engine::FsmValue::Input(9));
    assert_eq!(compiled.program().nodes[0].inputs.len(), 10);
    assert_eq!(compiled.contracts(), &[None]);
    assert_eq!(compiled.source_map().patterns.len(), 3);
    assert!(
        compiled
            .source_map()
            .patterns
            .iter()
            .all(|pattern| pattern.bindings.is_empty()),
        "FSM value-role patterns must not report declaration bindings"
    );

    let artifact = compiled.compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    assert_eq!(
        mech_engine::encode_program_artifact_bytecode_v1(&decoded).unwrap(),
        bytes
    );
    assert!(matches!(
        &decoded.nodes()[0].body,
        mech_engine::ExecutableNodeBody::Fsm(decoded) if decoded == fsm
    ));

    let sections = mech_engine::encode_program_artifact_sections(&artifact).unwrap();
    let graph: serde_json::Value = serde_json::from_slice(&sections.nodes).unwrap();
    let identifier_fields = [
        ("machine", "/nodes/0/body/Fsm/machine"),
        ("argument", "/nodes/0/body/Fsm/arguments/0/0"),
        (
            "structured value",
            "/nodes/0/body/Fsm/stages/0/value/Tuple/2/AtomStruct/name",
        ),
    ];
    let mutate_identifier = |role: &str, pointer: &str, replacement: &str| {
        let mut mutated = graph.clone();
        let field = mutated
            .pointer_mut(pointer)
            .unwrap_or_else(|| panic!("missing FSM {role} field at {pointer}"));
        assert!(field.is_string(), "FSM {role} field must be a string");
        *field = serde_json::Value::String(replacement.to_owned());
        let mut sections = sections.clone();
        sections.nodes = serde_json::to_vec(&mutated).unwrap();
        sections
    };
    // Canonical identifier classes are defined over extended grapheme clusters.
    // U+0600 joins the following '=' into one emoji grapheme whose first scalar
    // admits it in machine, named-argument, and structured-value roles.
    // The bottom-right box terminals are not in the canonical parser's
    // BOX_DRAWING_EMOJI_RULES, so they remain valid identifier emoji too.
    for canonical_identifier in ["\u{0600}=", "┛", "┘"] {
        let canonical_source = format!(
            "#{canonical_identifier}({canonical_identifier}: 1) -> :{canonical_identifier}(:x)"
        );
        CanonicalSourceFrontend
            .compile_expression(&expression(&canonical_source))
            .unwrap()
            .compile_artifact()
            .unwrap();
        for &(role, pointer) in &identifier_fields {
            let valid = mutate_identifier(role, pointer, canonical_identifier);
            mech_engine::decode_program_artifact_sections(&valid).unwrap_or_else(|error| {
                panic!("canonical FSM {role} identifier {canonical_identifier:?}: {error:?}")
            });
        }
    }
    let mut unsupported_revision = sections.clone();
    let mut unsupported_graph = graph.clone();
    unsupported_graph["revision"] = serde_json::Value::from(0);
    unsupported_revision.nodes = serde_json::to_vec(&unsupported_graph).unwrap();
    assert!(mech_engine::decode_program_artifact_sections(&unsupported_revision).is_err());
    // Artifact admission must enforce the complete canonical forbidden-emoji
    // terminal set in all three identifier roles, including a forbidden
    // grapheme after a valid prefix.
    for glyph in [
        '\u{00a0}', '\u{2009}', '\u{27e8}', '\u{27e9}', '\u{2e22}', '\u{2e25}', '╭', '╮', '╰', '╯',
        '┏', '┓', '┗', '┌', '┐', '└', '┼', '─', '├', '┤', '┬', '┴', '│', '┃',
    ] {
        for name in [
            format!("{glyph}bad"),
            format!("bad{glyph}"),
            format!("b{glyph}ad"),
        ] {
            for &(role, pointer) in &identifier_fields {
                let invalid = mutate_identifier(role, pointer, &name);
                assert!(
                    mech_engine::decode_program_artifact_sections(&invalid).is_err(),
                    "forbidden canonical grapheme in FSM {role} identifier: {name:?}"
                );
            }
        }
    }
    for (&(role, pointer), replacement) in
        identifier_fields
            .iter()
            .zip([" ", "bad\0name", "bad\0name"])
    {
        let invalid = mutate_identifier(role, pointer, replacement);
        assert!(
            mech_engine::decode_program_artifact_sections(&invalid).is_err(),
            "noncanonical FSM {role} identifier {replacement:?}"
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_runs_through_canonical_recursive_control() {
    let source = "#Increment(value<f64>) => <f64>\n  | :start(value<f64>)\n  | :done(result<f64>).\n#Increment(value) -> :start(value)\n  :start(current) -> :done(current + 1)\n  :done(result) => result.\nresult := #Increment(41)\nresult\n";
    execute_document(
        source,
        [
            (
                vec![],
                ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(42.0)),
            ),
            (
                vec![],
                ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(42.0)),
            ),
        ],
    );

    let named = source.replace("#Increment(41)", "#Increment(value: 41)");
    execute_document(
        &named,
        [(
            vec![],
            ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(42.0)),
        )],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn activation_scope_owns_triggered_register_updates_without_running_at_load() {
    let source = "~x := 0\n~> tick {\n  next := x + 1\n  x = next\n}\nx\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap_or_else(|error| panic!("canonical activation did not compile: {error:?}"));
    let artifact = compiled.compile_artifact().unwrap();
    assert_eq!(
        artifact
            .nodes()
            .iter()
            .filter(|node| matches!(node.body, mech_engine::ExecutableNodeBody::Activation(_)))
            .count(),
        1
    );
    let sections = mech_engine::encode_program_artifact_sections(&artifact).unwrap();
    for (field, replacement) in [
        ("partial", serde_json::Value::Bool(true)),
        ("scrutinee", serde_json::Value::from(1)),
    ] {
        let mut invalid = sections.clone();
        let mut graph: serde_json::Value = serde_json::from_slice(&invalid.nodes).unwrap();
        let activation = graph["nodes"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find_map(|node| node["body"].get_mut("Activation"))
            .expect("typed activation wire body");
        activation[field] = replacement;
        invalid.nodes = serde_json::to_vec(&graph).unwrap();
        assert!(
            mech_engine::decode_program_artifact_sections(&invalid).is_err(),
            "malformed activation {field} must fail artifact admission"
        );
    }
    let state_artifact = CanonicalSourceFrontend
        .compile_document(&document(
            "~tick := 0\n~x := 0\n~> tick {\n  next := x + 1\n  x = next\n}\nx\n",
        ))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let activation = state_artifact
        .nodes()
        .iter()
        .find(|node| matches!(node.body, mech_engine::ExecutableNodeBody::Activation(_)))
        .unwrap();
    let mech_engine::BindingDeclaration::Input {
        source: mech_engine::ArtifactSource::Slot(activation_trigger),
        ..
    } = &state_artifact.bindings()[activation.input_bindings.start as usize]
    else {
        panic!("state-backed activation trigger")
    };
    let mut trigger = *activation_trigger;
    while state_artifact.slots()[trigger.get() as usize].role != mech_engine::SlotRole::State {
        let mech_engine::ProducerReference::NodeOutput { node, .. } =
            state_artifact.slots()[trigger.get() as usize].producer
        else {
            panic!("derived trigger read")
        };
        let mech_engine::BindingDeclaration::Input {
            source: mech_engine::ArtifactSource::Slot(source),
            ..
        } = &state_artifact.bindings()[state_artifact.nodes()[node.get() as usize]
            .input_bindings
            .start as usize]
        else {
            panic!("derived trigger read source")
        };
        trigger = *source;
    }
    let updated = state_artifact
        .slots()
        .iter()
        .find(|slot| slot.role == mech_engine::SlotRole::State && slot.slot != trigger)
        .unwrap()
        .slot;
    let mech_engine::ProducerReference::NodeOutput {
        node: trigger_writer,
        output_ordinal: trigger_output,
    } = state_artifact.slots()[trigger.get() as usize].producer
    else {
        panic!("trigger state writer")
    };
    let mech_engine::ProducerReference::NodeOutput {
        node: update_writer,
        output_ordinal: update_output,
    } = state_artifact.slots()[updated.get() as usize].producer
    else {
        panic!("activation-owned state writer")
    };
    let mut slots = state_artifact.slots().to_vec();
    slots[trigger.get() as usize].producer = mech_engine::ProducerReference::NodeOutput {
        node: update_writer,
        output_ordinal: update_output,
    };
    slots[updated.get() as usize].producer = mech_engine::ProducerReference::NodeOutput {
        node: trigger_writer,
        output_ordinal: trigger_output,
    };
    let mut bindings = state_artifact.bindings().to_vec();
    for binding in &mut bindings {
        let mech_engine::BindingDeclaration::Output { node, target, .. } = binding else {
            continue;
        };
        if *node == trigger_writer {
            *target = updated;
        } else if *node == update_writer {
            *target = trigger;
        }
    }
    let error = mech_engine::ProgramArtifactDraft {
        schemas: state_artifact.schemas().clone(),
        constants: state_artifact.constants().clone(),
        contracts: state_artifact.contracts().clone(),
        requirements: state_artifact.requirements().clone(),
        inputs: state_artifact.inputs().to_vec().into_boxed_slice(),
        slots: slots.into_boxed_slice(),
        nodes: state_artifact.nodes().to_vec().into_boxed_slice(),
        bindings: bindings.into_boxed_slice(),
        outputs: state_artifact.outputs().to_vec().into_boxed_slice(),
        constraints: state_artifact.constraints().to_vec().into_boxed_slice(),
        compute_regions: state_artifact.compute_regions().to_vec().into_boxed_slice(),
    }
    .finalize()
    .unwrap_err();
    assert!(matches!(
        error,
        mech_engine::ArtifactBuildError::InvalidControl {
            reason: "activation cannot write its own trigger state",
            ..
        }
    ));
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let value = |instance: &mech_engine::__resident::ReactiveInstance| {
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap()
    };
    let expected = |value| ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(value));
    for (ordinal, program) in [&artifact, &decoded].into_iter().enumerate() {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 60 + ordinal as u32),
            program,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        assert_eq!(value(&instance), expected(0.0));
        instance.turn(&[]).unwrap();
        assert_eq!(value(&instance), expected(1.0));
        instance.turn(&[]).unwrap();
        assert_eq!(value(&instance), expected(2.0));
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn artifact_rejects_activation_as_its_trigger_state_writer() {
    let base = CanonicalSourceFrontend
        .compile_document(&document("~tick := ()\n~> tick {}\ntick\n"))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let activation = base
        .nodes()
        .iter()
        .find(|node| matches!(node.body, mech_engine::ExecutableNodeBody::Activation(_)))
        .expect("activation control");
    let mech_engine::BindingDeclaration::Input {
        source: mech_engine::ArtifactSource::Slot(trigger_source),
        ..
    } = base
        .bindings()
        .get(activation.input_bindings.start as usize)
        .expect("activation trigger binding")
    else {
        panic!("state-backed activation trigger")
    };
    let mut trigger = *trigger_source;
    while base.slots()[trigger.get() as usize].role != mech_engine::SlotRole::State {
        let mech_engine::ProducerReference::NodeOutput { node, .. } =
            base.slots()[trigger.get() as usize].producer
        else {
            panic!("derived trigger read")
        };
        let mech_engine::BindingDeclaration::Input {
            source: mech_engine::ArtifactSource::Slot(source),
            ..
        } = &base.bindings()[base.nodes()[node.get() as usize].input_bindings.start as usize]
        else {
            panic!("derived trigger read source")
        };
        trigger = *source;
    }
    let activation_output = activation.output_bindings.start as usize;
    let mech_engine::BindingDeclaration::Output {
        port_ordinal: activation_ordinal,
        target: activation_target,
        ..
    } = &base.bindings()[activation_output]
    else {
        panic!("activation output binding")
    };
    let mech_engine::ProducerReference::NodeOutput {
        node: trigger_writer,
        output_ordinal: trigger_ordinal,
    } = base.slots()[trigger.get() as usize].producer
    else {
        panic!("trigger state writer")
    };
    let trigger_output = base.nodes()[trigger_writer.get() as usize]
        .output_bindings
        .start as usize;

    let mut slots = base.slots().to_vec();
    slots[trigger.get() as usize].producer = mech_engine::ProducerReference::NodeOutput {
        node: activation.node,
        output_ordinal: *activation_ordinal,
    };
    slots[activation_target.get() as usize].producer = mech_engine::ProducerReference::NodeOutput {
        node: trigger_writer,
        output_ordinal: trigger_ordinal,
    };
    let mut bindings = base.bindings().to_vec();
    let mech_engine::BindingDeclaration::Output { target, .. } = &mut bindings[activation_output]
    else {
        unreachable!()
    };
    *target = trigger;
    let mech_engine::BindingDeclaration::Output { target, .. } = &mut bindings[trigger_output]
    else {
        unreachable!()
    };
    *target = *activation_target;

    let error = mech_engine::ProgramArtifactDraft {
        schemas: base.schemas().clone(),
        constants: base.constants().clone(),
        contracts: base.contracts().clone(),
        requirements: base.requirements().clone(),
        inputs: base.inputs().to_vec().into_boxed_slice(),
        slots: slots.into_boxed_slice(),
        nodes: base.nodes().to_vec().into_boxed_slice(),
        bindings: bindings.into_boxed_slice(),
        outputs: base.outputs().to_vec().into_boxed_slice(),
        constraints: base.constraints().to_vec().into_boxed_slice(),
        compute_regions: base.compute_regions().to_vec().into_boxed_slice(),
    }
    .finalize()
    .unwrap_err();
    assert!(
        matches!(
            error,
            mech_engine::ArtifactBuildError::InvalidControl {
                node,
                reason: "activation cannot write its own trigger state",
            } if node == activation.node
        ),
        "{error:?}"
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn patterned_activation_dispatches_first_successful_guard_and_samples_captures() {
    let source = "event := event-source<f64>\nsample := sample-source<f64>\n~selected := 0\n~> event\n  | value, value > 10 => { selected = value + sample }\n  | value, value > 0 => { selected = value * sample }\n  | * => { selected = -1 }\nselected\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap_or_else(|error| panic!("patterned activation did not compile: {error:?}"));
    check_patterned_state_update(compiled);
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    {
        use mech_engine::draft16::Optimizations;
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = std::sync::Arc::new(catalog.build().unwrap());
        for options in [Optimizations::NONE, Optimizations::ALL] {
            let (graph, _) = CanonicalSourceFrontend
                .compile_document_projection_with_grants(
                    "app",
                    &document(source),
                    Some(catalog.clone()),
                    &Default::default(),
                    &Default::default(),
                    &Default::default(),
                    options,
                    None,
                    None,
                    None,
                    |_, _| Ok(None),
                )
                .unwrap();
            check_patterned_state_update(graph);
        }
    }
}

#[cfg(feature = "resident-artifact")]
fn check_patterned_state_update(compiled: mech_engine::CanonicalSourceProgram) {
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let cases = [(20.0, 3.0, 23.0), (5.0, 4.0, 20.0), (-5.0, 9.0, -1.0)];

    for (ordinal, program) in [&artifact, &decoded].into_iter().enumerate() {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 70 + ordinal as u32),
            program,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        assert_eq!(instance.plan.inputs.len(), 2);
        assert_eq!(instance.plan.turn_trigger_inputs.len(), 1);
        for (event, sample, expected) in cases {
            let values = [event, sample];
            let inputs = instance
                .plan
                .inputs
                .iter()
                .zip(values.iter())
                .map(|(input, value)| CapturedSignalInput {
                    slot: input.slot,
                    value: ResidentValueRef::F64(core::slice::from_ref(value)),
                })
                .collect::<Vec<_>>();
            instance.turn(&inputs).unwrap();
            assert_eq!(
                instance
                    .copied_output(0)
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(expected))
            );
        }
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn activation_reads_forwarded_output_from_the_current_input_turn() {
    // Publish the input whose output slot is forwarded below. A bare
    // read of selected may now be the state slot itself.
    let base = CanonicalSourceFrontend
        .compile_document(&document(
            "event := event-source<f64>\n~selected := 0.0\n~> event\n  | value => { selected = value }\nevent\n",
        ))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let event = base.inputs()[0].slot;
    let activation = base
        .nodes()
        .iter()
        .find_map(|node| match &node.body {
            mech_engine::ExecutableNodeBody::Activation(control) => Some((
                node.input_bindings.start as usize + control.scrutinee as usize,
                node.node,
            )),
            _ => None,
        })
        .expect("activation control");
    let output_slot = base.outputs()[0].source;
    assert!(matches!(
        base.slots()[output_slot.get() as usize].producer,
        mech_engine::ProducerReference::Output {
            source: mech_engine::ArtifactSource::Slot(slot), ..
        } if slot == event
    ));
    let mut bindings = base.bindings().to_vec();
    let mech_engine::BindingDeclaration::Input { source, .. } = &mut bindings[activation.0] else {
        panic!("activation scrutinee binding")
    };
    *source = mech_engine::ArtifactSource::Slot(output_slot);
    let artifact = mech_engine::ProgramArtifactDraft {
        schemas: base.schemas().clone(),
        constants: base.constants().clone(),
        contracts: base.contracts().clone(),
        requirements: base.requirements().clone(),
        inputs: base.inputs().to_vec().into_boxed_slice(),
        slots: base.slots().to_vec().into_boxed_slice(),
        nodes: base.nodes().to_vec().into_boxed_slice(),
        bindings: bindings.into_boxed_slice(),
        outputs: base.outputs().to_vec().into_boxed_slice(),
        constraints: base.constraints().to_vec().into_boxed_slice(),
        compute_regions: base.compute_regions().to_vec().into_boxed_slice(),
    }
    .finalize()
    .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 701),
        &artifact,
        &catalog.build().unwrap(),
        &ActivationFacts::default(),
    )
    .unwrap();
    assert_eq!(instance.plan.turn_trigger_inputs.as_ref(), &[event]);

    let initial = 1.0;
    let initial_input = [CapturedSignalInput {
        slot: instance.plan.inputs[0].slot,
        value: ResidentValueRef::F64(core::slice::from_ref(&initial)),
    }];
    instance
        .prepare_initial_turn(&initial_input)
        .unwrap()
        .publish()
        .unwrap();
    let current = 7.0;
    let current_input = [CapturedSignalInput {
        slot: instance.plan.inputs[0].slot,
        value: ResidentValueRef::F64(core::slice::from_ref(&current)),
    }];
    instance.turn(&current_input).unwrap();

    let selected = artifact
        .slots()
        .iter()
        .find(|slot| slot.role == mech_engine::SlotRole::State)
        .unwrap()
        .slot;
    let mech_engine::__resident::ResidentValueBorrow::F64 { values, .. } =
        instance.state_borrow(selected).unwrap()
    else {
        panic!("mutable activation state uses typed f64 storage")
    };
    assert_eq!(values, [current]);
}

#[cfg(feature = "resident-artifact")]
#[test]
fn forwarded_activation_capture_orders_its_terminal_producer_first() {
    let base = CanonicalSourceFrontend
        .compile_document(&document(
            "event := event-source<f64>\nsample := sample-source<f64>\n~selected := 0.0\n~> event { selected = sample }\nlater := sample + 1\nlater\n",
        ))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let event = base.inputs()[0].slot;
    let sample = base.inputs()[1].slot;
    let (activation, capture_index, capture_binding) = base
        .nodes()
        .iter()
        .find_map(|node| match &node.body {
            mech_engine::ExecutableNodeBody::Activation(control) => control
                .captures
                .iter()
                .enumerate()
                .find_map(|(index, capture)| {
                    let binding = node.input_bindings.start as usize + capture.input as usize;
                    matches!(
                        base.bindings()[binding],
                        mech_engine::BindingDeclaration::Input {
                            source: mech_engine::ArtifactSource::Slot(slot),
                            ..
                        } if slot == sample
                    )
                    .then_some((node.node, index, binding))
                }),
            _ => None,
        })
        .expect("activation sample capture");
    let output_slot = base.outputs()[0].source;
    let mech_engine::ProducerReference::Output {
        source: mech_engine::ArtifactSource::Slot(terminal),
        ..
    } = base.slots()[output_slot.get() as usize].producer
    else {
        panic!("forwarded output source")
    };
    let mech_engine::ProducerReference::NodeOutput { node: producer, .. } =
        base.slots()[terminal.get() as usize].producer
    else {
        panic!("derived output producer")
    };
    assert!(
        activation.get() < producer.get(),
        "fixture must require a scheduling edge"
    );

    let mut bindings = base.bindings().to_vec();
    let mech_engine::BindingDeclaration::Input { source, .. } = &mut bindings[capture_binding]
    else {
        panic!("activation capture binding")
    };
    *source = mech_engine::ArtifactSource::Slot(output_slot);
    let mut nodes = base.nodes().to_vec();
    let mech_engine::ExecutableNodeBody::Activation(control) =
        &mut nodes[activation.get() as usize].body
    else {
        unreachable!()
    };
    control.captures[capture_index].freeze_on_suspend = true;
    let artifact = mech_engine::ProgramArtifactDraft {
        schemas: base.schemas().clone(),
        constants: base.constants().clone(),
        contracts: base.contracts().clone(),
        requirements: base.requirements().clone(),
        inputs: base.inputs().to_vec().into_boxed_slice(),
        slots: base.slots().to_vec().into_boxed_slice(),
        nodes: nodes.into_boxed_slice(),
        bindings: bindings.into_boxed_slice(),
        outputs: base.outputs().to_vec().into_boxed_slice(),
        constraints: base.constraints().to_vec().into_boxed_slice(),
        compute_regions: base.compute_regions().to_vec().into_boxed_slice(),
    }
    .finalize()
    .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 702),
        &artifact,
        &catalog.build().unwrap(),
        &ActivationFacts::default(),
    )
    .unwrap();
    assert!(instance.plan.turn_trigger_inputs.contains(&event));
    let event_value = 1.0;
    let sample_value = 3.0;
    let inputs = instance
        .plan
        .inputs
        .iter()
        .map(|input| CapturedSignalInput {
            slot: input.slot,
            value: if input.artifact_slot == event {
                ResidentValueRef::F64(core::slice::from_ref(&event_value))
            } else {
                assert_eq!(input.artifact_slot, sample);
                ResidentValueRef::F64(core::slice::from_ref(&sample_value))
            },
        })
        .collect::<Vec<_>>();
    instance.turn(&inputs).unwrap();
    let selected = artifact
        .slots()
        .iter()
        .find(|slot| slot.role == mech_engine::SlotRole::State)
        .unwrap()
        .slot;
    let mech_engine::__resident::ResidentValueBorrow::F64 { values, .. } =
        instance.state_borrow(selected).unwrap()
    else {
        panic!("mutable activation state uses f64 storage")
    };
    assert_eq!(values, [4.0]);
}

#[cfg(feature = "resident-artifact")]
#[test]
fn projected_activation_local_requires_matching_triggers_for_all_readers() {
    use mech_engine::{
        __resident::ResidentActivationError, ArtifactSource, BindingDeclaration,
        ExecutableNodeBody, ProducerReference,
    };

    let source = r#"event := event-source<f64>
other := other-source<f64>
~candidate := 0.0
~left := 0.0
~right := 0.0
~> event { candidate = other }
~> event
  | value, candidate > 0 => { left = value }
  | * => { left = -1 }
~> event
  | value, candidate > 0 => { right = value }
  | * => { right = -1 }
left + right
"#;
    let base = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let scopes = base
        .nodes()
        .iter()
        .filter_map(|node| {
            let ExecutableNodeBody::Activation(control) = &node.body else {
                return None;
            };
            let start = node.input_bindings.start as usize;
            Some((node.node, start, start + control.captures[0].input as usize))
        })
        .collect::<Vec<_>>();
    let &[(producer, _, sample), (_, _, first), (_, trigger, second)] = scopes.as_slice() else {
        panic!("expected a producer and two guarded readers")
    };
    let input = |index: usize| match base.bindings()[index] {
        BindingDeclaration::Input { source, .. } => source,
        _ => panic!("expected an input binding"),
    };
    let ArtifactSource::Slot(state) = input(first) else {
        panic!("expected a retained candidate")
    };
    assert_eq!(input(first), input(second));
    let ProducerReference::NodeOutput { node: writer, .. } =
        base.slots()[state.get() as usize].producer
    else {
        panic!("expected a candidate writer")
    };
    let write = base.nodes()[writer.get() as usize].input_bindings.start as usize;
    // Bypass retained storage for both guards, as happens for a local
    // crossing a deferred send. Only the guards now read the projection.
    let mut draft = mech_engine::ProgramArtifactDraft {
        schemas: base.schemas().clone(),
        constants: base.constants().clone(),
        contracts: base.contracts().clone(),
        requirements: base.requirements().clone(),
        inputs: base.inputs().into(),
        slots: base.slots().into(),
        nodes: base.nodes().into(),
        bindings: base.bindings().into(),
        outputs: base.outputs().into(),
        constraints: base.constraints().into(),
        compute_regions: base.compute_regions().into(),
    };
    let replace = |draft: &mut mech_engine::ProgramArtifactDraft, index: usize, value| {
        let BindingDeclaration::Input { source, .. } = &mut draft.bindings[index] else {
            panic!("expected an input binding")
        };
        *source = value;
    };
    replace(&mut draft, write, input(sample));
    replace(&mut draft, first, input(write));
    replace(&mut draft, second, input(write));
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let admit = |draft: mech_engine::ProgramArtifactDraft| {
        activate(
            ReactiveInstanceId::new(0x540, 703),
            &draft.finalize().unwrap(),
            &catalog,
            &ActivationFacts::default(),
        )
    };
    admit(draft.clone()).expect("both guards fire with the producer");
    replace(&mut draft, trigger, input(sample));
    assert!(matches!(
        admit(draft),
        Err(ResidentActivationError::InvalidDependency { node }) if node == producer
    ));
}

#[cfg(feature = "resident-artifact")]
#[test]
fn computed_activation_pattern_dependencies_remain_sample_only() {
    let source = "event := event-source<[f64]:1,2>\nexpected := expected-source<f64>\n~selected := 0\n~> event\n  | [head, expected + 0] => { selected = head }\n  | * => { selected = -1 }\nselected\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap_or_else(|error| panic!("computed activation pattern did not compile: {error:?}"));
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();

    for (ordinal, program) in [&artifact, &decoded].into_iter().enumerate() {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 75 + ordinal as u32),
            program,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        assert_eq!(instance.plan.inputs.len(), 2);
        assert_eq!(
            instance.plan.turn_trigger_inputs.as_ref(),
            &[instance.plan.inputs[0].artifact_slot]
        );
        let event = [1.0, 2.0];
        let expected = [2.0];
        let inputs = [
            CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::F64(&event),
            },
            CapturedSignalInput {
                slot: instance.plan.inputs[1].slot,
                value: ResidentValueRef::F64(&expected),
            },
        ];
        let initial = instance.prepare_initial_turn(&inputs).unwrap();
        assert_eq!(initial.summary().dirty_nodes, 0);
        initial.abort();
        instance.turn(&inputs).unwrap();
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(1.0))
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn published_activation_capture_dependencies_remain_turn_triggers() {
    use mech_engine::__resident::CapturedValueInput;

    let source = "event := event-source<f64>\nobserved := observed-source<f64>\npublished := observed + 1\n~count := 0\n~> event { count = count + published }\npublished\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 751),
        &artifact,
        &catalog.build().unwrap(),
        &ActivationFacts::default(),
    )
    .unwrap();
    assert_eq!(instance.plan.inputs.len(), 2);
    assert_eq!(
        instance.plan.turn_trigger_inputs.as_ref(),
        &[
            instance.plan.inputs[0].artifact_slot,
            instance.plan.inputs[1].artifact_slot,
        ]
    );
    let first = [0.0, 10.0];
    let first_inputs = instance
        .plan
        .inputs
        .iter()
        .zip(first.iter())
        .map(|(input, value)| CapturedSignalInput {
            slot: input.slot,
            value: ResidentValueRef::F64(core::slice::from_ref(value)),
        })
        .collect::<Vec<_>>();
    instance
        .prepare_initial_turn(&first_inputs)
        .unwrap()
        .publish()
        .unwrap();
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(11.0))
    );

    let second = [0.0, 20.0];
    let context = mech_core::snapshot::SnapshotValidationContext::new(artifact.schemas());
    let second_values = artifact
        .inputs()
        .iter()
        .zip(second)
        .map(|(input, value)| {
            mech_core::ValueDraft {
                schema: input.schema,
                shape_values: Box::new([]),
                data: ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(value)),
            }
            .finalize(&context)
            .unwrap()
        })
        .collect::<Vec<_>>();
    let second_inputs = instance
        .plan
        .inputs
        .iter()
        .zip(&second_values)
        .map(|(input, value)| CapturedValueInput {
            slot: input.slot,
            value,
        })
        .collect::<Vec<_>>();
    let observed = instance.plan.inputs[1].artifact_slot;
    instance
        .prepare_turn_values_with_activation_triggers(&second_inputs, &[observed])
        .unwrap()
        .publish()
        .unwrap();
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(21.0))
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn unrelated_activation_keeps_computed_pattern_samples_dormant() {
    use mech_engine::__resident::CapturedValueInput;

    let source = "event := event-source<[f64]:1,2>\nexpected := expected-source<f64>\nother := other-source<f64>\nshared := expected + 0\n~selected := 0\n~count := 0\n~> event\n  | [head, shared / (shared - 2)] => { selected = head }\n  | * => { selected = -1 }\n~> other { count = count + 1 }\ncount + shared\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let context = mech_core::snapshot::SnapshotValidationContext::new(artifact.schemas());
    let values = artifact
        .inputs()
        .iter()
        .enumerate()
        .map(|(index, input)| {
            let data = match index {
                0 => ValueDataDraft::Matrix(
                    [1.0, 2.0]
                        .map(|value| {
                            ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(value))
                        })
                        .into(),
                ),
                1 => ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(2.0)),
                2 => ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(4.0)),
                _ => panic!("unexpected activation input"),
            };
            mech_core::ValueDraft {
                schema: input.schema,
                shape_values: Box::new([]),
                data,
            }
            .finalize(&context)
            .unwrap()
        })
        .collect::<Vec<_>>();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 76),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    assert_eq!(instance.plan.inputs.len(), 3);
    let inputs = values
        .iter()
        .zip(instance.plan.inputs.iter())
        .map(|(value, input)| CapturedValueInput {
            slot: input.slot,
            value,
        })
        .collect::<Vec<_>>();
    // The sampled division is invalid with these inputs. Test its
    // reachability directly so inserting a finite check or state read
    // cannot invalidate a node count or hide a scheduling regression.
    let event_trigger = instance.plan.inputs[0].artifact_slot;
    let other_trigger = instance.plan.inputs[2].artifact_slot;
    instance
        .prepare_initial_turn_values(&inputs)
        .unwrap()
        .publish()
        .unwrap();
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(2.0))
    );
    instance
        .prepare_turn_values_with_activation_triggers(&inputs, &[other_trigger])
        .unwrap()
        .publish()
        .unwrap();
    assert!(
        instance
            .prepare_turn_values_with_activation_triggers(&inputs, &[event_trigger])
            .is_err()
    );
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(3.0))
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn dormant_activation_does_not_suppress_ordinary_state_consumers() {
    use mech_engine::__resident::CapturedValueInput;

    let source = "event := event-source<f64>\nordinary := ordinary-source<f64>\n~count := 0\n~> event { count = count + 1 }\ncount + ordinary\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 761),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    let resident_input_slots = instance
        .plan
        .inputs
        .iter()
        .map(|input| input.slot)
        .collect::<Vec<_>>();
    let context = mech_core::snapshot::SnapshotValidationContext::new(artifact.schemas());
    let values = |event: f64, ordinary: f64| {
        [event, ordinary].map(|value| {
            mech_core::ValueDraft {
                schema: artifact.inputs()[0].schema,
                shape_values: Box::new([]),
                data: ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(value)),
            }
            .finalize(&context)
            .unwrap()
        })
    };
    let first = values(1.0, 10.0);
    let first_inputs = first
        .iter()
        .zip(&resident_input_slots)
        .map(|(value, slot)| CapturedValueInput { slot: *slot, value })
        .collect::<Vec<_>>();
    let event_slot = instance.plan.inputs[0].artifact_slot;
    instance
        .prepare_turn_values_with_activation_triggers(&first_inputs, &[event_slot])
        .unwrap()
        .publish()
        .unwrap();
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(11.0))
    );

    let second = values(1.0, 20.0);
    let second_inputs = second
        .iter()
        .zip(&resident_input_slots)
        .map(|(value, slot)| CapturedValueInput { slot: *slot, value })
        .collect::<Vec<_>>();
    let ordinary_slot = instance.plan.inputs[1].artifact_slot;
    instance
        .prepare_turn_values_with_activation_triggers(&second_inputs, &[ordinary_slot])
        .unwrap()
        .publish()
        .unwrap();
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(21.0))
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn retained_state_stops_activation_continuation_dependency_checks() {
    let source = "#Deferred() => <u64>\n  | :Start\n  | :Done.\n#Deferred() -> :Start\n  :Start ~> :Done\n  :Done => 1u64.\n~trigger := 0u64\n~count := 0u64\n~> trigger { count = count + 1u64 }\nresult := #Deferred()\ntrigger = result\ncount\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    activate(
        ReactiveInstanceId::new(0x540, 762),
        &artifact,
        &catalog.build().unwrap(),
        &ActivationFacts::default(),
    )
    .expect("retained state must sever the historical continuation dependency");
}

#[cfg(feature = "resident-artifact")]
#[test]
fn continuation_turn_keeps_input_free_activations_dormant() {
    let source = "#Deferred() => <u64>\n  | :Start\n  | :Done.\n#Deferred() -> :Start\n  :Start ~> :Done\n  :Done => 41u64.\n~count := 0u64\n~> tick { count = count + 1u64 }\n#Deferred()\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let count_slot = artifact
        .slots()
        .iter()
        .find(|slot| slot.role == mech_engine::SlotRole::State)
        .unwrap()
        .slot;
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 763),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    instance.turn(&[]).unwrap();
    assert!(instance.has_ready_continuation());
    instance
        .prepare_continuation_turn_values(&[])
        .unwrap()
        .publish()
        .unwrap();
    let mech_engine::__resident::ResidentValueBorrow::Snapshot { values, .. } =
        instance.state_borrow(count_slot).unwrap()
    else {
        panic!("count must use snapshot state storage")
    };
    assert_eq!(
        values[0].as_ref().unwrap().canonical_data_draft().unwrap(),
        ValueDataDraft::U64(1)
    );

    let mut initial_instance = activate(
        ReactiveInstanceId::new(0x540, 764),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    initial_instance
        .prepare_initial_turn(&[])
        .unwrap()
        .publish()
        .unwrap();
    assert!(initial_instance.has_ready_continuation());
    initial_instance
        .prepare_continuation_turn(&[])
        .unwrap()
        .publish()
        .unwrap();
    let mech_engine::__resident::ResidentValueBorrow::Snapshot { values, .. } =
        initial_instance.state_borrow(count_slot).unwrap()
    else {
        panic!("count must use snapshot state storage")
    };
    assert_eq!(
        values[0].as_ref().unwrap().canonical_data_draft().unwrap(),
        ValueDataDraft::U64(0)
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn dormant_activation_suppresses_direct_integrity_descendants() {
    let source =
        "~count := 0u64\n~> tick { count = count + 1u64 }\nvalid! := count > 0u64\ncount\n";
    let base = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let predicate_node = base
        .nodes()
        .iter()
        .find(|node| {
            node.as_operation()
                .is_some_and(|operation| operation.operation.operation_name == "gt")
        })
        .expect("comparison node")
        .node;
    let activation_result = base
        .nodes()
        .iter()
        .find(|node| {
            node.as_operation().is_some_and(|operation| {
                operation.operation.module_path.as_ref() == ["access"]
                    && operation.operation.operation_name == "scalar"
            })
        })
        .and_then(|access| {
            base.slots().iter().find(|slot| {
                matches!(
                    slot.producer,
                    mech_engine::ProducerReference::NodeOutput { node, .. }
                        if node == access.node
                )
            })
        })
        .expect("activation result accessor")
        .slot;
    let mut bindings = base.bindings().to_vec();
    let predicate = base
        .nodes()
        .iter()
        .find(|node| node.node == predicate_node)
        .unwrap();
    let mech_engine::BindingDeclaration::Input { source, .. } =
        &mut bindings[predicate.input_bindings.start as usize]
    else {
        panic!("comparison input binding")
    };
    *source = mech_engine::ArtifactSource::Slot(activation_result);
    let predicate_slot = base
        .slots()
        .iter()
        .find(|slot| {
            matches!(
                slot.producer,
                mech_engine::ProducerReference::NodeOutput { node, .. }
                    if node == predicate_node
            )
        })
        .expect("predicate slot")
        .slot;
    let mut constraints = base.constraints().to_vec();
    constraints[0].inputs =
        vec![mech_engine::ArtifactSource::Slot(predicate_slot)].into_boxed_slice();
    let artifact = mech_engine::ProgramArtifactDraft {
        schemas: base.schemas().clone(),
        constants: base.constants().clone(),
        contracts: base.contracts().clone(),
        requirements: base.requirements().clone(),
        inputs: base.inputs().to_vec().into_boxed_slice(),
        slots: base.slots().to_vec().into_boxed_slice(),
        nodes: base.nodes().to_vec().into_boxed_slice(),
        bindings: bindings.into_boxed_slice(),
        outputs: base.outputs().to_vec().into_boxed_slice(),
        constraints: constraints.into_boxed_slice(),
        compute_regions: base.compute_regions().to_vec().into_boxed_slice(),
    }
    .finalize()
    .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 765),
        &artifact,
        &catalog.build().unwrap(),
        &ActivationFacts::default(),
    )
    .unwrap();
    let count_slot = artifact
        .slots()
        .iter()
        .find(|slot| slot.role == mech_engine::SlotRole::State)
        .unwrap()
        .slot;
    let count = |instance: &mech_engine::__resident::ReactiveInstance| {
        let mech_engine::__resident::ResidentValueBorrow::Snapshot { values, .. } =
            instance.state_borrow(count_slot).unwrap()
        else {
            panic!("count must use snapshot state storage")
        };
        values[0].as_ref().unwrap().canonical_data_draft().unwrap()
    };

    instance
        .prepare_initial_turn(&[])
        .unwrap()
        .publish()
        .unwrap();
    assert_eq!(count(&instance), ValueDataDraft::U64(0));
    instance.turn(&[]).unwrap();
    assert_eq!(count(&instance), ValueDataDraft::U64(1));

    let forwarded_output = mech_core::OutputId::new(artifact.outputs().len() as u32);
    let forwarded_slot = mech_core::CellSlotId::new(artifact.slots().len() as u32);
    let mut slots = artifact.slots().to_vec();
    slots.push(mech_engine::SlotDeclaration {
        slot: forwarded_slot,
        schema: slots[predicate_slot.get() as usize].schema,
        role: mech_engine::SlotRole::Output,
        producer: mech_engine::ProducerReference::Output {
            output: forwarded_output,
            source: mech_engine::ArtifactSource::Slot(predicate_slot),
        },
        initializer: None,
    });
    let mut outputs = artifact.outputs().to_vec();
    outputs.push(mech_engine::OutputDeclaration {
        output: forwarded_output,
        name: "forwarded-valid".to_owned(),
        interactive_binding: None,
        source: forwarded_slot,
        schema: slots[predicate_slot.get() as usize].schema,
    });
    let mut constraints = artifact.constraints().to_vec();
    constraints[0].inputs =
        vec![mech_engine::ArtifactSource::Slot(forwarded_slot)].into_boxed_slice();
    let forwarded = mech_engine::ProgramArtifactDraft {
        schemas: artifact.schemas().clone(),
        constants: artifact.constants().clone(),
        contracts: artifact.contracts().clone(),
        requirements: artifact.requirements().clone(),
        inputs: artifact.inputs().to_vec().into_boxed_slice(),
        slots: slots.into_boxed_slice(),
        nodes: artifact.nodes().to_vec().into_boxed_slice(),
        bindings: artifact.bindings().to_vec().into_boxed_slice(),
        outputs: outputs.into_boxed_slice(),
        constraints: constraints.into_boxed_slice(),
        compute_regions: artifact.compute_regions().to_vec().into_boxed_slice(),
    }
    .finalize()
    .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 766),
        &forwarded,
        &catalog.build().unwrap(),
        &ActivationFacts::default(),
    )
    .unwrap();
    instance
        .prepare_initial_turn(&[])
        .unwrap()
        .publish()
        .unwrap();
    assert_eq!(count(&instance), ValueDataDraft::U64(0));
    instance.turn(&[]).unwrap();
    assert_eq!(count(&instance), ValueDataDraft::U64(1));
}

#[cfg(feature = "resident-artifact")]
#[test]
fn dormant_activation_suppresses_mixed_paths_to_external_effects() {
    let source = "event := event-source<f64>\nordinary := ordinary-source<f64>\n~count := 0.0\n~> event { count = count + 1.0 }\npayload := ordinary + 1.0\ncount\n";
    let base = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let activation_result = base
        .nodes()
        .iter()
        .find(|node| {
            node.as_operation().is_some_and(|operation| {
                operation.operation.module_path.as_ref() == ["access"]
                    && operation.operation.operation_name == "scalar"
            })
        })
        .and_then(|access| {
            base.slots().iter().find(|slot| {
                matches!(
                    slot.producer,
                    mech_engine::ProducerReference::NodeOutput { node, .. }
                        if node == access.node
                )
            })
        })
        .expect("activation result accessor")
        .slot;
    let ordinary = base
        .inputs()
        .iter()
        .find(|input| input.name == mech_engine::encode_source_input_name("ordinary-source"))
        .expect("ordinary input")
        .slot;
    let payload = base
        .nodes()
        .iter()
        .find(|node| {
            node.as_operation().is_some_and(|operation| {
                operation.operation.module_path.as_ref() == ["math"]
                    && operation.operation.operation_name == "add"
            }) && base.bindings()
                [node.input_bindings.start as usize..node.input_bindings.end as usize]
                .iter()
                .any(|binding| {
                    matches!(
                        binding,
                        mech_engine::BindingDeclaration::Input {
                            source: mech_engine::ArtifactSource::Slot(slot),
                            ..
                        } if *slot == ordinary
                    )
                })
        })
        .expect("ordinary payload add");
    let mut bindings = base.bindings().to_vec();
    let replacement = bindings
        [payload.input_bindings.start as usize..payload.input_bindings.end as usize]
        .iter_mut()
        .find(|binding| {
            matches!(
                binding,
                mech_engine::BindingDeclaration::Input {
                    source: mech_engine::ArtifactSource::Constant(_),
                    ..
                }
            )
        })
        .expect("payload constant input");
    let mech_engine::BindingDeclaration::Input { source, .. } = replacement else {
        unreachable!()
    };
    *source = mech_engine::ArtifactSource::Slot(activation_result);
    let payload_slot = base
        .slots()
        .iter()
        .find(|slot| {
            matches!(
                slot.producer,
                mech_engine::ProducerReference::NodeOutput { node, .. }
                    if node == payload.node
            )
        })
        .expect("payload output")
        .slot;
    let payload_schema = base.slots()[payload_slot.get() as usize].schema;
    let mut contract_builder = mech_core::OperationContractTableBuilder::new();
    let contract_handles = base
        .contracts()
        .iter()
        .cloned()
        .map(|contract| contract_builder.insert(contract).unwrap())
        .collect::<Vec<_>>();
    let effect_handle = contract_builder
        .insert(mech_core::ResolvedOperationContract::Declared(
            mech_core::DeclaredOperationContract {
                inputs: vec![mech_core::ResolvedInputPort {
                    schema: payload_schema,
                    access: mech_core::AccessMode::Read,
                    delivery: mech_core::DeliveryMode::Signal,
                }]
                .into_boxed_slice(),
                outputs: Box::new([]),
                interaction: mech_core::ExternalInteraction::Effect(mech_core::EffectContract {
                    delivery: mech_core::EffectDeliveryPolicy::AtMostOnce,
                    idempotency: mech_core::IdempotencyRequirement::NotRequired,
                }),
            },
        ))
        .unwrap();
    let contracts = contract_builder.finish().unwrap();
    let mut nodes = base.nodes().to_vec();
    for node in &mut nodes {
        match &mut node.body {
            mech_engine::ExecutableNodeBody::Operation(operation) => {
                operation.contract = contracts
                    .resolve(contract_handles[operation.contract.get() as usize])
                    .unwrap();
            }
            mech_engine::ExecutableNodeBody::Activation(control)
            | mech_engine::ExecutableNodeBody::Match(control) => {
                for arm in &mut control.arms {
                    for block in arm.guard.iter_mut().chain(core::iter::once(&mut arm.body)) {
                        for operation in &mut block.operations {
                            let mech_engine::ControlOperationBody::Operation { contract, .. } =
                                &mut operation.body
                            else {
                                panic!("simple activation fixture has only ordinary operations")
                            };
                            *contract = contracts
                                .resolve(contract_handles[contract.get() as usize])
                                .unwrap();
                        }
                    }
                }
            }
            mech_engine::ExecutableNodeBody::Comprehension(_)
            | mech_engine::ExecutableNodeBody::Trigger(_)
            | mech_engine::ExecutableNodeBody::Fsm(_)
            | mech_engine::ExecutableNodeBody::Iteration(_) => {
                panic!("simple activation fixture has no nested control")
            }
        }
    }
    let mut constraints = base.constraints().to_vec();
    for constraint in &mut constraints {
        constraint.contract = contracts
            .resolve(contract_handles[constraint.contract.get() as usize])
            .unwrap();
    }
    let effect_requirement =
        mech_core::ApplicationRequirementId::new(u32::try_from(base.requirements().len()).unwrap());
    let effect_node = mech_core::NodeId::new(nodes.len() as u32);
    let input_start = bindings.len() as u32;
    bindings.push(mech_engine::BindingDeclaration::Input {
        id: mech_core::BindingId::new(input_start),
        node: effect_node,
        port_ordinal: 0,
        source: mech_engine::ArtifactSource::Slot(payload_slot),
    });
    nodes.push(mech_engine::NodeDeclaration {
        node: effect_node,
        body: mech_engine::ExecutableNodeBody::Operation(mech_engine::OperationNodeBody {
            operation: mech_engine::OperationReference {
                module_path: vec!["resource".to_owned(), "send".to_owned()].into_boxed_slice(),
                operation_name: "write".to_owned(),
            },
            contract: contracts.resolve(effect_handle).unwrap(),
            requirement: Some(effect_requirement),
        }),
        input_bindings: input_start..input_start + 1,
        output_bindings: input_start + 1..input_start + 1,
    });
    let requirements = mech_engine::ApplicationRequirementTable::from_canonical_entries(
        base.requirements()
            .iter()
            .map(|(_, requirement)| requirement.clone())
            .chain([mech_core::ApplicationRequirement::Resource(
                mech_core::ExecutionResourceRequest {
                    base_uri: "test-resource://scene/output".to_owned(),
                    path: "frame".to_owned(),
                    context_name: "output".to_owned(),
                    operation: "write".to_owned(),
                    intent: mech_core::ResourceIntent::Send,
                    delivery: mech_core::ResourceDelivery::Snapshot,
                },
            )])
            .collect(),
    )
    .unwrap();
    let artifact = mech_engine::ProgramArtifactDraft {
        schemas: base.schemas().clone(),
        constants: base.constants().clone(),
        contracts: contracts.table,
        requirements,
        inputs: base.inputs().to_vec().into_boxed_slice(),
        slots: base.slots().to_vec().into_boxed_slice(),
        nodes: nodes.into_boxed_slice(),
        bindings: bindings.into_boxed_slice(),
        outputs: base.outputs().to_vec().into_boxed_slice(),
        constraints: constraints.into_boxed_slice(),
        compute_regions: base.compute_regions().to_vec().into_boxed_slice(),
    }
    .finalize()
    .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let mut instance = activate_with_options(
        ReactiveInstanceId::new(0x540, 766),
        &artifact,
        &catalog.build().unwrap(),
        &ActivationFacts::default(),
        ResidentActivationOptions {
            external: ResidentExternalAdmission::StructuralOnly,
            ..ResidentActivationOptions::default()
        },
    )
    .unwrap();
    let values = [1.0, 5.0];
    let inputs = instance
        .plan
        .inputs
        .iter()
        .zip(values.iter())
        .map(|(input, value)| CapturedSignalInput {
            slot: input.slot,
            value: ResidentValueRef::F64(core::slice::from_ref(value)),
        })
        .collect::<Vec<_>>();
    let prepared = instance.prepare_initial_turn(&inputs).unwrap();
    assert_eq!(prepared.effect_intents().count(), 0);
    prepared.abort();
}

#[cfg(feature = "resident-artifact")]
#[test]
fn activation_with_computed_trigger_stays_dormant_during_initial_publication() {
    let source =
        "~state := 0\nevent := state + 1\n~count := 0\n~> event { count = count + 1 }\ncount\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 77),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    instance
        .prepare_initial_turn(&[])
        .unwrap()
        .publish()
        .unwrap();
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(0.0))
    );
    instance
        .prepare_turn_values_with_activation_triggers(&[], &[])
        .unwrap()
        .publish()
        .unwrap();
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(0.0))
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn activation_structural_patterns_and_computed_samples_are_canonical_and_stable() {
    let number = |x| ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(x));
    let row = |xs: &[f64]| ValueDataDraft::Matrix(xs.iter().copied().map(number).collect());
    let cases = [
        (
            "event := pulse<((f64,f64),f64)>\n~selected := 0\n~> event\n  | ((x, y), z) => { selected = x * 100 + y * 10 + z }\nselected\n",
            ValueDataDraft::Tuple(Box::new([
                ValueDataDraft::Tuple(Box::new([number(1.0), number(2.0)])),
                number(3.0),
            ])),
            number(123.0),
        ),
        (
            "event := pulse<[f64]:1,2>\n~selected := 0\n~> event\n  | [left, right] => { selected = left * 10 + right }\nselected\n",
            row(&[1.0, 2.0]),
            number(12.0),
        ),
        (
            "event := pulse<[f64]:1,4>\n~selected := 0\n~> event\n  | [head | rest] => { selected = head + rest[1] + rest[3] }\nselected\n",
            row(&[1.0, 2.0, 3.0, 4.0]),
            number(7.0),
        ),
        (
            "event := pulse<[f64]:1,4>\n~selected := 0\n~> event\n  | [x, ..., x] => { selected = x + 10 }\n  | * => { selected = -1 }\nselected\n",
            row(&[1.0, 2.0, 3.0, 1.0]),
            number(11.0),
        ),
        (
            "expected := 2\nevent := pulse<[f64]:1,2>\n~selected := 0\n~> event\n  | [head, expected + 0] => { selected = head }\n  | * => { selected = -1 }\nselected\n",
            row(&[1.0, 2.0]),
            number(1.0),
        ),
        (
            "sample(value<f64>) => <f64>\n  | value + 0.\nexpected := 2\nevent := pulse<[f64]:1,2>\n~selected := 0\n~> event\n  | [head, sample(expected)] => { selected = head }\n  | * => { selected = -1 }\nselected\n",
            row(&[1.0, 2.0]),
            number(1.0),
        ),
    ];
    for (source, data, expected) in cases {
        check_activation_pattern(source, data, expected);
    }
}

#[cfg(feature = "resident-artifact")]
fn check_activation_pattern(case: &str, data: ValueDataDraft, expected: ValueDataDraft) {
    use mech_engine::__resident::CapturedValueInput;
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();

    let compiled = CanonicalSourceFrontend
        .compile_document(&document(case))
        .unwrap_or_else(|error| {
            panic!("canonical activation pattern did not compile: {case}\n{error:?}")
        });
    let artifact = compiled.compile_artifact().unwrap_or_else(|error| {
        panic!("canonical activation artifact did not validate: {case}\n{error:?}")
    });
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    for (ordinal, program) in [&artifact, &decoded].into_iter().enumerate() {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 80 + ordinal as u32),
            program,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        let topology = instance.structural_probe();
        let input = &instance.plan.inputs[0];
        let slot = input.slot;
        let artifact_slot = input.artifact_slot;
        let value = mech_core::ValueDraft {
            schema: program.inputs()[0].schema,
            shape_values: Box::new([]),
            data: data.clone(),
        }
        .finalize(&mech_core::snapshot::SnapshotValidationContext::new(
            program.schemas(),
        ))
        .unwrap();
        // Equal data on two distinct admitted turns must fire twice.
        for _ in 0..2 {
            instance
                .prepare_turn_values_with_activation_triggers(
                    &[CapturedValueInput {
                        slot,
                        value: &value,
                    }],
                    &[artifact_slot],
                )
                .unwrap()
                .publish()
                .unwrap();
            assert_eq!(
                instance
                    .copied_output(0)
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                expected,
                "{case}"
            );
            assert_eq!(instance.structural_probe(), topology, "{case}");
        }
    }
}

#[test]
fn activation_enum_coverage_accepts_fixed_shape_payload_bindings() {
    let source = "<event> := :pair<[f64]:1,2> | :idle\nvalue<event> := :pair([1 2])\n~selected := 0\n~> value\n  | :pair([left, right]) => { selected = left * 10 + right }\n  | :idle => { selected = -1 }\nselected\n";
    CanonicalSourceFrontend
        .compile_document_with_nominal_origin(&document(source), &nominal_origin())
        .unwrap_or_else(|error| panic!("fixed enum payload activation did not compile: {error:?}"))
        .compile_artifact()
        .unwrap();
}

#[test]
fn ordinary_match_bytecode_rejects_activation_only_sampled_patterns() {
    let source = "expected := 2\nevent := [1 2]\n~selected := 0\n~> event\n  | [head, expected + 0] => { selected = head }\n  | * => { selected = -1 }\nselected\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut sections = mech_engine::encode_program_artifact_sections(&artifact).unwrap();
    let mut graph: serde_json::Value = serde_json::from_slice(&sections.nodes).unwrap();
    let activation = graph["nodes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|node| node["body"].get("Activation").is_some())
        .unwrap();
    let declaration = activation["body"]["Activation"].take();
    activation["body"] = serde_json::json!({"Match": declaration});
    sections.nodes = serde_json::to_vec(&graph).unwrap();
    let error = mech_engine::decode_program_artifact_sections(&sections).unwrap_err();
    assert!(format!("{error:?}").contains("invalid structural match pattern"));
}

#[test]
fn activation_bytecode_rejects_payload_literals_as_exhaustive_variants() {
    let source = "<choice> := :some<f64> | :none\nvalue<choice> := :none\n~selected := 0\n~> value\n  | :some(0) => { selected = 1 }\n  | :none => { selected = 2 }\n  | * => { selected = 3 }\nselected\n";
    let artifact = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(&document(source), &nominal_origin())
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut sections = mech_engine::encode_program_artifact_sections(&artifact).unwrap();
    let mut graph: serde_json::Value = serde_json::from_slice(&sections.nodes).unwrap();
    let arms = graph["nodes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find_map(|node| node["body"].get_mut("Activation"))
        .unwrap()["arms"]
        .as_array_mut()
        .unwrap();
    let payload_literal = arms[0]["pattern"].clone();
    arms[2]["pattern"] = payload_literal;
    sections.nodes = serde_json::to_vec(&graph).unwrap();
    let error = mech_engine::decode_program_artifact_sections(&sections).unwrap_err();
    assert!(format!("{error:?}").contains("non-exhaustive match"));
}

#[cfg(feature = "resident-artifact")]
#[test]
fn activation_register_commit_is_atomic_and_retryable() {
    let source = "~x := 0\n~y := 0\n~> tick {\n  next-x := x + 1\n  next-y := y + 2\n  x = next-x\n  y = next-y\n}\n(x, y)\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let budget = ManagedMemoryBudget::new(8 * 1024 * 1024);
    let mut instance = activate_with_options(
        ReactiveInstanceId::new(0x540, 90),
        &decoded,
        &catalog,
        &ActivationFacts::default(),
        ResidentActivationOptions {
            memory_budget: Some(budget.clone()),
            ..ResidentActivationOptions::default()
        },
    )
    .unwrap();

    instance.turn(&[]).unwrap();
    let published = instance
        .copied_output(0)
        .unwrap()
        .canonical_data_draft()
        .unwrap();
    let epoch = instance.published_epoch();
    budget.inject_snapshot_import_failure_after(0);
    assert!(instance.turn(&[]).is_err());
    assert_eq!(instance.published_epoch(), epoch);
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        published
    );

    instance.turn(&[]).unwrap();
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::Tuple(
            [2.0, 4.0]
                .map(|value| ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(value)))
                .into()
        )
    );
}

#[test]
fn activation_preflight_rejects_invalid_scope_contracts() {
    let assert_code = |source: &str, expected: &str| {
        let error = CanonicalSourceFrontend
            .compile_document(&document(source))
            .err()
            .unwrap_or_else(|| panic!("{expected}: source unexpectedly compiled\n{source}"));
        assert_eq!(error.code, expected, "{source}\n{error:?}");
    };
    assert_code(
        "event := 0\n~x := 0\n~> event + 1 { x = 1 }\nx\n",
        "source-semantics/invalid-activation-trigger",
    );
    assert_code(
        "~event := 0\n~> event { event = event + 1 }\nevent\n",
        "source-semantics/activation-trigger-write",
    );
    assert_code(
        "event := 0\n~x := 0\n~> event { ~local := 1\n x = local }\nx\n",
        "source-semantics/activation-mutable-definition",
    );
    assert_code(
        "event := 1\n~x := 0\n~> event\n  | 1 => { x = 1 }\nx\n",
        "source-semantics/non-exhaustive-match",
    );
    assert_code(
        "event := 1\n~x := 0\n~> event\n  | * => { x = 1 }\n  | value => { x = value }\nx\n",
        "source-semantics/unreachable-activation-arm",
    );
    assert_code(
        "event := 1\ntick := 0\n~x := 0\n~> event {\n  ~> tick { x = 1 }\n}\nx\n",
        "source-semantics/activation-definition-unsupported",
    );
    assert_code(
        "event := 1\n~x := 0\n~> event {\n  @temporary := test://resource\n}\nx\n",
        "source-semantics/activation-definition-unsupported",
    );
    assert_code(
        "left := 0\nright := 0\n~x := 0\n~> left { x = x + 1 }\n~> right { x = x + 10 }\nx\n",
        "source-semantics/multiple-activation-state-owners",
    );
    assert_code(
        "left := 0\nright := 0\n~x := 0\n~> left\n  | * => { x = x + 1 }\n~> right { x = x + 10 }\nx\n",
        "source-semantics/multiple-activation-state-owners",
    );
    assert_code(
        "event := 0\n~x := 0\nx = x + 1\n~> event { x = x + 10 }\nx\n",
        "source-semantics/activation-state-writer-conflict",
    );
    assert_code(
        "event := 0\n~x := 0\n~> event { x = x + 10 }\nx = x + 1\nx\n",
        "source-semantics/activation-state-writer-conflict",
    );
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
fn checked_machine_failure(source: &str) -> mech_engine::SourceSemanticError {
    CanonicalSourceFrontend
        .compile_document_projection_with_grants(
            "main",
            &document(source),
            None,
            &Default::default(),
            &Default::default(),
            &Default::default(),
            Default::default(),
            None,
            None,
            None,
            |_, _| Ok(None),
        )
        .err()
        .unwrap_or_else(|| panic!("checked invalid machine compiled: {source}"))
}

#[test]
fn declared_fsm_diagnostics_reject_invalid_declarations_calls_and_transitions() {
    let assert_code = |source: &str, expected: &str| {
        let error = CanonicalSourceFrontend
            .compile_document(&document(source))
            .err()
            .unwrap_or_else(|| panic!("{expected}: source unexpectedly compiled"));
        assert_eq!(error.code, expected, "{source}\n{error:?}");
        #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
        {
            let checked = checked_machine_failure(source);
            assert_eq!(checked.code, expected, "{source}\n{checked:?}");
            assert_eq!(checked.anchor, error.anchor, "{source}\n{checked:?}");
        }
    };
    let specification = "#Machine(left<u64>, right<u64>) => <u64>\n  | :Start(left<u64>, right<u64>)\n  | :Done(value<u64>).\n";
    let implementation = "#Machine(left, right) -> :Start(left, right)\n  :Start(left, right) -> :Done(left + right)\n  :Done(value) => value.\n";

    assert_code("#Missing(1u64)\n", "source-semantics/unknown-fsm");
    assert_code(
        &format!("{specification}{implementation}#Machine(1u64)\n"),
        "source-semantics/missing-fsm-argument",
    );
    assert_code(
        &format!("{specification}{implementation}#Machine(left: 1u64, left: 2u64)\n"),
        "source-semantics/duplicate-fsm-argument",
    );
    assert_code(
        &format!("{specification}{implementation}#Machine(left: 1u64, extra: 2u64)\n"),
        "source-semantics/unknown-fsm-argument",
    );
    assert_code(
        &format!("{specification}{implementation}#Machine(true, 2u64)\n"),
        "source-semantics/incompatible-fsm-argument",
    );
    assert_code(
        &format!("{specification}{implementation}#Machine(right: true, left: 1u64)\n"),
        "source-semantics/incompatible-fsm-argument",
    );
    assert_code(
        &format!(
            "{specification}#Machine(left, right) -> :Missing\n  :Start(left, right) -> :Done(left + right)\n  :Done(value) => value.\n#Machine(1u64, 2u64)\n"
        ),
        "source-semantics/unknown-fsm-state",
    );
    assert_code(
        &format!(
            "{specification}#Machine(left, right) -> :Start(true, right)\n  :Start(left, right) -> :Done(left + right)\n  :Done(value) => value.\n#Machine(1u64, 2u64)\n"
        ),
        "source-semantics/incompatible-fsm-state-payload",
    );
    assert_code(
        &format!(
            "{specification}#Machine(left, right) -> :Start(left, right)\n  :Start(left, right) -> :Done(left + right)\n  :Done(value) => true.\n#Machine(1u64, 2u64)\n"
        ),
        "source-semantics/incompatible-fsm-output",
    );
    assert_code(
        &format!("{specification}{specification}{implementation}#Machine(1u64, 2u64)\n"),
        "source-semantics/duplicate-fsm-specification",
    );
    assert_code(
        &format!(
            "{specification}#Machine(left, left) -> :Start(left, left)\n  :Start(left, right) -> :Done(left + right)\n  :Done(value) => value.\n#Machine(1u64, 2u64)\n"
        ),
        "source-semantics/duplicate-fsm-implementation-parameter",
    );
    assert_code(
        "#Partial(value<u64>) => <u64>\n  | :Start(value<u64>)\n  | :Done(value<u64>).\n#Partial(value) -> :Start(value)\n  :Start(value)\n    | value == 0u64 -> :Done(value)\n  :Done(value) => value.\n#Partial(1u64)\n",
        "source-semantics/non-exhaustive-fsm",
    );
    assert_code(
        "#Partial(value<u64>) => <u64>\n  | :Start(value<u64>)\n  | :Done(value<u64>).\n#Partial(value) -> :Start(value)\n  :Start(0u64) -> :Done(0u64)\n  :Done(value) => value.\n#Partial(1u64)\n",
        "source-semantics/non-exhaustive-fsm",
    );
    assert_code(
        "#PartialPair() => <u64>\n  | :Pair(left<u64>, right<u64>)\n  | :Done(value<u64>).\n#PartialPair() -> :Pair(1u64, 0u64)\n  :Pair(x, y)\n    | x == 0u64 -> :Done(y)\n  :Pair(y, x)\n    | x > 0u64 -> :Done(y)\n  :Done(value) => value.\n#PartialPair()\n",
        "source-semantics/non-exhaustive-fsm",
    );
    assert_code(
        "#Loop() => <u64>\n  | :Start.\n#Loop() -> :Start\n  :Start => #Loop().\n#Loop()\n",
        "source-semantics/recursive-fsm-invocation",
    );
    assert_code(
        "#First() => <u64>\n  | :Start.\n#Second() => <u64>\n  | :Start.\n#First() -> :Start\n  :Start => #Second().\n#Second() -> :Start\n  :Start => #First().\n#First()\n",
        "source-semantics/recursive-fsm-invocation",
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_guards_and_multi_value_states_use_one_control_owner() {
    let traffic = "#TrafficLight(steps<u64>) => <u64>\n  | :Red(steps<u64>)\n  | :Green(steps<u64>)\n  | :Yellow(steps<u64>)\n  | :Done(out<u64>).\n#TrafficLight(steps) -> :Red(steps)\n  :Red(steps)\n    | steps > 0u64 -> :Green(steps - 1u64)\n    | steps == 0u64 -> :Done(0u64)\n  :Green(steps)\n    | steps > 0u64 -> :Yellow(steps - 1u64)\n    | steps == 0u64 -> :Done(0u64)\n  :Yellow(steps)\n    | steps > 0u64 -> :Red(steps - 1u64)\n    | steps == 0u64 -> :Done(0u64)\n  :Done(out) => out.\n#TrafficLight(6u64)\n";
    execute_document(traffic, [(vec![], ValueDataDraft::U64(0))]);

    let fibonacci = "#Fibonacci(n<u64>) => <u64>\n  | :Compute(n<u64>, a<u64>, b<u64>)\n  | :Done(n<u64>).\n#Fibonacci(n) -> :Compute(n, 0u64, 1u64)\n  :Compute(n, a, b)\n    | n > 0u64 -> :Compute(n - 1u64, b, a + b)\n    | n == 0u64 -> :Done(a)\n  :Done(n) => n.\n#Fibonacci(10u64)\n";
    execute_document(fibonacci, [(vec![], ValueDataDraft::U64(55))]);
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_carries_sequences_whose_lengths_change() {
    let source = r#"#Grow(steps<u64>, last<u64>) => <u64>
  | :Grow(values<[u64]>, remaining<u64>)
  | :Read(values<[u64]>).
#Grow(steps, last) -> :Grow([0u64], steps)
  :Grow(values, remaining)
    | remaining > 0u64 -> :Grow([value + i | value <- values, i <- 1u64..=2u64], remaining - 1u64)
    | remaining == 0u64 -> :Read(values)
  :Read(values) => values[last].
#Grow(steps<u64>, last<u64>)
"#;
    let compiled = CanonicalSourceFrontend
        .compile_document_with_nominal_origin(
            &document(&source.replace("#Grow(steps<u64>, last<u64>)\n", "#Grow(3u64, 8u64)\n")),
            &nominal_origin(),
        )
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    assert!(artifact.schemas().entries().any(|entry| {
        matches!(entry.schema().body(), SchemaBody::Enum { variants, .. }
            if variants.iter().any(|variant| {
                variant.name == "Grow"
                    && matches!(variant.payload.as_ref(), Some(SchemaBody::Tuple(fields))
                        if matches!(fields.first(), Some(SchemaBody::Matrix { element, .. })
                            if element.as_ref() == &SchemaBody::UnsignedInteger(IntegerWidth::W64)))
            }))
    }), "the state must retain the declared sequence kind");
    for (steps, last, expected) in [(0, 1, 0), (1, 2, 2), (3, 8, 6)] {
        execute_document(
            &source.replace(
                "#Grow(steps<u64>, last<u64>)\n",
                &format!("#Grow({steps}u64, {last}u64)\n"),
            ),
            [(vec![], ValueDataDraft::U64(expected))],
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn string_literal_matches_a_tuple_component_by_contents() {
    let source = r#"selected := (command<string>, 1u64)?
  | ("oct", *) => 1u64
  | * => 0u64.
selected
"#;
    let exact = ["oct".to_owned()];
    let different = ["octal".to_owned()];
    execute_document(
        source,
        [
            (vec![ResidentValueRef::String(&exact)], ValueDataDraft::U64(1)),
            (vec![ResidentValueRef::String(&different)], ValueDataDraft::U64(0)),
            (vec![ResidentValueRef::String(&exact)], ValueDataDraft::U64(1)),
        ],
    );
}

#[cfg(all(
    feature = "semantic-compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn host_observation_schema_refines_only_its_declared_read() {
    use mech_core::{ExecutionResourceRequest, ResourceDelivery, ResourceIntent, SchemaDraft};
    use mech_engine::draft16::Optimizations;
    use std::sync::Arc;

    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = Arc::new(catalog.build().unwrap());
    let name = "@sensor/sample";
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let compile = |read: &str, port: &str, suffix: &str| {
            let source = format!(
                "@sensor := test-resource://unit/frame{{:read({read})}}\nx := @sensor/sample\nx\n{suffix}"
            );
            let schema = SchemaDraft {
                body: SchemaBody::UnsignedInteger(IntegerWidth::W64),
                dimension_parameters: Box::new([]),
            };
            CanonicalSourceFrontend::default().compile_document_projection_with_grants(
                "app",
                &document(&source),
                Some(catalog.clone()),
                &[(port.to_owned(), schema)].into(),
                &Default::default(),
                &Default::default(),
                options,
                None,
                None,
                None,
                |_, _| Ok(None),
            )
        };
        for read in ["sample", "sample<u64>"] {
            let (graph, _) = compile(read, name, "").unwrap();
            assert_eq!(graph.program().inputs.len(), 1);
            assert_eq!(graph.program().inputs[0].name, name);
            let request = ExecutionResourceRequest {
                base_uri: "test-resource://unit/frame".to_owned(),
                path: "sample".to_owned(),
                context_name: "sensor".to_owned(),
                operation: "read".to_owned(),
                intent: ResourceIntent::Read,
                delivery: ResourceDelivery::Live,
            };
            let graph = graph.bind_resource_input(name, request).unwrap();
            assert!(graph.program().inputs.is_empty());
            graph.compile_artifact().unwrap();
        }
        let alias = "@other := test-resource://unit/frame{:read(sample)}\ny := @other/sample\n";
        let error = compile("sample", name, alias)
            .err()
            .expect("a separate read needs its own schema");
        assert!(
            error.message.contains("observation") && error.message.contains("@other/sample"),
            "{error}"
        );
        for (read, port, expected) in [
            (
                "sample<f64>",
                name,
                "conflicts with the declared observation",
            ),
            ("sample", "@sensor/other", "no declared observation"),
            ("sample", "@other/sample", "no declared observation"),
        ] {
            let error = compile(read, port, "")
                .err()
                .expect("undeclared or conflicting port");
            assert!(error.message.contains(expected), "{error}");
        }
    }
}

#[cfg(all(
    feature = "semantic-compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn checked_catalog_arguments_capture_the_visible_state_version() -> mech_core::MResult<()> {
    use mech_core::{MechExecutionServices, ValueCell};
    use mech_engine::__resident::{
        FrozenEkfCompilationServices, compile_frozen_ekf_source, frozen_ekf_compiler_catalog,
    };
    use mech_engine::draft16::Optimizations;

    let source = include_str!("../../../tests/architecture/resident-activation/ekf-source-v1.mec");
    let mut host = FrozenEkfCompilationServices::default();
    let reference = compile_frozen_ekf_source(source, &mut host)?;
    let request = &reference.resource_request;
    let mut plan = FrozenEkfCompilationServices::default();
    let schema =
        ValueCell::from_snapshot(plan.plan_resource_read_output(request)?)?.closed_schema_body()?;
    let name = "@trace/sample";
    let schemas = [(
        name.to_owned(),
        mech_core::SchemaDraft {
            body: schema,
            dimension_parameters: Box::new([]),
        },
    )]
    .into();
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let (graph, _) = CanonicalSourceFrontend::default()
            .compile_document_projection_with_grants(
                "app",
                &document(source),
                Some(frozen_ekf_compiler_catalog()?),
                &schemas,
                &Default::default(),
                &Default::default(),
                options,
                None,
                None,
                None,
                |_, _| Ok(None),
            )
            .unwrap();
        let reads = graph
            .program()
            .nodes
            .iter()
            .filter(|node| {
                node.operation()
                    .is_some_and(|op| op.canonical_name() == "core/assign")
                    && matches!(node.inputs.as_ref(), [SourceValue::State(_)])
            })
            .count();
        assert_eq!(reads, 4);
        let artifact = graph
            .bind_resource_input(name, request.clone())
            .unwrap()
            .compile_artifact()
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for product in [&artifact, &decoded] {
            assert_eq!(
                product
                    .slots()
                    .iter()
                    .filter(|slot| slot.role == mech_engine::SlotRole::State)
                    .count(),
                2
            );
            assert_eq!(
                product.nodes().len(),
                reference.source_artifact.nodes().len()
            );
        }
    }
    Ok(())
}

#[cfg(all(
    feature = "semantic-compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn standalone_checked_operators_respect_the_installed_distribution() {
    use mech_engine::draft16::Optimizations;
    use std::sync::Arc;

    let empty = Arc::new(mech_core::FunctionCatalog::empty());
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let compile = |source: &str, catalog: Option<Arc<mech_core::FunctionCatalog>>| {
            CanonicalSourceFrontend::default().compile_document_projection_with_grants(
                "app",
                &document(source),
                catalog,
                &Default::default(),
                &Default::default(),
                &Default::default(),
                options,
                None,
                None,
                None,
                |_, _| Ok(None),
            )
        };
        for (source, expected) in [
            ("x := [1 2]\nx'\n", "matrix/transpose"),
            ("x := [1 2]\nx === [1 2]\n", "compare/seq"),
        ] {
            let (graph, _) = compile(source, None).unwrap();
            assert!(
                graph
                    .source_map()
                    .nodes
                    .iter()
                    .any(|node| node.operation == expected)
            );
            graph.compile_artifact().unwrap();
            assert!(compile(source, Some(empty.clone())).is_err());
        }
        // Availability through syntax never publishes a named function.
        assert!(compile("x := compare/seq(1,2)\n", None).is_err());
    }
}

#[cfg(all(
    feature = "semantic-compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
fn check_projected_result(source: &str, expected: ValueDataDraft) {
    use mech_engine::draft16::Optimizations;
    use std::sync::Arc;

    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = Arc::new(catalog.build().unwrap());
    let doc = document(source);
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let (graph, _) = CanonicalSourceFrontend::default()
            .compile_document_projection_with_grants(
                "app",
                &doc,
                Some(catalog.clone()),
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
        let original = graph.compile_artifact().unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for artifact in [&original, &decoded] {
            let mut instance = activate(
                ReactiveInstanceId::new(0x548, 1),
                artifact,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap_or_else(|e| panic!("{source} failed to activate: {e:?}"));
            instance
                .turn(&[])
                .unwrap_or_else(|e| panic!("{source}: {e:?}"));
            assert_eq!(
                instance
                    .copied_output(0)
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                expected
            );
        }
    }
}

#[cfg(all(
    feature = "semantic-compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn checked_index_literals_ranges_and_comparisons_preserve_exact_ordinals() {
    check_projected_result(
        "n := 18446744073709551615<index>\nn\n",
        ValueDataDraft::Index(u64::MAX),
    );
    for (op, low, high) in [
        ("==", true, false),
        ("!=", false, true),
        ("<", false, true),
        ("<=", true, true),
        (">", false, false),
        (">=", true, false),
    ] {
        check_projected_result(
            &format!(
                "xs := [9007199254740992<index> 9007199254740993<index>]\n9007199254740992<index> {op} xs\n"
            ),
            ValueDataDraft::Matrix(
                vec![ValueDataDraft::Bool(low), ValueDataDraft::Bool(high)].into(),
            ),
        );
    }
    check_projected_result(
        "xs := [9007199254740992<index> 9007199254740993<index>]\nxs > 9007199254740992<index>\n",
        ValueDataDraft::Matrix(
            vec![ValueDataDraft::Bool(false), ValueDataDraft::Bool(true)].into(),
        ),
    );
    for (bounds, values) in [
        ("1<index>..=3<index>", vec![1, 2, 3]),
        ("1<index>..2<index>..=5<index>", vec![1, 3, 5]),
        ("1<index>..3<index>", vec![1, 2]),
    ] {
        check_projected_result(
            &format!("ids := {bounds}\nids\n"),
            ValueDataDraft::Matrix(values.into_iter().map(ValueDataDraft::Index).collect()),
        );
    }
    for invalid in [
        "0<index>",
        "1.5<index>",
        "18446744073709551616<index>",
        "1<index>..=3u64",
    ] {
        let source = format!("n := {invalid}\n");
        assert!(
            CanonicalSourceFrontend::default()
                .check_module(&document(&source), "app", &[], None)
                .is_err(),
            "{source}"
        );
    }
}

#[cfg(all(
    feature = "semantic-compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn checked_relative_ranges_use_the_selected_extent_for_reads_and_writes() {
    for (selection, values) in [
        ("xs[-1..=-2]", vec![4, 3]),
        ("xs[2..=-1]", vec![2, 3, 4]),
        ("xs[:,-1..=-2]", vec![4, 3]),
        ("xs[-2..-1]", vec![3]),
        ("xs[-1..=-2] = [9u64; 8u64]\nxs", vec![1, 2, 8, 9]),
    ] {
        let source = format!("~xs := [1u64 2u64 3u64 4u64]\n{selection}\n");
        check_projected_result(
            &source,
            ValueDataDraft::Matrix(values.into_iter().map(ValueDataDraft::U64).collect()),
        );
    }
}

#[cfg(all(
    feature = "semantic-compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn checked_integer_formatting_preserves_the_representation_of_refined_values() {
    for (source, expected) in [
        ("n := 12u64\nanswer := n - 2u64\nanswer<string>\n", "10"),
        ("n<u64:1..=10> := 7\nn<string>\n", "7"),
        ("n<u64:1..=10> := 8\ns<string> := n\ns\n", "8"),
        (
            "n := 18446744073709551615u64\nanswer := n - 1u64\nanswer<string>\n",
            "18446744073709551614",
        ),
    ] {
        check_projected_result(source, ValueDataDraft::String(expected.into()));
    }
}

#[cfg(all(
    feature = "semantic-compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn checked_set_rows_keep_canonical_order_and_actual_cardinality() {
    for (expr, expected) in [
        ("result<[u64]> := left\nresult", vec![1, 2, 3]),
        ("result<[u64]> := {x | x <- left, x > 9u64}\nresult", vec![]),
        ("left<[u64]>", vec![1, 2, 3]),
        ("result := right\nresult<[u64]>", vec![2, 4]),
    ] {
        let source = format!(
            "left<{{u64}}> := [3u64 1u64 2u64 1u64]\nright<{{u64}}> := [2u64 4u64]\n{expr}\n"
        );
        check_projected_result(
            &source,
            ValueDataDraft::Matrix(expected.into_iter().map(ValueDataDraft::U64).collect()),
        );
    }
}

#[cfg(all(
    feature = "resident-artifact",
    feature = "semantic-compiler",
    not(feature = "no_std")
))]
#[test]
fn checked_generator_annotations_resolve_aliases_and_optional_payloads() {
    for source in [
        "<count> := <u64>\nvalues := [20u64 22u64]\n[x | x<count> <- values]\n",
        "a<u64?> := 20u64\nb<u64?> := 22u64\n[x | x<u64> <- [a b]]\n",
        "[x | x<u64> <- [\"20\" \"bad\" \"22\"]]\n",
        "a<u64?> := 20u64\nb<u64?> := 22u64\n[x | (x<u64>, *) <- [(a,true) (b,false)]]\n",
    ] {
        check_projected_result(
            source,
            ValueDataDraft::Matrix(Box::new([ValueDataDraft::U64(20), ValueDataDraft::U64(22)])),
        );
    }
}

#[cfg(all(
    feature = "resident-artifact",
    feature = "semantic-compiler",
    not(feature = "no_std")
))]
#[test]
fn checked_machine_returns_tuple_fields_in_source_order() {
    let source = "#Bounds(start<u64>, stop<u64>) => <(u64,u64)>\n  | :Done(left<u64>, right<u64>).\n#Bounds(start, stop) -> :Done(start, stop)\n  :Done(left, right) => (left, right).\n#Bounds(20u64, 22u64)\n";
    check_projected_result(
        source,
        ValueDataDraft::Tuple([ValueDataDraft::U64(20), ValueDataDraft::U64(22)].into()),
    );
}

#[cfg(all(
    feature = "semantic-compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn checked_tuple_arm_binds_guard_and_result_without_leaking_fields() {
    for (a, b, want) in [(20, 22, 42), (22, 20, 22)] {
        let source = format!(
            "bounds := ({a}u64, {b}u64)\nresult := bounds?\n  | (left, right), left < right => left + right\n  | (left, right) => left.\nresult\n"
        );
        check_projected_result(&source, ValueDataDraft::U64(want));
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_lowers_structured_state_and_output_values_recursively() {
    let source = "#Pair(left<u64>, right<u64>) => <(u64,u64)>\n  | :Start(left<u64>, right<u64>)\n  | :Later(pair<(u64,u64)>).\n#Pair(left, right) -> :Start(left, right)\n  :Start(left, right) -> :Later((left, right))\n  :Later((left, right)) => (left, right).\n#Pair(20u64, 22u64)\n";
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    check_projected_result(
        source,
        ValueDataDraft::Tuple([ValueDataDraft::U64(20), ValueDataDraft::U64(22)].into()),
    );
    execute_document(
        source,
        [(
            vec![],
            ValueDataDraft::Tuple([ValueDataDraft::U64(20), ValueDataDraft::U64(22)].into()),
        )],
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_async_transition_resumes_on_a_distinct_later_turn() {
    let source = "#Deferred() => <u64>\n  | :Start\n  | :Middle(value<u64>)\n  | :Later(value<u64>)\n  | :Done(value<u64>).\n#Deferred() -> :Start\n  :Start ~> :Middle(40u64)\n  :Middle(value) ~> :Later(value + 1u64)\n  :Later(value) -> :Done(value + 1u64)\n  :Done(value) => value.\n#Deferred()\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap_or_else(|error| panic!("canonical async FSM did not compile: {error:?}"));
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();

    for (ordinal, artifact) in [&artifact, &decoded].into_iter().enumerate() {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 20 + ordinal as u32),
            artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();

        let epoch = instance.published_epoch();
        let prepared = instance.prepare_turn(&[]).unwrap();
        assert!(prepared.copied_output(0).is_err());
        prepared.abort();
        assert_eq!(instance.published_epoch(), epoch);
        assert!(!instance.has_ready_continuation());
        assert!(instance.output_borrow(0).is_none());

        instance.turn(&[]).unwrap();
        assert!(instance.has_ready_continuation());
        assert_eq!(instance.ready_continuation_count(), 1);
        assert!(instance.output_borrow(0).is_none());
        assert!(instance.copied_output(0).is_err());

        instance.turn(&[]).unwrap();
        assert!(instance.has_ready_continuation());
        assert_eq!(instance.ready_continuation_count(), 1);
        assert!(instance.output_borrow(0).is_none());

        instance.turn(&[]).unwrap();
        assert!(!instance.has_ready_continuation());
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            ValueDataDraft::U64(42)
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn interactive_constant_aliases_keep_output_readiness_aligned() {
    let source = "selected := 40\n~counter := 0\ncounter += 1\n1\n";
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = std::sync::Arc::new(catalog.build().unwrap());
    let compiled = CanonicalSourceFrontend
        .compile_interactive_document_with_catalog(&document(source), catalog.clone())
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();

    for (ordinal, artifact) in [&artifact, &decoded].into_iter().enumerate() {
        let selected = artifact
            .outputs()
            .iter()
            .position(|output| {
                output
                    .interactive_binding
                    .as_ref()
                    .is_some_and(|binding| binding.lexical_name == "selected")
            })
            .unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 70 + ordinal as u32),
            artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        instance.turn(&[]).unwrap();
        assert!(
            (0..artifact.outputs().len()).all(|output| instance.output_borrow(output).is_some())
        );
        assert_eq!(
            instance
                .copied_output(selected)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(40.0))
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_publishes_output_and_continuation_atomically() {
    let source = "#Publishing() => <u64>\n  | :Start\n  | :Middle\n  | :Later\n  | :Done.\n#Publishing() -> :Start\n  :Start\n    => 7u64\n    ~> :Middle\n  :Middle ~> :Later\n  :Later -> :Done\n  :Done => 9u64.\n#Publishing()\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap_or_else(|error| panic!("canonical publishing FSM did not compile: {error:?}"));
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();

    for (ordinal, artifact) in [&artifact, &decoded].into_iter().enumerate() {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 25 + ordinal as u32),
            artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();

        let epoch = instance.published_epoch();
        let prepared = instance.prepare_turn(&[]).unwrap();
        assert!(prepared.output_borrow(0).is_some());
        assert_eq!(
            prepared
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            ValueDataDraft::U64(7)
        );
        prepared.abort();
        assert_eq!(instance.published_epoch(), epoch);
        assert!(!instance.has_ready_continuation());
        assert!(instance.output_borrow(0).is_none());

        instance.turn(&[]).unwrap();
        assert!(instance.has_ready_continuation());
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            ValueDataDraft::U64(7)
        );

        instance.turn(&[]).unwrap();
        assert!(instance.has_ready_continuation());
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            ValueDataDraft::U64(7)
        );

        instance.turn(&[]).unwrap();
        assert!(!instance.has_ready_continuation());
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            ValueDataDraft::U64(9)
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn fsm_publication_admission_counts_live_arm_bindings() {
    let source = "#Publishing(kept<string>, published<string>) => <string>\n  | :Start(kept<string>)\n  | :Later.\n#Publishing(kept, published) -> :Start(kept)\n  :Start(kept)\n    => published\n    ~> :Later\n  :Later => published.\n#Publishing(kept<string>, published<string>)\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 86),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    let kept = ["k".repeat((mech_core::RESIDENT_MAX_BYTES * 3 / 8) as usize)];
    let published = ["p".repeat((mech_core::RESIDENT_MAX_BYTES * 3 / 8) as usize)];
    let inputs = [
        CapturedSignalInput {
            slot: instance.plan.inputs[0].slot,
            value: ResidentValueRef::String(&kept),
        },
        CapturedSignalInput {
            slot: instance.plan.inputs[1].slot,
            value: ResidentValueRef::String(&published),
        },
    ];

    let epoch = instance.published_epoch();
    assert!(instance.turn(&inputs).is_err());
    assert_eq!(instance.published_epoch(), epoch);
    assert!(!instance.has_ready_continuation());
}

#[cfg(feature = "resident-artifact")]
#[test]
fn fsm_publication_replacement_admission_counts_the_previous_value() {
    let source = "#Publishing() => <string>\n  | :Start\n  | :Middle\n  | :Later.\n#Publishing() -> :Start\n  :Start\n    => signal<string>\n    ~> :Middle\n  :Middle\n    => signal\n    ~> :Later\n  :Later => signal.\n#Publishing()\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 87),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    let first = ["a".repeat((mech_core::RESIDENT_MAX_BYTES * 3 / 8) as usize)];
    let first_input = [CapturedSignalInput {
        slot: instance.plan.inputs[0].slot,
        value: ResidentValueRef::String(&first),
    }];
    instance.turn(&first_input).unwrap();
    assert!(instance.has_ready_continuation());

    let second = ["b".repeat((mech_core::RESIDENT_MAX_BYTES * 3 / 8) as usize)];
    let second_input = [CapturedSignalInput {
        slot: instance.plan.inputs[0].slot,
        value: ResidentValueRef::String(&second),
    }];
    let published_epoch = instance.published_epoch();
    assert!(instance.turn(&second_input).is_err());
    assert_eq!(instance.published_epoch(), published_epoch);
    assert!(instance.has_ready_continuation());
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_retains_its_last_publication_across_later_suspensions() {
    let source = "#Publishing() => <f64>\n  | :Start\n  | :Middle\n  | :Later\n  | :Done.\n#Publishing() -> :Start\n  :Start\n    => 7\n    ~> :Middle\n  :Middle ~> :Later\n  :Later -> :Done\n  :Done => 9.\nvalue := #Publishing()\nvalue + signal<f64>\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap_or_else(|error| panic!("canonical publishing FSM did not compile: {error:?}"));
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();

    for (ordinal, artifact) in [&artifact, &decoded].into_iter().enumerate() {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 90 + ordinal as u32),
            artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        for (input, expected) in [(1.0, 8.0), (2.0, 9.0)] {
            instance
                .turn(&[CapturedSignalInput {
                    slot: instance.plan.inputs[0].slot,
                    value: ResidentValueRef::F64(&[input]),
                }])
                .unwrap();
            assert_eq!(
                instance
                    .copied_output(0)
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(expected))
            );
            assert!(instance.has_ready_continuation());
        }
    }
}

#[test]
fn declared_fsm_bytecode_rejects_malformed_typed_continuation_operations() {
    let source = "#Publishing() => <u64>\n  | :Start\n  | :Later.\n#Publishing() -> :Start\n  :Start\n    => 7u64\n    ~> :Later\n  :Later => 9u64.\n#Publishing()\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let sections = mech_engine::encode_program_artifact_sections(&artifact).unwrap();
    mech_engine::decode_program_artifact_sections(&sections).unwrap();
    let graph = String::from_utf8(sections.nodes.clone()).unwrap();
    assert!(graph.contains("\"body\":\"Publish\""), "{graph}");

    for malformed in ["Suspend", "Recur"] {
        let mut sections = sections.clone();
        sections.nodes = graph
            .replacen(
                "\"body\":\"Publish\"",
                &format!("\"body\":\"{malformed}\""),
                1,
            )
            .into_bytes();
        assert!(
            mech_engine::decode_program_artifact_sections(&sections).is_err(),
            "malformed {malformed} operation must fail typed artifact admission"
        );
    }

    fn reference_publish_local(value: &mut serde_json::Value) -> bool {
        match value {
            serde_json::Value::Object(object) => {
                let block = object.get("id").and_then(serde_json::Value::as_u64);
                if let (Some(block), Some(operations)) = (
                    block,
                    object
                        .get_mut("operations")
                        .and_then(serde_json::Value::as_array_mut),
                ) && let Some(publish_index) = operations.iter().position(|operation| {
                    operation.get("body").is_some_and(|body| body == "Publish")
                }) {
                    let publish_node = operations[publish_index]["node"].as_u64().unwrap();
                    let insert = publish_index + 1;
                    for operation in &mut operations[insert..] {
                        let node = operation["node"].as_u64().unwrap();
                        operation["node"] = serde_json::json!(node + 1);
                    }
                    let mut duplicate = operations[publish_index].clone();
                    duplicate["node"] = serde_json::json!(insert);
                    duplicate["inputs"] = serde_json::json!([
                        {"Local": {"block": block, "node": publish_node}}
                    ]);
                    operations.insert(insert, duplicate);
                    if let Some(local) = object
                        .get_mut("yield_value")
                        .and_then(|yielded| yielded.get_mut("Local"))
                        && local["node"]
                            .as_u64()
                            .is_some_and(|node| node >= insert as u64)
                    {
                        local["node"] = serde_json::json!(local["node"].as_u64().unwrap() + 1);
                    }
                    return true;
                }
                object.values_mut().any(reference_publish_local)
            }
            serde_json::Value::Array(values) => values.iter_mut().any(reference_publish_local),
            _ => false,
        }
    }

    let mut publish_local = sections.clone();
    let mut graph: serde_json::Value = serde_json::from_slice(&publish_local.nodes).unwrap();
    assert!(reference_publish_local(&mut graph));
    publish_local.nodes = serde_json::to_vec(&graph).unwrap();
    let error = mech_engine::decode_program_artifact_sections(&publish_local).unwrap_err();
    assert!(
        format!("{error:?}").contains("publication locals cannot be referenced"),
        "{error:?}"
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_continuation_retains_lexical_captures() {
    let source = "#Captured(value<f64>) => <f64>\n  | :Start\n  | :Later.\n#Captured(value) -> :Start\n  :Start ~> :Later\n  :Later => value.\n#Captured(signal<f64>)\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap_or_else(|error| panic!("canonical captured FSM did not compile: {error:?}"));
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();

    for (ordinal, artifact) in [&artifact, &decoded].into_iter().enumerate() {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 30 + ordinal as u32),
            artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        let first = [10.0];
        let changed = [99.0];
        let turn = |instance: &mut mech_engine::__resident::ReactiveInstance, value: &[f64]| {
            let inputs = [CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::F64(value),
            }];
            instance.turn(&inputs).unwrap();
        };

        turn(&mut instance, &first);
        assert!(instance.output_borrow(0).is_none());
        turn(&mut instance, &changed);
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(10.0))
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_continuation_freezes_derived_capture_locations() {
    let source = "#Captured(value<f64>) => <f64>\n  | :Start\n  | :Later.\n#Captured(value) -> :Start\n  :Start ~> :Later\n  :Later => value + 1.\nderived := signal<f64> + 1\n#Captured(derived)\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 83),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    for value in [10.0, 99.0] {
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::F64(&[value]),
            }])
            .unwrap();
    }
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(12.0))
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn resident_activation_rejects_non_input_live_fsm_captures() {
    use mech_engine::__resident::ResidentActivationError;

    let source = "#Captured(value<f64>) => <f64>\n  | :Start\n  | :Later.\n#Captured(value) -> :Start\n  :Start ~> :Later\n  :Later => value.\nderived := signal<f64> + 1\n#Captured(derived)\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut sections = mech_engine::encode_program_artifact_sections(&artifact).unwrap();
    let mut graph: serde_json::Value = serde_json::from_slice(&sections.nodes).unwrap();
    fn mark_derived_capture_live(value: &mut serde_json::Value) -> bool {
        match value {
            serde_json::Value::Object(object) => {
                if let Some(captures) = object
                    .get_mut("Match")
                    .and_then(|matched| matched.get_mut("captures"))
                    .and_then(serde_json::Value::as_array_mut)
                    && let Some(capture) = captures.iter_mut().find(|capture| {
                        capture
                            .as_array()
                            .and_then(|fields| fields.get(2))
                            .and_then(serde_json::Value::as_bool)
                            == Some(true)
                    })
                {
                    capture[2] = serde_json::Value::Bool(false);
                    return true;
                }
                object.values_mut().any(mark_derived_capture_live)
            }
            serde_json::Value::Array(values) => values.iter_mut().any(mark_derived_capture_live),
            _ => false,
        }
    }
    assert!(mark_derived_capture_live(&mut graph));
    sections.nodes = serde_json::to_vec(&graph).unwrap();
    let artifact = mech_engine::decode_program_artifact_sections(&sections).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    assert!(matches!(
        activate(
            ReactiveInstanceId::new(0x540, 84),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
        ),
        Err(ResidentActivationError::UnsupportedControlLayout { .. })
    ));
}

#[cfg(feature = "resident-artifact")]
#[test]
fn replacement_continuation_admission_counts_the_retained_frame() {
    let source = "#Repeat(value<string>) => <string>\n  | :Start\n  | :Again.\n#Repeat(value) -> :Start\n  :Start ~> :Again\n  :Again ~> :Again.\n#Repeat(signal<string>)\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 85),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    let payload = ["x".repeat((mech_core::RESIDENT_MAX_BYTES / 2 + 1024) as usize)];
    let input = [CapturedSignalInput {
        slot: instance.plan.inputs[0].slot,
        value: ResidentValueRef::String(&payload),
    }];

    instance.turn(&input).unwrap();
    let suspended_epoch = instance.published_epoch();
    assert!(instance.has_ready_continuation());
    assert!(instance.turn(&[]).is_err());
    assert_eq!(instance.published_epoch(), suspended_epoch);
    assert!(instance.has_ready_continuation());
}

#[cfg(feature = "resident-artifact")]
#[test]
fn resumed_fsm_body_admission_counts_the_active_frame() {
    let source = "#Captured(value<string>) => <string>\n  | :Start\n  | :Later.\n#Captured(value) -> :Start\n  :Start ~> :Later\n  :Later => value.\n#Captured(signal<string>)\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 88),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    let payload = ["x".repeat((mech_core::RESIDENT_MAX_BYTES / 2 + 1024) as usize)];
    let input = [CapturedSignalInput {
        slot: instance.plan.inputs[0].slot,
        value: ResidentValueRef::String(&payload),
    }];

    instance.turn(&input).unwrap();
    let suspended_epoch = instance.published_epoch();
    assert!(instance.has_ready_continuation());
    assert!(instance.turn(&[]).is_err());
    assert_eq!(instance.published_epoch(), suspended_epoch);
    assert!(instance.has_ready_continuation());
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_resume_keeps_arguments_and_reads_external_inputs_live() {
    let source = "#Captured(value<f64>) => <f64>\n  | :Start\n  | :Later.\n#Captured(value) -> :Start\n  :Start ~> :Later\n  :Later => value + signal.\n#Captured(signal<f64>)\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for (ordinal, artifact) in [&artifact, &decoded].into_iter().enumerate() {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 81 + ordinal as u32),
            artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        for value in [10.0, 99.0] {
            let input = [value];
            let inputs = [CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::F64(&input),
            }];
            instance.turn(&inputs).unwrap();
        }
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(109.0))
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_continuation_owns_managed_composite_captures() {
    let source = "#CapturedTuple(value<(f64,f64)>) => <(f64,f64)>\n  | :Start\n  | :Later.\n#CapturedTuple(value) -> :Start\n  :Start ~> :Later\n  :Later => value.\n#CapturedTuple((10, 20))\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap_or_else(|error| panic!("canonical tuple FSM did not compile: {error:?}"));
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let expected = ValueDataDraft::Tuple(
        [10.0, 20.0]
            .map(|value| ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(value)))
            .into(),
    );

    for (ordinal, artifact) in [&artifact, &decoded].into_iter().enumerate() {
        let mut instance = activate(
            ReactiveInstanceId::new(0x540, 35 + ordinal as u32),
            artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        instance.turn(&[]).unwrap();
        assert!(instance.output_borrow(0).is_none());
        assert!(instance.has_ready_continuation());
        instance.turn(&[]).unwrap();
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            expected
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_statement_and_block_transitions_share_the_arm_control_block() {
    let source = "#Code() => <u64>\n  | :Start\n  | :Done(value<u64>).\n#Code() -> :Start\n  :Start\n    -> x := 40u64\n    -> {y := x + 1u64\n        z := y + 1u64}\n    -> :Done(z)\n  :Done(value) => value.\n#Code()\n";
    execute_document(source, [(vec![], ValueDataDraft::U64(42))]);
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_failed_yields_and_resumes_preserve_the_published_continuation() {
    let source = "#Atomic(seed<f64>) => <f64>\n  | :Start\n  | :Later(value<f64>)\n  | :Done(value<f64>).\n#Atomic(seed) -> :Start\n  :Start ~> :Later(seed)\n  :Later(value) -> :Done(value + 1)\n  :Done(value) => value.\n#Atomic(signal<f64>)\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let artifact = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let budget = ManagedMemoryBudget::new(8 * 1024 * 1024);
    let mut instance = activate_with_options(
        ReactiveInstanceId::new(0x540, 40),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
        ResidentActivationOptions {
            memory_budget: Some(budget.clone()),
            ..ResidentActivationOptions::default()
        },
    )
    .unwrap();
    let turn = |instance: &mut mech_engine::__resident::ReactiveInstance, value: &[f64]| {
        let input = [CapturedSignalInput {
            slot: instance.plan.inputs[0].slot,
            value: ResidentValueRef::F64(value),
        }];
        instance.turn(&input)
    };

    let epoch = instance.published_epoch();
    budget.inject_snapshot_import_failure_after(0);
    assert!(turn(&mut instance, &[41.0]).is_err());
    assert_eq!(instance.published_epoch(), epoch);
    assert!(!instance.has_ready_continuation());
    assert!(instance.output_borrow(0).is_none());

    turn(&mut instance, &[41.0]).unwrap();
    let suspended_epoch = instance.published_epoch();
    assert!(instance.has_ready_continuation());
    assert!(instance.output_borrow(0).is_none());

    budget.inject_snapshot_import_failure_after(0);
    assert!(turn(&mut instance, &[99.0]).is_err());
    assert_eq!(instance.published_epoch(), suspended_epoch);
    assert!(instance.has_ready_continuation());
    assert!(instance.output_borrow(0).is_none());

    turn(&mut instance, &[99.0]).unwrap();
    assert!(!instance.has_ready_continuation());
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(42.0))
    );
}

#[cfg(all(
    feature = "compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn recursive_calls_retain_static_callbacks_in_their_original_positions() {
    use mech_engine::draft16::{Optimizations, Program};
    use std::sync::Arc;

    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = Arc::new(catalog.build().unwrap());
    let frontend = CanonicalSourceFrontend::default();
    // Both callbacks have the same type. Only the original targets, in their
    // original positions, may cross a recursive call without a runtime edge.
    for (next, valid) in [
        ("advance, advance(amount), finish", true),
        ("finish, advance(amount), advance", false),
    ] {
        let source = format!(
            r#"inc(x<u64>) => <u64> := x + 1u64.
twice(x<u64>) => <u64> := x + x.
walk(n<u64>, advance<(u64) => u64>, amount<u64>, finish<(u64) => u64>) => result<u64> :=
  result := (n == 0u64)? | true => finish(amount) | * => walk(n - 1u64, {next}).
relay(f<(u64) => u64>, g<(u64) => u64>) => <u64> := walk(3u64, f, 2u64, g).
relay(inc, twice)
"#
        );
        let tree = mech_syntax::draft16::parse_document(&source).unwrap();
        let module = frontend
            .check_module(&tree, "app", &[], Some(catalog.clone()))
            .unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let checked = |options| {
            frontend.compile_resolved_sources(
                &[(0, "app", tree.clone())],
                1,
                &program,
                catalog.clone(),
                options,
            )
        };
        for graph in [
            frontend.compile_document(&tree),
            checked(Optimizations::NONE),
            checked(Optimizations::ALL),
        ] {
            if !valid {
                let error = graph.err().expect("swapped callbacks must be rejected");
                assert_eq!(error.code, "source-semantics/recursive-callback-change");
                continue;
            }
            let artifact = graph.unwrap().compile_artifact().unwrap();
            let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
            let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
            for artifact in [&artifact, &decoded] {
                let mut instance = activate(
                    ReactiveInstanceId::new(0x540, 43),
                    artifact,
                    &catalog,
                    &ActivationFacts::default(),
                )
                .unwrap();
                instance.turn(&[]).unwrap();
                assert_eq!(
                    instance
                        .copied_output(0)
                        .unwrap()
                        .canonical_data_draft()
                        .unwrap(),
                    ValueDataDraft::U64(10)
                );
            }
        }
    }
}

#[cfg(all(
    feature = "compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn declared_fsm_saved_ticket_moves_only_on_publication() {
    use mech_engine::draft16::{Optimizations, Program};
    use std::sync::Arc;

    let source = r#"<ticket!> ::= <{id<u64>}>
finish(t<ticket!>) => <u64> := t.id.
#Hold() => <u64>
  | :Start(t<ticket>)
  | :Saved(t<ticket>)
  | :Ready(t<ticket>).
#Hold() -> :Start(ticket({id: 7u64}))
  :Start(x) ~> :Saved(x)
  :Saved(x) ~> :Ready(x)
  :Ready(x) => finish(x).
#Hold()
"#;
    let tree = mech_syntax::draft16::parse_document(source).unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = Arc::new(catalog.build().unwrap());
    let frontend = CanonicalSourceFrontend::default();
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
        let encoded = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
        for (ordinal, artifact) in [&artifact, &decoded].into_iter().enumerate() {
            let mut instance = activate(
                ReactiveInstanceId::new(0x540, 45 + ordinal as u32),
                artifact,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            let initial = instance.published_epoch();
            let first = instance.prepare_initial_turn(&[]).unwrap();
            assert!(first.will_have_ready_continuation());
            first.abort();
            assert_eq!(instance.published_epoch(), initial);
            assert!(!instance.has_suspended_continuation());
            assert_eq!(instance.continuation_wakeup(), None);
            instance
                .prepare_initial_turn(&[])
                .unwrap()
                .publish()
                .unwrap();

            // Both suspensions belong to one control node. The saved frame's
            // wakeup must survive an abort and expire when its successor commits.
            let saved = instance.continuation_wakeup().unwrap();
            let saved_epoch = instance.published_epoch();
            let next = instance.prepare_continuation_turn(&[]).unwrap();
            assert!(next.will_have_ready_continuation());
            assert!(next.output_borrow(0).is_none());
            next.abort();
            assert_eq!(instance.published_epoch(), saved_epoch);
            assert_eq!(instance.ready_continuation_count(), 1);
            assert!(instance.accepts_continuation_wakeup(saved));
            instance
                .prepare_continuation_turn(&[])
                .unwrap()
                .publish()
                .unwrap();
            let ready = instance.continuation_wakeup().unwrap();
            assert_ne!(saved, ready);
            assert!(!instance.accepts_continuation_wakeup(saved));
            assert_eq!(instance.ready_continuation_count(), 1);

            // finish ran in the candidate. Neither its result nor its consumption
            // of the saved ticket can escape an aborted or dropped candidate.
            let ready_epoch = instance.published_epoch();
            for explicit in [true, false] {
                let candidate = instance.prepare_continuation_turn(&[]).unwrap();
                assert!(!candidate.will_have_ready_continuation());
                assert_eq!(
                    candidate
                        .copied_output(0)
                        .unwrap()
                        .canonical_data_draft()
                        .unwrap(),
                    ValueDataDraft::U64(7)
                );
                if explicit {
                    candidate.abort();
                } else {
                    drop(candidate);
                }
                assert_eq!(instance.published_epoch(), ready_epoch);
                assert_eq!(instance.ready_continuation_count(), 1);
                assert!(instance.accepts_continuation_wakeup(ready));
                assert!(instance.output_borrow(0).is_none());
            }
            instance
                .prepare_continuation_turn(&[])
                .unwrap()
                .publish()
                .unwrap();
            assert!(!instance.has_suspended_continuation());
            assert_eq!(instance.ready_continuation_count(), 0);
            assert!(!instance.accepts_continuation_wakeup(ready));
            assert_eq!(
                instance
                    .copied_output(0)
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                ValueDataDraft::U64(7)
            );
        }
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_wakeup_rejects_reset_and_replacement_generations() {
    use mech_engine::__resident::{ResidentActivationError, StateMigrationPolicy};

    let source = "#Resettable() => <u64>\n  | :Start\n  | :Later(value<u64>)\n  | :Done(value<u64>).\n#Resettable() -> :Start\n  :Start ~> :Later(41u64)\n  :Later(value) -> :Done(value + 1u64)\n  :Done(value) => value.\n#Resettable()\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let replacement_source = source.replace("value + 1u64", "value + 2u64");
    let replacement = CanonicalSourceFrontend
        .compile_document(&document(&replacement_source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(
        &mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap(),
    )
    .unwrap();
    let decoded_replacement = mech_engine::decode_program_artifact_bytecode_v1(
        &mech_engine::encode_program_artifact_bytecode_v1(&replacement).unwrap(),
    )
    .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for (artifact, replacement) in [(&artifact, &replacement), (&decoded, &decoded_replacement)] {
        for migration in [
            StateMigrationPolicy::PreserveCompatibleRejectIncompatible,
            StateMigrationPolicy::PreserveCompatibleResetIncompatible,
        ] {
            let mut instance = activate(
                ReactiveInstanceId::new(0x540, 50),
                artifact,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            instance.turn(&[]).unwrap();
            let stale = instance.continuation_wakeup().unwrap();
            assert!(instance.accepts_continuation_wakeup(stale));
            let epoch = instance.published_epoch();
            let hash = instance.published_state_hash();
            let plan_generation = instance.plan.plan_generation;
            let layout_generation = instance.plan.layout_generation;

            let mut reset = activate(
                instance.id.checked_next_generation().unwrap(),
                artifact,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            reset.turn(&[]).unwrap();
            assert!(reset.has_ready_continuation());
            assert!(!reset.accepts_continuation_wakeup(stale));

            // An identical plan is a no-op, but replacing a plan must not
            // silently discard its captured frame or generation-bound wakeup.
            instance
                .reactivate(artifact, &catalog, &ActivationFacts::default(), migration)
                .unwrap();
            assert_eq!(
                instance.reactivate(
                    replacement,
                    &catalog,
                    &ActivationFacts::default(),
                    migration,
                ),
                Err(ResidentActivationError::SuspendedContinuationMigration),
            );
            assert_eq!(instance.plan.program_revision, artifact.revision());
            assert_eq!(instance.plan.plan_generation, plan_generation);
            assert_eq!(instance.plan.layout_generation, layout_generation);
            assert_eq!(instance.published_epoch(), epoch);
            assert_eq!(instance.published_state_hash(), hash);
            assert!(instance.has_suspended_continuation());
            assert_eq!(instance.ready_continuation_count(), 1);
            assert!(instance.accepts_continuation_wakeup(stale));
            assert!(instance.output_borrow(0).is_none());

            instance.turn(&[]).unwrap();
            assert!(!instance.has_suspended_continuation());
            assert_eq!(
                instance
                    .copied_output(0)
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                ValueDataDraft::U64(42),
            );
            instance
                .reactivate(
                    replacement,
                    &catalog,
                    &ActivationFacts::default(),
                    migration,
                )
                .unwrap();
            assert_eq!(instance.plan.program_revision, replacement.revision());
            assert_ne!(instance.plan.plan_generation, plan_generation);
            assert!(!instance.accepts_continuation_wakeup(stale));
            assert!(!instance.has_ready_continuation());
            instance.turn(&[]).unwrap();
            assert!(instance.has_ready_continuation());
            assert!(!instance.accepts_continuation_wakeup(stale));
            instance.turn(&[]).unwrap();
            assert!(!instance.has_suspended_continuation());
            assert_eq!(
                instance
                    .copied_output(0)
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                ValueDataDraft::U64(43),
            );
        }
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn declared_fsm_wakeup_drains_are_bounded_and_fair_across_instances() {
    use mech_engine::resident::ResidentContinuationScheduler;

    let source = "#Chain() => <u64>\n  | :Start\n  | :Middle\n  | :Later\n  | :Done.\n#Chain() -> :Start\n  :Start ~> :Middle\n  :Middle ~> :Later\n  :Later -> :Done\n  :Done => 42u64.\n#Chain()\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut left = activate(
        ReactiveInstanceId::new(0x540, 60),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    let mut right = activate(
        ReactiveInstanceId::new(0x540, 61),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    left.turn(&[]).unwrap();
    right.turn(&[]).unwrap();

    let mut scheduler = ResidentContinuationScheduler::new();
    let first = scheduler.collect_ready(&[&left, &right], 1);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].instance(), left.id);
    assert!(left.accepts_continuation_wakeup(first[0]));
    left.turn(&[]).unwrap();
    assert!(left.has_ready_continuation());
    assert!(right.has_ready_continuation());

    let second = scheduler.collect_ready(&[&left, &right], 1);
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].instance(), right.id);
    assert!(right.accepts_continuation_wakeup(second[0]));
    right.turn(&[]).unwrap();
    assert!(left.has_ready_continuation());
    assert!(right.has_ready_continuation());

    let third = scheduler.collect_ready(&[&left, &right], 1);
    assert_eq!(third.len(), 1);
    assert_eq!(third[0].instance(), left.id);
    assert!(left.accepts_continuation_wakeup(third[0]));
    assert!(!left.accepts_continuation_wakeup(first[0]));
}

#[cfg(feature = "resident-artifact")]
#[test]
fn one_turn_resumes_only_one_of_two_ready_fsm_nodes() {
    let source = "#Chain() => <u64>\n  | :Start\n  | :Middle\n  | :Done.\n#Chain() -> :Start\n  :Start ~> :Middle\n  :Middle -> :Done\n  :Done => 42u64.\nleft := #Chain()\nright := #Chain()\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 72),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    instance.turn(&[]).unwrap();
    assert_eq!(instance.ready_continuation_count(), 2);
    instance.turn(&[]).unwrap();
    assert_eq!(instance.ready_continuation_count(), 1);
}

#[cfg(feature = "resident-artifact")]
#[test]
fn completed_fsm_roots_do_not_restart_during_the_same_continuation_drain() {
    let source = "#Chain() => <u64>\n  | :Start\n  | :Done.\n#Chain() -> :Start\n  :Start ~> :Done\n  :Done => 42u64.\nleft := #Chain()\nright := #Chain()\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 84),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    instance.turn(&[]).unwrap();
    assert_eq!(instance.ready_continuation_count(), 2);
    instance.turn(&[]).unwrap();
    assert_eq!(instance.ready_continuation_count(), 1);
    instance.turn(&[]).unwrap();
    assert_eq!(instance.ready_continuation_count(), 0);
}

#[cfg(feature = "resident-artifact")]
#[test]
fn repeated_fsm_yields_rotate_ready_roots_within_one_instance() {
    let source = "#Chain() => <u64>\n  | :Start\n  | :Middle\n  | :Later\n  | :Done.\n#Chain() -> :Start\n  :Start ~> :Middle\n  :Middle ~> :Later\n  :Later -> :Done\n  :Done => 42u64.\nleft := #Chain()\nright := #Chain()\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 73),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    instance.turn(&[]).unwrap();
    assert_eq!(instance.ready_continuation_count(), 2);
    let first = instance.continuation_wakeup().unwrap();
    instance.turn(&[]).unwrap();
    assert_eq!(instance.ready_continuation_count(), 2);
    let second = instance.continuation_wakeup().unwrap();
    assert!(!second.same_root(first));
    instance.turn(&[]).unwrap();
    let third = instance.continuation_wakeup().unwrap();
    assert!(third.same_root(first));
    assert_ne!(third, first);
    assert!(!instance.accepts_continuation_wakeup(first));
    assert!(instance.accepts_continuation_wakeup(third));
    instance.turn(&[]).unwrap();
    let fourth = instance.continuation_wakeup().unwrap();
    assert!(fourth.same_root(second));
    assert!(!instance.accepts_continuation_wakeup(second));
    instance.turn(&[]).unwrap();
    assert_eq!(instance.ready_continuation_count(), 0);
}

#[cfg(feature = "resident-artifact")]
#[test]
fn downstream_fsm_output_stays_unavailable_until_resume() {
    let source = "#Deferred() => <u64>\n  | :Start\n  | :Done.\n#Deferred() -> :Start\n  :Start ~> :Done\n  :Done => 41u64.\nresult := #Deferred()\nplus := result + 1u64\n";
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = std::sync::Arc::new(catalog.build().unwrap());
    let artifact = CanonicalSourceFrontend
        .compile_interactive_document_with_catalog(&document(source), catalog.clone())
        .unwrap()
        .compile_artifact()
        .unwrap();
    let plus = artifact
        .outputs()
        .iter()
        .position(|output| {
            output
                .interactive_binding
                .as_ref()
                .is_some_and(|binding| binding.lexical_name == "plus")
        })
        .unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 74),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    instance.turn(&[]).unwrap();
    assert!(instance.has_ready_continuation());
    assert!(instance.output_borrow(plus).is_none());
    assert!(instance.copied_output(plus).is_err());
    instance.turn(&[]).unwrap();
    assert_eq!(
        instance
            .copied_output(plus)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::U64(42)
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn state_writers_wait_for_unpublished_fsm_dependencies() {
    let source = "#Deferred() => <f64>\n  | :Start\n  | :Done.\n#Deferred() -> :Start\n  :Start ~> :Done\n  :Done => 41.\nlive := signal<f64>\ndeferred := #Deferred()\n~total<f64> := 0.0\ntotal += deferred + live\ntotal\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 85),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    for value in [1.0, 1.0] {
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::F64(&[value]),
            }])
            .unwrap();
    }
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(42.0))
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn fresh_fsm_waits_for_an_unpublished_upstream_continuation() {
    let source = "#Inner() => <f64>\n  | :Start\n  | :Done.\n#Inner() -> :Start\n  :Start ~> :Done\n  :Done => 41.\n#Outer(value<f64>, live<f64>) => <f64>\n  | :Start(value<f64>, live<f64>)\n  | :Done(value<f64>).\n#Outer(value, live) -> :Start(value, live)\n  :Start(value, live) ~> :Done(value + live)\n  :Done(value) => value.\n#Outer(#Inner(), signal<f64>)\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 75),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    let turn = |instance: &mut mech_engine::__resident::ReactiveInstance, value: f64| {
        instance
            .turn(&[CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::F64(&[value]),
            }])
            .unwrap();
    };

    turn(&mut instance, 1.0);
    assert_eq!(instance.ready_continuation_count(), 1);
    assert!(instance.output_borrow(0).is_none());

    turn(&mut instance, 1.0);
    assert_eq!(instance.ready_continuation_count(), 1);
    assert!(instance.output_borrow(0).is_none());

    turn(&mut instance, 99.0);
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(42.0))
    );
}

#[test]
fn nested_fsm_suspension_is_rejected_during_source_admission() {
    let source = "#Inner() => <u64>\n  | :Start\n  | :Later\n  | :Done.\n#Inner() -> :Start\n  :Start ~> :Later\n  :Later -> :Done\n  :Done => 7u64.\n#Outer() => <u64>\n  | :Start\n  | :Done(value<u64>).\n#Outer() -> :Start\n  :Start -> :Done(#Inner())\n  :Done(value) => value.\n#Outer()\n";
    let error = CanonicalSourceFrontend
        .compile_document(&document(source))
        .err()
        .unwrap();
    assert_eq!(
        error.code,
        "source-semantics/unsupported-nested-fsm-suspension"
    );
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    {
        let checked = checked_machine_failure(source);
        assert_eq!(checked.code, error.code);
        assert_eq!(checked.anchor, error.anchor);
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn nested_synchronous_fsm_publications_lower_to_the_nested_owner() {
    use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId, ValueDataDraft};
    use mech_engine::__resident::{ActivationFacts, activate};

    let source = "#Inner() => <u64>\n  | :Start\n  | :Later.\n#Inner() -> :Start\n  :Start\n    => 7u64\n    -> :Later\n  :Later => 9u64.\n#Outer() => <u64>\n  | :Start\n  | :Done(value<u64>).\n#Outer() -> :Start\n  :Start -> :Done(#Inner())\n  :Done(value) => value.\n#Outer()\n";
    let artifact = CanonicalSourceFrontend
        .compile_document(&document(source))
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x540, 88),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();

    instance.turn(&[]).unwrap();
    assert_eq!(
        instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::U64(9)
    );
}

#[test]
fn maximum_depth_structured_fsm_values_roundtrip() {
    let nested_value = |wrappers| {
        let mut value = ":x".to_owned();
        for _ in 0..wrappers {
            value = format!(":some({value})");
        }
        value
    };
    let value = nested_value(31);
    let compiled = CanonicalSourceFrontend
        .compile_expression(&expression(&format!("#machine -> {value}")))
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let sections = mech_engine::encode_program_artifact_sections(&artifact).unwrap();
    mech_engine::decode_program_artifact_sections(&sections).unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();

    let beyond_limit = nested_value(32);
    let compiled = CanonicalSourceFrontend
        .compile_expression(&expression(&format!("#machine -> {beyond_limit}")))
        .unwrap();
    let result = compiled.compile_artifact();
    assert!(
        matches!(
            result,
            Err(mech_engine::ArtifactBuildError::InvalidControl {
                reason: "FSM value admission limit",
                ..
            })
        ),
        "{result:?}"
    );
}

#[test]
fn fsm_values_predeclare_late_input_annotations() {
    let compiled = CanonicalSourceFrontend
        .compile_expression(&expression("#machine -> x -> x<u8>"))
        .unwrap();
    assert_eq!(compiled.program().inputs.len(), 1);
    assert!(matches!(
        compiled
            .schemas()
            .get(compiled.program().inputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::UnsignedInteger(IntegerWidth::W8)
    ));
    assert_eq!(
        compiled.program().nodes[0].inputs.as_ref(),
        &[SourceValue::Input(0), SourceValue::Input(0)]
    );
    compiled
        .compile_artifact()
        .expect("FSM value annotations must be occurrence-order independent");
}

#[test]
fn declared_fsm_bodies_predeclare_late_input_annotations() {
    let source = "#Reads() => <u8>\n  | :Start\n  | :Later.\n#Reads() -> :Start\n  :Start\n    => signal\n    ~> :Later\n  :Later => signal<u8>.\n#Reads()\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .expect("declared FSM inputs must be occurrence-order independent");
    assert_eq!(compiled.program().inputs.len(), 1);
    assert!(matches!(
        compiled
            .schemas()
            .get(compiled.program().inputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::UnsignedInteger(IntegerWidth::W8)
    ));
    compiled
        .compile_artifact()
        .expect("declared FSM input annotations must close the control block");
}

#[test]
fn declared_fsm_input_predeclaration_preserves_every_lexical_scope() {
    let source = "#Scoped(seed<u8>) => <u8>\n  | :Start(value<u8>).\n#Scoped(seed) -> :Start(seed)\n  :Start(value)\n    -> intermediate := seed<u8> + value<u8>\n    => intermediate.\n#Scoped(7u8)\n";
    let compiled = CanonicalSourceFrontend
        .compile_document(&document(source))
        .expect("FSM parameters, state binders, and preceding locals must remain lexical");
    assert!(compiled.program().inputs.is_empty());
    compiled.compile_artifact().unwrap();
}

#[cfg(feature = "resident-artifact")]
#[test]
fn typed_fsm_fails_closed_until_the_resident_continuation_owner_lands() {
    use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId};
    use mech_engine::__resident::{ActivationFacts, ResidentActivationError, activate};

    let compiled = CanonicalSourceFrontend
        .compile_expression(&expression("#machine -> :ready"))
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let catalog = FunctionCatalogBuilder::new().build().unwrap();

    assert!(matches!(
        activate(
            ReactiveInstanceId::new(0x540, 0),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
        ),
        Err(ResidentActivationError::UnsupportedControlLayout { node })
            if node == mech_core::NodeId(0)
    ));
}

#[test]
fn recovered_trees_never_construct_partial_semantics() {
    let error = CanonicalSourceFrontend
        .compile_expression(&recovered_expression("1 +"))
        .err()
        .expect("recovered syntax must be rejected");
    assert_eq!(error.code, "source-semantics/recovered-syntax");
    assert_eq!(error.anchor.document, DocumentId(0x540));
    assert_eq!(error.anchor.revision, Revision(4));
    assert_eq!(error.anchor.range.start, TextSize(3));
    assert_eq!(error.anchor.range.end, TextSize(3));
}

#[test]
fn calls_ranges_subscripts_and_patterns_keep_their_canonical_roles() {
    let call = CanonicalSourceFrontend
        .compile_expression(&expression("math/add(left: 1, 2)"))
        .unwrap();
    let node = call.program().nodes.last().unwrap();
    assert_eq!(
        node.operation()
            .expect("ordinary operation fixture")
            .canonical_name(),
        "math/add"
    );
    assert_eq!(
        call.source_map().nodes.last().unwrap().detail.as_deref(),
        Some("math/add(left,)")
    );
    call.compile_artifact()
        .expect("a declared source call must carry its maintained contract");

    let range = CanonicalSourceFrontend
        .compile_expression(&expression("1..2..=10"))
        .unwrap();
    assert_eq!(
        range.source_map().nodes.last().unwrap().operation,
        "range/inclusive-increment"
    );
    assert!(matches!(
        range.contracts().last().unwrap().as_ref().unwrap().outputs[0].construction,
        OutputConstruction::Build { ref postcondition }
            if postcondition.module_path.as_ref() == ["range"]
                && postcondition.contract_name == "inclusive-increment-output"
    ));
    assert_eq!(
        range.contracts().last().unwrap().as_ref().unwrap().outputs[0].change_detection,
        ChangeDetectionPolicy::KernelReported
    );
    let SchemaBody::Matrix {
        element,
        dimensions,
    } = range
        .schemas()
        .get(range.program().outputs[0].schema)
        .unwrap()
        .body()
    else {
        panic!("range did not produce a matrix schema")
    };
    assert!(matches!(element.as_ref(), SchemaBody::FloatingPoint(_)));
    assert_eq!(dimensions[0], mech_core::DimensionExpr::Constant(1));
    assert_eq!(dimensions[1], mech_core::DimensionExpr::Constant(5));
    let dynamic = CanonicalSourceFrontend
        .compile_expression(&expression("start..=3"))
        .unwrap();
    let schema = dynamic
        .schemas()
        .get(dynamic.program().outputs[0].schema)
        .unwrap();
    assert!(!schema.dimension_parameters().is_empty());
    range
        .compile_artifact()
        .expect("typed range must be a canonical artifact input");

    let slice = CanonicalSourceFrontend
        .compile_expression(&expression("x[1][2]"))
        .unwrap();
    let accesses = slice
        .program()
        .nodes
        .iter()
        .filter(|node| {
            node.operation()
                .expect("ordinary operation fixture")
                .canonical_name()
                == "access/scalar"
        })
        .collect::<Vec<_>>();
    assert_eq!(accesses.len(), 2);
    assert!(matches!(
        accesses[1].inputs[0],
        SourceValue::NodeOutput {
            node: _,
            output_ordinal: 0
        }
    ));

    let comprehension = CanonicalSourceFrontend
        .compile_expression(&expression("[x | x <- xs]"))
        .unwrap();
    assert_eq!(
        comprehension
            .program()
            .inputs
            .iter()
            .map(|input| input.name.as_str())
            .collect::<Vec<_>>(),
        vec!["xs"]
    );
    let mech_engine::SourceNodeBody::Comprehension(control) =
        &comprehension.program().nodes[0].body
    else {
        panic!("typed collection control")
    };
    assert!(matches!(
        control.steps.as_ref(),
        [mech_engine::ComprehensionStep::Generator {
            source: mech_engine::ComprehensionValue::Input(0),
            pattern: mech_engine::CollectionPattern::Bind { local: 0, .. },
        }]
    ));
    assert_eq!(
        control.yield_value,
        mech_engine::ComprehensionValue::Local(0)
    );
    comprehension.compile_artifact().unwrap();

    let qualified = CanonicalSourceFrontend
        .compile_expression(&expression("[y | x <- xs, y := x, y > 0]"))
        .unwrap();
    let mech_engine::SourceNodeBody::Comprehension(control) = &qualified.program().nodes[0].body
    else {
        panic!("typed qualifiers")
    };
    assert!(matches!(
        control.steps.first(),
        Some(mech_engine::ComprehensionStep::Generator { .. })
    ));
    assert!(matches!(
        control.steps.last(),
        Some(mech_engine::ComprehensionStep::Filter(_))
    ));
    assert_eq!(
        control.yield_value,
        mech_engine::ComprehensionValue::Local(0),
        "immutable alias preserves the generator binding"
    );
    assert!(control.steps.iter().any(|step| matches!(
        step,
        mech_engine::ComprehensionStep::Operation(operation)
            if matches!(
                &operation.body,
                mech_engine::ControlOperationBody::Operation { operation, .. }
                    if operation.canonical_name() == "compare/gt"
            )
    )));
    qualified.compile_artifact().unwrap();

    let destructured = CanonicalSourceFrontend
        .compile_expression(&expression("[a + b | (a<u8>, b<u8>) <- xs]"))
        .unwrap();
    let mech_engine::SourceNodeBody::Comprehension(control) = &destructured.program().nodes[0].body
    else {
        panic!("typed projections")
    };
    let mech_engine::ComprehensionStep::Generator {
        pattern: mech_engine::CollectionPattern::Tuple(fields),
        ..
    } = &control.steps[0]
    else {
        panic!("tuple projection")
    };
    assert!(matches!(
        fields.as_ref(),
        [
            mech_engine::CollectionPattern::Bind { local: 0, .. },
            mech_engine::CollectionPattern::Bind { local: 1, .. }
        ]
    ));
    let add = control
        .steps
        .iter()
        .find_map(|step| match step {
            mech_engine::ComprehensionStep::Operation(operation)
                if matches!(
                    &operation.body,
                    mech_engine::ControlOperationBody::Operation { operation, .. }
                        if operation.canonical_name() == "math/add"
                ) =>
            {
                Some(operation)
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(
        add.inputs.as_ref(),
        &[
            mech_engine::ComprehensionValue::Local(0),
            mech_engine::ComprehensionValue::Local(1)
        ]
    );
    destructured.compile_artifact().unwrap();

    let typed_pattern = CanonicalSourceFrontend
        .compile_expression(&expression("value<bool> ? | y<bool> => !y | * => false"))
        .unwrap();
    let mech_engine::SourceNodeBody::Match(control) = &typed_pattern.program().nodes[0].body else {
        panic!("typed match");
    };
    assert!(matches!(
        control.arms[0].pattern,
        mech_engine::MatchPattern::Structural(mech_engine::CollectionPattern::Bind {
            local: 0,
            ..
        })
    ));
    let parameter = &control.arms[0].body.parameters[0];
    assert_eq!(
        parameter.source,
        mech_engine::ControlParameterSource::PatternBinding(0)
    );
    assert_eq!(
        typed_pattern
            .schemas()
            .get(parameter.schema)
            .unwrap()
            .body(),
        &SchemaBody::Bool
    );
    assert_eq!(control.arms[0].body.operations.len(), 1);
    assert_eq!(typed_pattern.program().inputs.len(), 1);
    typed_pattern.compile_artifact().unwrap();
}

#[test]
fn canonical_numeric_kinds_annotations_strings_and_state_are_preserved() {
    for (source, expected) in [
        ("1u8", "u8"),
        ("0x10", "hex-i64"),
        ("0d42", "decimal-i64"),
        ("1/2", "r64"),
        ("1+2i", "c64"),
        ("1<u8>", "u8"),
    ] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        let SourceValue::Constant(id) = compiled.program().outputs[0].source else {
            panic!("{source:?} did not produce a constant")
        };
        let value = compiled.constants().get(id).unwrap();
        let actual = match value.data() {
            ValueData::U8(1) => "u8",
            ValueData::I64(16) => "hex-i64",
            ValueData::I64(42) => "decimal-i64",
            ValueData::Rational64(value) if value.numerator() == 1 && value.denominator() == 2 => {
                "r64"
            }
            ValueData::Complex64(_) => "c64",
            other => panic!("unexpected value for {source:?}: {other:?}"),
        };
        assert_eq!(actual, expected, "{source:?}");
    }

    let input = CanonicalSourceFrontend
        .compile_expression(&expression("signal<u8>"))
        .unwrap();
    assert!(matches!(
        input
            .schemas()
            .get(input.program().inputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::UnsignedInteger(IntegerWidth::W8)
    ));

    let table = CanonicalSourceFrontend
        .compile_expression(&expression("|count<u8>|1u8|"))
        .unwrap();
    let SchemaBody::Table { columns, rows } = table
        .schemas()
        .get(table.program().outputs[0].schema)
        .unwrap()
        .body()
    else {
        panic!("annotated table did not produce a table schema")
    };
    assert_eq!(columns[0].name, "count");
    assert_eq!(
        columns[0].schema,
        SchemaBody::UnsignedInteger(IntegerWidth::W8)
    );
    assert_eq!(
        rows,
        &mech_core::CardinalitySpec::Exact(mech_core::DimensionExpr::Constant(1))
    );

    let inferred_table = CanonicalSourceFrontend
        .compile_expression(&expression(
            "╭─────────╮\n│ count   │\n├─────────┤\n│   1     │\n╰─────────╯",
        ))
        .unwrap();
    let SchemaBody::Table { columns, .. } = inferred_table
        .schemas()
        .get(inferred_table.program().outputs[0].schema)
        .unwrap()
        .body()
    else {
        panic!("inferred table did not produce a table schema")
    };
    assert!(matches!(
        columns[0].schema,
        SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
    ));

    let string = CanonicalSourceFrontend
        .compile_expression(&expression("\"\\0\\u{41}\""))
        .unwrap();
    let SourceValue::Constant(id) = string.program().outputs[0].source else {
        panic!("string did not produce a constant")
    };
    assert!(
        matches!(string.constants().get(id).unwrap().data(), ValueData::String(value) if value.as_ref() == "\0A")
    );

    let state = CanonicalSourceFrontend
        .compile_definition(&definition("~state<u8> := 1"))
        .unwrap();
    assert_eq!(state.program().states.len(), 1);
    assert!(state.program().states[0].initializer.is_some());
    assert_eq!(
        state.program().nodes[0]
            .operation()
            .expect("ordinary operation fixture")
            .canonical_name(),
        "core/assign"
    );
    assert_eq!(state.program().outputs[0].source, SourceValue::State(0));
    assert_eq!(state.program().nodes[0].inputs[0], SourceValue::State(0));
    assert!(matches!(
        state
            .schemas()
            .get(state.program().states[0].schema)
            .unwrap()
            .body(),
        SchemaBody::UnsignedInteger(IntegerWidth::W8)
    ));
    state
        .compile_artifact()
        .expect("mutable definition has a resolved state contract");

    let defined = CanonicalSourceFrontend
        .compile_definition(&definition("x<u8> := 1"))
        .unwrap();
    let SourceValue::Constant(id) = defined.program().outputs[0].source else {
        panic!("annotated definition did not produce a constant")
    };
    assert!(matches!(
        defined.constants().get(id).unwrap().data(),
        ValueData::U8(1)
    ));

    let optional_input = CanonicalSourceFrontend
        .compile_expression(&expression("signal<u8?>"))
        .unwrap();
    assert!(matches!(
        optional_input
            .schemas()
            .get(optional_input.program().inputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Option(payload)
            if matches!(payload.as_ref(), SchemaBody::UnsignedInteger(IntegerWidth::W8))
    ));

    let optional_definition = CanonicalSourceFrontend
        .compile_definition(&definition("x<u8?> := 1"))
        .unwrap();
    let SourceValue::Constant(id) = optional_definition.program().outputs[0].source else {
        panic!("optional definition did not produce a constant")
    };
    assert!(matches!(
        optional_definition.constants().get(id).unwrap().data(),
        ValueData::Option(Some(value)) if matches!(value.as_ref(), ValueData::U8(1))
    ));

    let optional_literal = CanonicalSourceFrontend
        .compile_expression(&expression("1<u8?>"))
        .unwrap();
    let SourceValue::Constant(id) = optional_literal.program().outputs[0].source else {
        panic!("optional literal did not produce a constant")
    };
    assert!(matches!(
        optional_literal.constants().get(id).unwrap().data(),
        ValueData::Option(Some(value)) if matches!(value.as_ref(), ValueData::U8(1))
    ));

    let optional_kind = CanonicalSourceFrontend
        .compile_expression(&expression("<u8?>"))
        .unwrap();
    let SourceValue::Constant(id) = optional_kind.program().outputs[0].source else {
        panic!("optional kind did not produce a constant")
    };
    assert!(matches!(
        optional_kind.constants().get(id).unwrap().data(),
        ValueData::Type(_)
    ));

    let constrained_optional = CanonicalSourceFrontend
        .compile_expression(&expression("signal<u8:1..10?>"))
        .expect("fixed integer interval input annotations are admitted");
    assert!(matches!(
        constrained_optional.schemas().get(constrained_optional.program().inputs[0].schema).unwrap().body(),
        SchemaBody::Option(payload) if matches!(payload.as_ref(), SchemaBody::IntegerInterval(_))
    ));
    let matrix = CanonicalSourceFrontend
        .compile_expression(&expression("matrix<[u64]>"))
        .expect("dimensionless matrix annotations retain independent extents");
    let schema = matrix
        .schemas()
        .get(matrix.program().inputs[0].schema)
        .unwrap();
    let SchemaBody::Matrix {
        element,
        dimensions,
    } = schema.body()
    else {
        panic!("matrix annotation must retain its matrix schema");
    };
    assert_eq!(
        element.as_ref(),
        &SchemaBody::UnsignedInteger(IntegerWidth::W64)
    );
    assert_eq!(dimensions.len(), 2);
    assert_ne!(dimensions[0], dimensions[1]);
    assert_eq!(schema.dimension_parameters().len(), 2);

    let promoted = CanonicalSourceFrontend
        .compile_expression(&expression("1u8 + 2u16"))
        .unwrap();
    assert!(matches!(
        promoted
            .schemas()
            .get(promoted.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::UnsignedInteger(IntegerWidth::W16)
    ));
    let add = promoted.program().nodes.last().unwrap();
    assert!(add.inputs.iter().all(|input| {
        let SourceValue::Constant(id) = input else {
            return false;
        };
        matches!(
            promoted.constants().get(*id).unwrap().data(),
            ValueData::U16(_)
        )
    }));

    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("1u8 === 2u16"))
            .err()
            .expect("strict equality requires identical kinds")
            .code,
        "source-semantics/incompatible-comparison-kinds"
    );

    let rational_power = CanonicalSourceFrontend
        .compile_expression(&expression("1/2 ^ 2<i32>"))
        .unwrap();
    let power_inputs = &rational_power.program().nodes.last().unwrap().inputs;
    assert!(matches!(
        rational_power
            .constants()
            .get(match power_inputs[0] {
                SourceValue::Constant(id) => id,
                _ => panic!(),
            })
            .unwrap()
            .data(),
        ValueData::Rational64(_)
    ));
    assert!(matches!(
        rational_power
            .constants()
            .get(match power_inputs[1] {
                SourceValue::Constant(id) => id,
                _ => panic!(),
            })
            .unwrap()
            .data(),
        ValueData::I32(2)
    ));

    let negated = CanonicalSourceFrontend
        .compile_expression(&expression("-signal<i8>"))
        .unwrap();
    assert!(matches!(
        negated
            .contracts()
            .last()
            .unwrap()
            .as_ref()
            .unwrap()
            .outputs[0]
            .construction,
        OutputConstruction::FullWrite {
            shape: ShapeRule::SameAsInput { input: 0 }
        }
    ));

    for source in ["~state := signal", "~state := 1 + 2"] {
        let compiled = CanonicalSourceFrontend
            .compile_definition(&definition(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        assert!(compiled.program().states[0].initializer.is_some());
        compiled.compile_artifact().unwrap();
    }

    let overflow = CanonicalSourceFrontend
        .compile_expression(&expression("1.0e100<f32>"))
        .err()
        .expect("finite f64 values that overflow f32 must be rejected");
    assert_eq!(overflow.code, "source-semantics/invalid-number-literal");

    let atom = CanonicalSourceFrontend
        .compile_expression(&expression(":ready"))
        .unwrap();
    let SourceValue::Constant(id) = atom.program().outputs[0].source else {
        panic!("atom literal did not produce a constant")
    };
    assert!(matches!(
        atom.constants().get(id).unwrap().data(),
        ValueData::Atom
    ));
    assert!(matches!(
        atom.schemas()
            .get(atom.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Atom(_)
    ));

    let kind = CanonicalSourceFrontend
        .compile_expression(&expression("<u8>"))
        .unwrap();
    let SourceValue::Constant(id) = kind.program().outputs[0].source else {
        panic!("kind literal did not produce a constant")
    };
    assert!(matches!(
        kind.constants().get(id).unwrap().data(),
        ValueData::Type(_)
    ));
    assert!(matches!(
        kind.schemas()
            .get(kind.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::ReifiedType
    ));
}

#[test]
fn semantic_kind_edges_are_resolved_before_graph_emission() {
    let constrained_option = CanonicalSourceFrontend
        .compile_expression(&expression("1<u8:1..10?>"))
        .expect("lower endpoint belongs to a fixed interval");
    let SourceValue::Constant(id) = constrained_option.program().outputs[0].source else {
        panic!("constrained literal did not produce a constant")
    };
    assert!(
        matches!(constrained_option.constants().get(id).unwrap().data(),
        ValueData::Option(Some(value)) if matches!(value.as_ref(), ValueData::U8(1)))
    );
    assert!(
        matches!(constrained_option.schemas().get(constrained_option.program().outputs[0].schema).unwrap().body(),
        SchemaBody::Option(payload) if matches!(payload.as_ref(), SchemaBody::IntegerInterval(IntegerInterval::Unsigned { lower: 1, upper: 10, upper_inclusive: false, .. })))
    );

    for (source, numerator, denominator) in [("2/4", 1, 2), ("7/7", 1, 1)] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap();
        let SourceValue::Constant(id) = compiled.program().outputs[0].source else {
            panic!("{source:?} did not produce a constant")
        };
        assert!(matches!(
            compiled.constants().get(id).unwrap().data(),
            ValueData::Rational64(value)
                if value.numerator() == numerator && value.denominator() == denominator
        ));
        compiled
            .compile_artifact()
            .expect("reduced rationals must finalize");
    }

    let empty = CanonicalSourceFrontend
        .compile_expression(&expression("_<u8?>"))
        .unwrap();
    let SourceValue::Constant(id) = empty.program().outputs[0].source else {
        panic!("typed empty did not produce a constant")
    };
    assert!(matches!(
        empty.constants().get(id).unwrap().data(),
        ValueData::Option(None)
    ));
    assert!(matches!(
        empty
            .schemas()
            .get(empty.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Option(payload)
            if matches!(payload.as_ref(), SchemaBody::UnsignedInteger(IntegerWidth::W8))
    ));
    empty
        .compile_artifact()
        .expect("typed empty must be an absent optional constant");

    let late_annotation = CanonicalSourceFrontend
        .compile_expression(&expression("(signal + 1) + signal<u8>"))
        .unwrap();
    assert!(matches!(
        late_annotation
            .schemas()
            .get(late_annotation.program().inputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::UnsignedInteger(IntegerWidth::W8)
    ));
    // The later declaration fixes both occurrences of signal. Its u8
    // representation also types the open peer before either addition.
    assert!(!late_annotation.program().nodes.is_empty());
    assert!(late_annotation.program().nodes.iter().all(|node| {
        node.outputs.iter().all(|output| match output {
            mech_engine::SourceNodeOutput::Derived { schema } => matches!(
                late_annotation.schemas().get(*schema).unwrap().body(),
                SchemaBody::UnsignedInteger(IntegerWidth::W8)
            ),
            mech_engine::SourceNodeOutput::State(_) => false,
        })
    }));
    late_annotation
        .compile_artifact()
        .expect("input declarations must be resolved before consumer nodes");

    let unsigned_negation = CanonicalSourceFrontend
        .compile_expression(&expression("-1u8"))
        .err()
        .expect("unsigned negation must be rejected");
    assert_eq!(
        unsigned_negation.code,
        "source-semantics/non-negatable-kind"
    );

    let atom_state = CanonicalSourceFrontend
        .compile_definition(&definition("~state := :ready"))
        .unwrap();
    assert!(matches!(
        atom_state
            .schemas()
            .get(atom_state.program().states[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Atom(_)
    ));
    atom_state
        .compile_artifact()
        .expect("an exact atom initializer must retain its state schema");

    let rational_range = CanonicalSourceFrontend
        .compile_expression(&expression("1/2..3/4"))
        .err()
        .expect("rational range endpoints must be rejected");
    assert_eq!(
        rational_range.code,
        "source-semantics/invalid-range-endpoint-kind"
    );
}

#[test]
fn fixed_integer_intervals_keep_identity_and_check_boundaries() {
    let interval_matrix = CanonicalSourceFrontend
        .compile_expression(&expression("[1⟨u8:1..10⟩ 2⟨u8:1..10⟩]"))
        .expect("interval matrix literal has one exact element kind")
        .compile_artifact()
        .expect("interval matrix has a bytecode template");
    let matrix_bytes = mech_engine::encode_program_artifact_bytecode_v1(&interval_matrix).unwrap();
    mech_engine::decode_program_artifact_bytecode_v1(&matrix_bytes).unwrap();
    for source in [
        "1⟨u8:1..10⟩",
        "9⟨u8:1..10⟩",
        "10⟨u8:1..=10⟩",
        "-2⟨i8:-2..=2⟩",
    ] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap();
        assert!(
            matches!(
                compiled
                    .schemas()
                    .get(compiled.program().outputs[0].schema)
                    .unwrap()
                    .body(),
                SchemaBody::IntegerInterval(_)
            ),
            "{source}"
        );
        let artifact = compiled
            .compile_artifact()
            .expect("admitted interval constant finalizes");
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        assert!(
            matches!(
                decoded
                    .schemas()
                    .get(decoded.outputs()[0].schema)
                    .unwrap()
                    .body(),
                SchemaBody::IntegerInterval(_)
            ),
            "{source}"
        );
        assert_eq!(
            mech_engine::encode_program_artifact_bytecode_v1(&decoded).unwrap(),
            bytes
        );
    }
    for (source, code) in [
        ("0⟨u8:1..10⟩", "source-semantics/integer-interval-violation"),
        (
            "10⟨u8:1..10⟩",
            "source-semantics/integer-interval-violation",
        ),
        ("1⟨u8:2..2⟩", "source-semantics/invalid-interval-bound"),
        (
            "1⟨f64:1..10⟩",
            "source-semantics/unsupported-interval-domain",
        ),
        (
            "1⟨u8:1..2..3⟩",
            "source-semantics/unsupported-interval-step",
        ),
        (
            "-3⟨i8:-2..=2⟩",
            "source-semantics/integer-interval-violation",
        ),
    ] {
        let error = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .err()
            .expect("out-of-contract interval is rejected");
        assert_eq!(error.code, code, "{source}");
    }
    let reified = CanonicalSourceFrontend
        .compile_expression(&expression("⟨u8:1..10⟩"))
        .unwrap();
    let reified = reified
        .compile_artifact()
        .expect("reified interval kind finalizes");
    let reified_bytes = mech_engine::encode_program_artifact_bytecode_v1(&reified).unwrap();
    mech_engine::decode_program_artifact_bytecode_v1(&reified_bytes).unwrap();
    let compiled_document = CanonicalSourceFrontend
        .compile_document(&document("x := 2<u8:1..10?>\nx\n"))
        .expect("the audit's constrained definition has executable semantics");
    let artifact = compiled_document.compile_artifact().unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    for source in [
        "x⟨u8:1..10⟩ := 2\nx\n",
        "x⟨i8:-2..=2⟩ := -1\nx\n",
        "~state⟨u8:1..10⟩ := 2\nstate = 3\nstate\n",
    ] {
        CanonicalSourceFrontend
            .compile_document(&document(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"))
            .compile_artifact()
            .unwrap();
    }
    let update = CanonicalSourceFrontend
        .compile_document(&document("~state⟨u8:1..10⟩ := 2\nstate = 10\nstate\n"))
        .err()
        .expect("out-of-range mutable update must be rejected");
    assert_eq!(update.code, "source-semantics/integer-interval-violation");
    CanonicalSourceFrontend
        .compile_document(&document(
            "~state⟨u8:1..10⟩ := 2\nstate = signal<u8>\nstate\n",
        ))
        .expect("a live store carries an interval guard")
        .compile_artifact()
        .unwrap();
}

#[cfg(feature = "resident-artifact")]
#[test]
fn turn_shaped_enum_rows_can_be_captured_by_a_match() {
    let source = "\
<entry> := :mark<u64> | :skip
entry-for(i<u64>) => event<entry> :=
  event := (i > 1)? | true => :mark(i) | false => :skip.
marked(event<entry>) => yes<bool> :=
  yes := event? | :mark(value) => value > 1 | :skip => false.
n<u64> := input<f64>
entries := [entry-for(i) | i <- 1..=n]
answer := (n >= 2)?
  | true => marked(entries[2])
  | false => false.
answer
";
    execute_document(
        source,
        [
            (vec![ResidentValueRef::F64(&[1.0])], ValueDataDraft::Bool(false)),
            (vec![ResidentValueRef::F64(&[3.0])], ValueDataDraft::Bool(true)),
        ],
    );
}

#[cfg(all(feature = "resident-artifact", feature = "semantic-compiler", not(feature = "no_std")))]
fn check_interval_expression(input: &str, expected: ValueDataDraft) {
    let reference = CanonicalSourceFrontend
        .compile_expression(&expression(input.trim()))
        .unwrap();
    let schema = reference
        .schemas()
        .get(reference.program().outputs[0].schema)
        .unwrap()
        .body();
    check_typed_expression(input, expected, schema);
}

#[cfg(all(
    feature = "resident-artifact",
    feature = "semantic-compiler",
    not(feature = "no_std")
))]
fn check_typed_expression(input: &str, expected: ValueDataDraft, schema: &SchemaBody) {
    use mech_engine::draft16::Optimizations;
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    execute_document(input, [(Vec::new(), expected.clone())]);
    for prefix in ["", "d<m> := 1\n"] {
        let source = format!("{prefix}{input}");
        let doc = document(&source);
        for options in [Optimizations::NONE, Optimizations::ALL] {
            let (graph, _) = CanonicalSourceFrontend
                .with_nominal_origin(nominal_origin())
                .compile_document_projection_with_grants(
                    "app",
                    &doc,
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
                .find(|b| b.kind == mech_engine::SourceDocumentOutputKind::Program)
                .unwrap()
                .output as usize;
            let original = graph.compile_artifact().unwrap();
            let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
            let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
            for artifact in [&original, &decoded] {
                assert_eq!(
                    artifact
                        .schemas()
                        .get(artifact.outputs()[output].schema)
                        .unwrap()
                        .body(),
                    schema,
                    "{source}",
                );
                let mut instance = activate(
                    ReactiveInstanceId::new(0x588, 1),
                    artifact,
                    &catalog,
                    &ActivationFacts::default(),
                )
                .unwrap_or_else(|e| panic!("{source}: {e:?}"));
                instance.turn(&[]).unwrap();
                let actual = instance
                    .copied_output(output)
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap();
                assert_eq!(actual, expected, "{source}");
            }
        }
    }
}

#[cfg(all(
    feature = "resident-artifact",
    feature = "semantic-compiler",
    not(feature = "no_std")
))]
#[test]
fn activation_comparisons_keep_binding_slots_dense() {
    let source = "expected := 2\nevent := pulse<[f64]:1,4>\n~selected := false\n\
                  ~> event\n\
                    | [expected - 1, center, expected + 1, center] => { selected = center == 2 }\n\
                    | * => { selected = false }\nselected\n";
    let data = [1.0, 2.0, 3.0, 2.0]
        .map(|x| ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(x)));
    check_activation_pattern(
        source,
        ValueDataDraft::Matrix(Box::new(data)),
        ValueDataDraft::Bool(true),
    );
}

#[cfg(all(
    feature = "resident-artifact",
    feature = "semantic-compiler",
    not(feature = "no_std")
))]
#[test]
fn structural_match_preserves_correlations_and_local_order() {
    for (payload, arms, expected) in [
        (
            "(true,false)",
            ":pair((true,true)) => false | :pair((true,false)) => true | :pair((false,*)) => false",
            true,
        ),
        (
            "(false,true)",
            ":pair((true,*)) => true | :pair((left,right)), right => left | * => true",
            false,
        ),
        (
            "(true,false)",
            ":pair((same,same)) => false | :pair((first,last)) => first",
            true,
        ),
        (
            "(false,false)",
            ":pair((same,same)) => true | * => false",
            true,
        ),
    ] {
        let source = format!(
            "<event> := :pair<(bool,bool)>\nvalue<event> := :pair({payload})\nresult := value? | {arms}.\nresult\n"
        );
        check_typed_expression(&source, ValueDataDraft::Bool(expected), &SchemaBody::Bool);
    }
    check_typed_expression(
        "<event> := :pair<[bool]:1,3>\n\
         value<event> := :pair([false true false])\n\
         result := value? | :pair([true, ...]) => false | :pair([false | [second, third]]) => second.\n\
         result\n",
        ValueDataDraft::Bool(true),
        &SchemaBody::Bool,
    );
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
#[test]
fn structural_match_requires_distinct_unguarded_cases() {
    for cases in [
        ":wrap(true) => true",
        ":wrap(false) => true | :wrap(false) => false",
        ":wrap(true) => true | :wrap(false), true => false",
    ] {
        let source = format!(
            "<event> := :wrap<bool>\nvalue<event> := :wrap(true)\nresult := value? | {cases}.\nresult\n"
        );
        for prefix in ["", "d<m> := 1\n"] {
            let doc = document(&format!("{prefix}{source}"));
            let error = CanonicalSourceFrontend
                .with_nominal_origin(nominal_origin())
                .compile_document_projection_with_grants(
                    "app",
                    &doc,
                    None,
                    &Default::default(),
                    &Default::default(),
                    &Default::default(),
                    Default::default(),
                    None,
                    None,
                    None,
                    |_, _| Ok(None),
                )
                .err()
                .expect("a missing unguarded alternative must be rejected");
            assert_eq!(
                error.code, "source-semantics/non-exhaustive-match",
                "{error:?}"
            );
            assert_eq!(error.anchor.document, doc.syntax().source().document());
            assert_eq!(error.anchor.revision, doc.syntax().source().revision());
            assert_eq!(
                error.anchor.range.start.0 as usize,
                prefix.len() + source.find("value?").unwrap()
            );
        }
    }
}

#[cfg(all(
    feature = "resident-artifact",
    feature = "semantic-compiler",
    not(feature = "no_std")
))]
#[test]
fn literal_aliases_keep_plain_and_optional_storage() {
    use mech_core::snapshot::OptionDraft;
    for (base, literal, expected, schema) in [
        (
            "bool",
            "false",
            ValueDataDraft::Bool(false),
            SchemaBody::Bool,
        ),
        (
            "string",
            "\"hello\"",
            ValueDataDraft::String("hello".into()),
            SchemaBody::String,
        ),
    ] {
        for optional in [false, true] {
            let suffix = if optional { "?" } else { "" };
            let source = format!("<item> := <{base}>\nx := {literal}<item{suffix}>\nx\n");
            let (data, kind) = if optional {
                (
                    ValueDataDraft::Option(OptionDraft {
                        present: true,
                        value: Some(Box::new(expected.clone())),
                    }),
                    SchemaBody::Option(Box::new(schema.clone())),
                )
            } else {
                (expected.clone(), schema.clone())
            };
            check_typed_expression(&source, data, &kind);
        }
    }
    for (base, literal) in [("string", "true"), ("bool", "\"hi\"")] {
        let source = format!("<item> := <{base}>\nx := {literal}<item>\nx\n");
        let doc = document(&source);
        let ordinary = CanonicalSourceFrontend
            .compile_document(&doc)
            .err()
            .unwrap();
        let checked = CanonicalSourceFrontend
            .compile_document_projection_with_grants(
                "app",
                &doc,
                None,
                &Default::default(),
                &Default::default(),
                &Default::default(),
                Default::default(),
                None,
                None,
                None,
                |_, _| Ok(None),
            )
            .err()
            .unwrap();
        assert_eq!(ordinary.code, "source-semantics/incompatible-literal-kind");
        assert_eq!(checked.code, ordinary.code);
        assert_eq!(checked.anchor, ordinary.anchor);
    }
}

#[cfg(all(
    feature = "resident-artifact",
    feature = "semantic-compiler",
    not(feature = "no_std")
))]
#[test]
fn interval_optional_literals_retain_their_payload_and_signed_minimum() {
    use mech_core::snapshot::OptionDraft;
    for (literal, value) in [
        ("2<u8:1..10?>", ValueDataDraft::U8(2)),
        ("255<u8:0..=255?>", ValueDataDraft::U8(255)),
        ("-128<i8:-128..0?>", ValueDataDraft::I8(-128)),
    ] {
        check_interval_expression(
            &format!("{literal}\n"),
            ValueDataDraft::Option(OptionDraft {
                present: true,
                value: Some(Box::new(value)),
            }),
        );
    }
}

#[cfg(all(
    feature = "resident-artifact",
    feature = "semantic-compiler",
    not(feature = "no_std")
))]
#[test]
fn interval_matrix_ordering_keeps_refined_scalar_broadcasts() {
    let low = u128::MAX - 1;
    let high = u128::MAX;
    let bounds = format!("⟨u128:{low}..={high}⟩");
    let row = format!("[{high}{bounds} {low}{bounds} {high}{bounds}]");
    for source in [
        format!("{row} > {low}{bounds}\n"),
        format!("{high}{bounds} <= {row}\n"),
    ] {
        check_interval_expression(
            &source,
            ValueDataDraft::Matrix(
                [true, false, true]
                    .into_iter()
                    .map(ValueDataDraft::Bool)
                    .collect(),
            ),
        );
    }
}

#[cfg(all(
    feature = "resident-artifact",
    feature = "semantic-compiler",
    not(feature = "no_std")
))]
#[test]
fn interval_membership_keeps_exact_literals_and_explicit_operand_kinds() {
    let upper = u128::MAX;
    let lower = upper - 1;
    for (value, domain, inside) in [
        ("1", "u8:0..2", true),
        ("1u16", "u8:0..2", false),
        ("1.0", "u8:0..2", false),
        ("-1", "u8:0..2", false),
        ("256", "u8:0..=255", false),
        ("-128", "i8:-128..0", true),
        ("1⟨u8:0..2⟩", "u8:0..2", true),
        ("1⟨u8:0..2⟩", "u8:0..3", false),
        (
            &lower.to_string(),
            &format!("u128:{upper}..={upper}"),
            false,
        ),
        (&upper.to_string(), &format!("u128:{upper}..={upper}"), true),
    ] {
        for (op, invert) in [("∈", false), ("∉", true)] {
            let expression = format!("{value} {op} ⟨{domain}⟩\n");
            let expected = ValueDataDraft::Bool(inside != invert);
            check_interval_expression(&expression, expected);
        }
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn fixed_integer_interval_membership_checks_live_endpoints() {
    fn check(
        source: &str,
        cases: impl IntoIterator<Item = (ValueDataDraft, bool)>,
        invert: bool,
    ) {
        let artifact = CanonicalSourceFrontend
            .compile_document_with_nominal_origin(&document(source), &nominal_origin())
            .unwrap()
            .compile_artifact()
            .unwrap();
        let context = mech_core::snapshot::SnapshotValidationContext::new(artifact.schemas());
        let turns: Vec<_> = cases
            .into_iter()
            .map(|(data, member)| {
                let input = mech_core::ValueDraft {
                    schema: artifact.inputs()[0].schema,
                    shape_values: Box::new([]),
                    data,
                }
                .finalize(&context)
                .unwrap();
                ([Some(input)], member)
            })
            .collect();
        execute_document(
            source,
            turns.iter().map(|(input, member)| {
                (
                    vec![ResidentValueRef::Snapshot(input)],
                    ValueDataDraft::Bool(*member != invert),
                )
            }),
        );
    }

    for (operator, invert) in [("∈", false), ("∉", true)] {
        check(
            &format!("⟨display⟩ := ⟨u64:0..=9999⟩\nvalue<u64> {operator} ⟨display⟩\n"),
            [(0, true), (9999, true), (10000, false), (u64::MAX, false), (1, true)]
                .into_iter()
                .map(|(value, member)| (ValueDataDraft::U64(value), member)),
            invert,
        );
        check(
            &format!("value<i64> {operator} ⟨i64:-2..2⟩\n"),
            [(-3, false), (-2, true), (1, true), (2, false)]
                .into_iter()
                .map(|(value, member)| (ValueDataDraft::I64(value), member)),
            invert,
        );
        check(
            &format!(
                "value<u128> {operator} ⟨u128:18446744073709551616..=18446744073709551617⟩\n"
            ),
            [(1u128 << 64) - 1, 1u128 << 64, (1u128 << 64) + 1, (1u128 << 64) + 2]
                .into_iter()
                .map(ValueDataDraft::U128)
                .zip([false, true, true, false]),
            invert,
        );
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn fixed_integer_interval_membership_checks_constant_and_kind_identity() {
    for (source, expected) in [
        ("9999 ∈ ⟨u64:0..=9999⟩\n", true),
        ("10_000 ∉ ⟨u64:0..=9999⟩\n", true),
        ("-3 ∈ ⟨i64:-2..2⟩\n", false),
        ("-2 ∈ ⟨i64:-2..2⟩\n", true),
        ("1u8 ∈ ⟨u64:0..=9999⟩\n", false),
        ("1⟨u8:1..=9⟩ ∈ ⟨u8:1..=9⟩\n", true),
        (
            "interval := ⟨u128:18446744073709551616..=18446744073709551616⟩\n\
             18446744073709551616 ∈ interval\n",
            true,
        ),
    ] {
        execute_document(source, [(Vec::new(), ValueDataDraft::Bool(expected))]);
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn fixed_integer_interval_ordering_binds_and_executes_exact_kinds() {
    fn assert_bool_matrix_schema(source: &str, rows: u64, columns: u64) {
        let compiled = CanonicalSourceFrontend
            .compile_document(&document(source))
            .unwrap();
        assert_eq!(
            compiled
                .schemas()
                .get(compiled.program().outputs[0].schema)
                .unwrap()
                .body(),
            &SchemaBody::Matrix {
                element: Box::new(SchemaBody::Bool),
                dimensions: vec![
                    mech_core::DimensionExpr::Constant(rows),
                    mech_core::DimensionExpr::Constant(columns)
                ]
                .into_boxed_slice(),
            },
        );
    }
    // Distinct less/equal/greater lanes distinguish all four resident relations.
    // execute_document executes both the source artifact and decoded bytecode.
    for (relation, expected) in [
        ("<", [true, false, false, true, false, false]),
        ("<=", [true, true, false, true, true, false]),
        (">", [false, false, true, false, false, true]),
        (">=", [false, true, true, false, true, true]),
    ] {
        for (left, right, value) in [
            (2, 3, expected[0]),
            (3, 3, expected[1]),
            (4, 3, expected[2]),
        ] {
            execute_document(
                &format!("{left}⟨u8:1..10⟩ {relation} {right}⟨u8:1..10⟩\n"),
                [(Vec::new(), ValueDataDraft::Bool(value))],
            );
        }
        let source = format!(
            "[2⟨u8:1..10⟩ 3⟨u8:1..10⟩ 4⟨u8:1..10⟩; 6⟨u8:1..10⟩ 7⟨u8:1..10⟩ 8⟨u8:1..10⟩] {relation} [3⟨u8:1..10⟩ 3⟨u8:1..10⟩ 3⟨u8:1..10⟩; 7⟨u8:1..10⟩ 7⟨u8:1..10⟩ 7⟨u8:1..10⟩]\n"
        );
        assert_bool_matrix_schema(&source, 2, 3);
        execute_document(
            &source,
            [(
                Vec::new(),
                ValueDataDraft::Matrix(expected.into_iter().map(ValueDataDraft::Bool).collect()),
            )],
        );
        // These are the existing snapshot owner's exact interval broadcast
        // layouts, specialized from the same closed interval identity only.
        let matrix = "[2⟨u8:1..10⟩ 3⟨u8:1..10⟩ 4⟨u8:1..10⟩; 6⟨u8:1..10⟩ 7⟨u8:1..10⟩ 8⟨u8:1..10⟩]";
        for (other, expanded) in [
            ("4⟨u8:1..10⟩", [4, 4, 4, 4, 4, 4]),
            ("[3⟨u8:1..10⟩ 3⟨u8:1..10⟩ 3⟨u8:1..10⟩]", [3, 3, 3, 3, 3, 3]),
            ("[3⟨u8:1..10⟩; 7⟨u8:1..10⟩]", [3, 3, 3, 7, 7, 7]),
        ] {
            for reversed in [false, true] {
                let (left, right) = if reversed {
                    (other, matrix)
                } else {
                    (matrix, other)
                };
                let source = format!("{left} {relation} {right}\n");
                assert_bool_matrix_schema(&source, 2, 3);
                let expected = [2, 3, 4, 6, 7, 8]
                    .into_iter()
                    .zip(expanded)
                    .map(|(matrix, other)| {
                        let (left, right) = if reversed {
                            (other, matrix)
                        } else {
                            (matrix, other)
                        };
                        ValueDataDraft::Bool(match relation {
                            "<" => left < right,
                            "<=" => left <= right,
                            ">" => left > right,
                            ">=" => left >= right,
                            _ => unreachable!(),
                        })
                    })
                    .collect();
                execute_document(&source, [(Vec::new(), ValueDataDraft::Matrix(expected))]);
            }
        }
    }
    // One scalar bridge per exact integer width, not a type/operator Cartesian
    // product. No interval is widened to its ordinary primitive schema.
    for width in [
        "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128",
    ] {
        execute_document(
            &format!("2⟨{width}:1..10⟩ < 3⟨{width}:1..10⟩\n"),
            [(Vec::new(), ValueDataDraft::Bool(true))],
        );
    }
    // Adjacent exact values above F64 precision and at the signed minimum
    // independently distinguish the snapshot ordering path from float casts.
    for (width, low, high) in [
        (
            "u64",
            9_007_199_254_740_993_i128,
            9_007_199_254_740_994_i128,
        ),
        ("u128", (1_i128 << 100) + 1, (1_i128 << 100) + 2),
        ("i128", -((1_i128 << 100) + 2), -((1_i128 << 100) + 1)),
        ("i128", i128::MIN, i128::MIN + 1),
    ] {
        let bounds = format!("{width}:{low}..={high}");
        execute_document(
            &format!("{low}⟨{bounds}⟩ < {high}⟨{bounds}⟩\n"),
            [(Vec::new(), ValueDataDraft::Bool(true))],
        );
        let matrix_source =
            format!("[{low}⟨{bounds}⟩ {high}⟨{bounds}⟩] >= [{high}⟨{bounds}⟩ {low}⟨{bounds}⟩]\n");
        assert_bool_matrix_schema(&matrix_source, 1, 2);
        execute_document(
            &matrix_source,
            [(
                Vec::new(),
                ValueDataDraft::Matrix(
                    vec![ValueDataDraft::Bool(false), ValueDataDraft::Bool(true)]
                        .into_boxed_slice(),
                ),
            )],
        );
    }
    let low = u128::MAX - 1;
    let high = u128::MAX;
    let bounds = format!("u128:{low}..={high}");
    execute_document(
        &format!("{low}⟨{bounds}⟩ < {high}⟨{bounds}⟩\n"),
        [(Vec::new(), ValueDataDraft::Bool(true))],
    );
}

#[test]
fn fixed_integer_interval_ordering_preserves_domains_before_comparison() {
    for relation in ["<", "<=", ">", ">="] {
        for (left, right) in [
            ("1⟨u8:1..10⟩", "2u8"),
            ("1u8", "2⟨u8:1..10⟩"),
            ("1⟨u8:1..10⟩", "2⟨u8:2..10⟩"),
            ("1⟨u8:1..10⟩", "2⟨u8:1..9⟩"),
            ("1⟨u8:1..10⟩", "2⟨u8:1..=10⟩"),
            ("1⟨u8:1..10⟩", "2⟨u16:1..10⟩"),
        ] {
            // §4.2.1 compares represented magnitudes after checking that
            // both entire base domains admit a lossless promotion.
            let source = format!("{left} {relation} {right}");
            let result = CanonicalSourceFrontend
                .compile_expression(&expression(&source))
                .unwrap();
            assert_eq!(
                result
                    .schemas()
                    .get(result.program().outputs[0].schema)
                    .unwrap()
                    .body(),
                &SchemaBody::Bool
            );
        }
        for (left, right) in [
            ("1⟨u64:1..10⟩", "2.0⟨f64⟩"),
            ("1.0⟨f64⟩", "2⟨u64:1..10⟩"),
            ("[1⟨u8:1..10⟩ 2⟨u8:1..10⟩]", "[2u8 3u8]"),
            ("[1u8 2u8]", "[2⟨u8:1..10⟩ 3⟨u8:1..10⟩]"),
            ("[1⟨u8:1..10⟩ 2⟨u8:1..10⟩]", "2u8"),
            ("1u8", "[2⟨u8:1..10⟩ 3⟨u8:1..10⟩]"),
        ] {
            let source = format!("{left} {relation} {right}");
            let error = CanonicalSourceFrontend
                .compile_expression(&expression(&source))
                .err()
                .unwrap_or_else(|| {
                    panic!("ordering requires compatible domains and layout for {source}")
                });
            assert_eq!(
                error.code, "source-semantics/incompatible-comparison-kinds",
                "{source}"
            );
        }
    }
}

#[test]
fn semantic_annotations_follow_value_roles_and_lexical_scope() {
    for source in ["<*>", "<_>"] {
        let kind = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap();
        let SourceValue::Constant(id) = kind.program().outputs[0].source else {
            panic!("{source:?} did not produce a reified kind constant")
        };
        assert!(matches!(
            kind.constants().get(id).unwrap().data(),
            ValueData::Type(_)
        ));
        kind.compile_artifact()
            .expect("wildcard and empty kinds must have canonical reified values");
    }

    let optional_atom = CanonicalSourceFrontend
        .compile_definition(&definition("x<*?> := :ready"))
        .unwrap();
    let SourceValue::Constant(id) = optional_atom.program().outputs[0].source else {
        panic!("optional atom definition did not produce a constant")
    };
    assert!(matches!(
        optional_atom.constants().get(id).unwrap().data(),
        ValueData::Option(Some(value))
            if matches!(value.as_ref(), ValueData::Dynamic(dynamic)
                if matches!(dynamic.value().map(|value| value.data()), Some(ValueData::Atom)))
    ));
    optional_atom
        .compile_artifact()
        .expect("an exact constant must finalize inside a dynamic option payload");

    let local_annotations = CanonicalSourceFrontend
        .compile_expression(&expression("([x | x<u8> := 1], [x | x<u16> := 2])"))
        .unwrap();
    assert!(local_annotations.program().inputs.is_empty());

    let ternary_range = CanonicalSourceFrontend
        .compile_expression(&expression("1..2..limit"))
        .unwrap();
    let range = ternary_range.program().nodes.last().unwrap();
    assert_eq!(range.inputs[2], SourceValue::Input(0));
    assert_eq!(
        ternary_range
            .schemas()
            .get(ternary_range.program().inputs[0].schema)
            .unwrap()
            .body(),
        &SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
    );
    ternary_range.compile_artifact().expect(
        "an unannotated third endpoint must acquire its concrete peer kind before range emission",
    );

    let invalid_not = CanonicalSourceFrontend
        .compile_expression(&expression("¬1"))
        .err()
        .expect("logical negation of a number must be rejected");
    assert_eq!(
        invalid_not.code,
        "source-semantics/non-boolean-negation-kind"
    );

    let index_range = CanonicalSourceFrontend
        .compile_expression(&expression("lo<ix>..hi<ix>"))
        .unwrap();
    assert!(index_range.program().inputs.iter().all(|input| matches!(
        index_range.schemas().get(input.schema).unwrap().body(),
        SchemaBody::Index
    )));
    let SchemaBody::Matrix { element, .. } = index_range
        .schemas()
        .get(index_range.program().outputs[0].schema)
        .unwrap()
        .body()
    else {
        panic!("index range did not produce a matrix")
    };
    assert!(matches!(element.as_ref(), SchemaBody::Index));
    index_range
        .compile_artifact()
        .expect("index endpoints must satisfy the range contract");

    let annotated_atom = CanonicalSourceFrontend
        .compile_expression(&expression(":ready<u8>"))
        .err()
        .expect("an incompatible atom annotation must be rejected");
    assert_eq!(
        annotated_atom.code,
        "source-semantics/incompatible-literal-kind"
    );

    let record = CanonicalSourceFrontend
        .compile_expression(&expression("{ x<u8>: 1, y<bool>: true }"))
        .unwrap();
    let SchemaBody::Record(fields) = record
        .schemas()
        .get(record.program().outputs[0].schema)
        .unwrap()
        .body()
    else {
        panic!("annotated record did not retain a record schema")
    };
    assert!(matches!(
        fields[0].schema,
        SchemaBody::UnsignedInteger(IntegerWidth::W8)
    ));
    assert!(matches!(fields[1].schema, SchemaBody::Bool));
}

#[test]
fn reviewed_source_kind_edges_match_operation_and_literal_contracts() {
    let optional_kind = CanonicalSourceFrontend
        .compile_expression(&expression("<u8><*?>"))
        .unwrap();
    let SourceValue::Constant(id) = optional_kind.program().outputs[0].source else {
        panic!("annotated kind literal did not produce a constant")
    };
    assert!(matches!(
        optional_kind.constants().get(id).unwrap().data(),
        ValueData::Option(Some(value))
            if matches!(value.as_ref(), ValueData::Dynamic(dynamic)
                if matches!(dynamic.value().map(|value| value.data()), Some(ValueData::Type(_))))
    ));
    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("<u8><f64>"))
            .err()
            .expect("incompatible reified annotation must fail")
            .code,
        "source-semantics/incompatible-literal-kind"
    );

    let error = CanonicalSourceFrontend
        .compile_expression(&expression("x<bool> ? | threshold + 1 => 2 | * => 3"))
        .err()
        .expect("expected rejection");
    assert_eq!(error.code, "source-semantics/unsupported-match");

    for (source, code) in [
        ("1 && 2", "source-semantics/non-boolean-operator-kind"),
        ("1/2 % 1/3", "source-semantics/invalid-modulus-kind"),
        (
            "true == \"true\"",
            "source-semantics/incompatible-comparison-kinds",
        ),
        (
            "true < false",
            "source-semantics/incompatible-comparison-kinds",
        ),
        ("¬:ready", "source-semantics/non-boolean-negation-kind"),
        ("¬<u8>", "source-semantics/non-boolean-negation-kind"),
        (
            "true + true",
            "source-semantics/non-numeric-arithmetic-kind",
        ),
        (
            "\"a\" * \"b\"",
            "source-semantics/non-numeric-arithmetic-kind",
        ),
        ("-:ready", "source-semantics/non-negatable-kind"),
        ("-<u8>", "source-semantics/non-negatable-kind"),
        (
            "x<bool> ? | *, 1 => 2 | * => 3",
            "source-semantics/non-boolean-operator-kind",
        ),
        ("{}", "source-semantics/unresolved-set-element-kind"),
        ("x<_>", "source-semantics/unsupported-empty-kind-schema"),
    ] {
        assert_eq!(
            CanonicalSourceFrontend
                .compile_expression(&expression(source))
                .err()
                .expect("invalid operator operands must fail")
                .code,
            code,
            "{source:?}"
        );
    }
    for source in [
        "true && false",
        "left && right",
        "1u8 % 2u8",
        "\"a\" < \"b\"",
        ":ready == :ready",
        "limit < 1",
        "value % 2",
        "value + 1",
        "\"a\" + \"b\"",
    ] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        compiled
            .compile_artifact()
            .unwrap_or_else(|error| panic!("{source:?}: {error:?}"));
    }
    let concatenated = CanonicalSourceFrontend
        .compile_expression(&expression("\"a\" + \"b\""))
        .unwrap();
    assert_eq!(
        concatenated
            .program()
            .nodes
            .last()
            .unwrap()
            .operation()
            .expect("ordinary operation fixture")
            .canonical_name(),
        "string/concat"
    );

    let maximum = CanonicalSourceFrontend
        .compile_expression(&expression("340282366920938463463374607431768211455u128"))
        .unwrap();
    let SourceValue::Constant(id) = maximum.program().outputs[0].source else {
        panic!("U128 maximum did not produce a constant")
    };
    assert!(matches!(
        maximum.constants().get(id).unwrap().data(),
        ValueData::U128(value) if *value == u128::MAX
    ));

    let local = CanonicalSourceFrontend
        .compile_expression(&expression("[x<u8> | x := 1]"))
        .unwrap();
    assert!(local.program().inputs.is_empty());
    assert!((0..local.constants().len()).any(|index| {
        matches!(
            local
                .constants()
                .get(mech_core::ConstantId::new(index as u32))
                .unwrap()
                .data(),
            ValueData::U8(1)
        )
    }));
    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("[x<u8> | x := :ready]"))
            .err()
            .expect("incompatible local occurrence annotation must fail")
            .code,
        "source-semantics/incompatible-local-kind"
    );

    let transposed = CanonicalSourceFrontend
        .compile_expression(&expression("[1 2]'"))
        .unwrap();
    let transpose_index = transposed
        .program()
        .nodes
        .iter()
        .position(|node| {
            node.operation()
                .expect("ordinary operation fixture")
                .canonical_name()
                == "matrix/transpose"
        })
        .unwrap();
    let contract = transposed.contracts()[transpose_index].as_ref().unwrap();
    assert_eq!(
        contract.outputs[0].construction,
        OutputConstruction::FullWrite {
            shape: ShapeRule::TransposeOf { input: 0 }
        }
    );
    assert_eq!(
        contract.outputs[0].change_detection,
        ChangeDetectionPolicy::KernelReported
    );

    let transposed_range = CanonicalSourceFrontend
        .compile_expression(&expression("(1..3)'"))
        .unwrap();
    let SchemaBody::Matrix { dimensions, .. } = transposed_range
        .schemas()
        .get(transposed_range.program().outputs[0].schema)
        .unwrap()
        .body()
    else {
        panic!("transposed range did not retain a matrix schema")
    };
    assert_eq!(dimensions[0], mech_core::DimensionExpr::Constant(2));
    assert_eq!(dimensions[1], mech_core::DimensionExpr::Constant(1));
    transposed_range
        .compile_artifact()
        .expect("transposed range must satisfy the resident matrix contract");

    let ordered_matrices = CanonicalSourceFrontend
        .compile_expression(&expression("(1..3) < (2..4)"))
        .unwrap();
    let SchemaBody::Matrix { element, .. } = ordered_matrices
        .schemas()
        .get(ordered_matrices.program().outputs[0].schema)
        .unwrap()
        .body()
    else {
        panic!("ordered matrix comparison did not retain matrix shape")
    };
    assert!(matches!(element.as_ref(), SchemaBody::Bool));
    ordered_matrices
        .compile_artifact()
        .expect("ordered matrix comparison must satisfy its matrix scheme");

    let equal_matrices = CanonicalSourceFrontend
        .compile_expression(&expression("(1..3) == (1..3)"))
        .unwrap();
    let SchemaBody::Matrix { element, .. } = equal_matrices
        .schemas()
        .get(equal_matrices.program().outputs[0].schema)
        .unwrap()
        .body()
    else {
        panic!("matrix equality did not retain matrix shape")
    };
    assert!(matches!(element.as_ref(), SchemaBody::Bool));
    assert_eq!(
        equal_matrices
            .contracts()
            .last()
            .unwrap()
            .as_ref()
            .unwrap()
            .outputs[0]
            .change_detection,
        ChangeDetectionPolicy::KernelReported
    );

    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("1e3unknown"))
            .err()
            .expect("an invalid exponent suffix must not be reinterpreted")
            .code,
        "source-semantics/unsupported-number-kind-suffix"
    );
    for source in ["1e3", "1E3", "1.0e3u8"] {
        let scientific = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap();
        let SourceValue::Constant(id) = scientific.program().outputs[0].source else {
            panic!("scientific literal did not produce a constant")
        };
        assert!(matches!(
            scientific.constants().get(id).unwrap().data(),
            ValueData::F64(value) if value.to_f64() == 1000.0
        ));
    }

    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("300u8<i16>"))
            .err()
            .expect("an out-of-range typed literal must fail before outer conversion")
            .code,
        "source-semantics/invalid-number-literal"
    );
    let converted = CanonicalSourceFrontend
        .compile_expression(&expression("1u8<i16>"))
        .unwrap();
    let SourceValue::Constant(id) = converted.program().outputs[0].source else {
        panic!("converted typed literal did not remain constant")
    };
    assert!(matches!(
        converted.constants().get(id).unwrap().data(),
        ValueData::I16(1)
    ));
}

#[cfg(feature = "resident-artifact")]
#[test]
fn bare_ranges_use_unsigned_filter_context() {
    for filter in ["k <= limit", "limit >= k"] {
        execute_document_with_output_parameters(
            &format!("limit := 3u64\n[k | k <- 1..=32, {filter}]\n"),
            [(
                Vec::new(),
                ValueDataDraft::Matrix(
                    [1, 2, 3].into_iter().map(ValueDataDraft::U64).collect(),
                ),
            )],
            Some(&[3]),
        );
    }

    let source = "[k | k <- 1..=3, k > 1]";
    let compiled = CanonicalSourceFrontend
        .compile_expression(&expression(source))
        .unwrap();
    let body = compiled.schemas().get(compiled.program().outputs[0].schema).unwrap().body();
    assert!(matches!(body, SchemaBody::Matrix { element, .. }
        if matches!(element.as_ref(), SchemaBody::FloatingPoint(_))));
    assert_eq!(
        CanonicalSourceFrontend
            .compile_document(&document("limit := 3u64\n[k | k <- 1..=4.5, k <= limit]\n"))
            .err()
            .expect("the fractional range does not fit the unsigned constraint")
            .code,
        "source-semantics/incompatible-comparison-kinds"
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn bare_match_results_use_unsigned_peer_in_either_arm_order() {
    for arms in [
        "| true => 18446744073709551615 | false => 0u64",
        "| false => 0u64 | true => 18446744073709551615",
    ] {
        execute_document(
            &format!("flag<bool> ? {arms}\n"),
            [
                (vec![ResidentValueRef::Bool(&[1])], ValueDataDraft::U64(u64::MAX)),
                (vec![ResidentValueRef::Bool(&[0])], ValueDataDraft::U64(0)),
            ],
        );
    }
    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("flag<bool> ? | true => 0.0 | false => 0u64"))
            .err()
            .expect("a floating-point spelling does not take the integer kind")
            .code,
        "source-semantics/incompatible-match-result-kind"
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn set_comprehension_accepts_selected_scalars_with_unused_source_axes() {
    execute_document(
        "values := [i | i <- 1..=4u64, i < 4]\n{values[i] | i <- 1..=3u64}\n",
        [(
            Vec::new(),
            ValueDataDraft::Set(
                [1, 2, 3].into_iter().map(ValueDataDraft::U64).collect(),
            ),
        )],
    );
}

#[test]
fn reviewed_exact_source_authorities_cover_matches_kinds_logic_and_matrices() {
    let matched = CanonicalSourceFrontend
        .compile_expression(&expression("x<bool> ? | * => 1u8 | * => 2u8"))
        .unwrap();
    assert!(matches!(
        matched
            .schemas()
            .get(matched.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::UnsignedInteger(IntegerWidth::W8)
    ));
    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("x<bool> ? | * => 1u8 | * => true"))
            .err()
            .expect("incompatible match result schemas must fail")
            .code,
        "source-semantics/incompatible-match-result-kind"
    );

    let negated = CanonicalSourceFrontend
        .compile_definition(&definition("negated := ¬[true false]"))
        .unwrap();
    assert!(matches!(
        negated
            .schemas()
            .get(negated.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Matrix { element, .. } if matches!(element.as_ref(), SchemaBody::Bool)
    ));
    assert_eq!(
        negated
            .contracts()
            .last()
            .unwrap()
            .as_ref()
            .unwrap()
            .outputs[0]
            .change_detection,
        ChangeDetectionPolicy::KernelReported
    );

    for source in [
        "<[u8]>",
        "<[u8]:1_024,2u8>",
        "<{u8:f64}>",
        "<{u8}:10>",
        "<{a<u8>,b<bool?>}>",
        "<(u8,f64)>",
        "<|a<u8>|:10>",
    ] {
        let reified = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        let SourceValue::Constant(id) = reified.program().outputs[0].source else {
            panic!("{source:?} did not produce a reified kind constant")
        };
        assert!(matches!(
            reified.constants().get(id).unwrap().data(),
            ValueData::Type(_)
        ));
        if source == "<[u8]>" {
            let ValueData::Type(mech_core::snapshot::ReifiedType::Kind(kind)) =
                reified.constants().get(id).unwrap().data()
            else {
                panic!("matrix kind did not retain a canonical kind value")
            };
            let (kind, dimensions, _) = kind.decoded_closed_kind().unwrap();
            assert_eq!(dimensions.len(), 2);
            assert_eq!(
                dimensions
                    .iter()
                    .map(|dimension| (
                        dimension.origin,
                        dimension.lifetime,
                        dimension.lower_bound.clone(),
                        dimension.upper_bound.clone(),
                    ))
                    .collect::<Vec<_>>(),
                vec![
                    (
                        mech_core::DimensionParameterOrigin::Explicit,
                        mech_core::DimensionLifetime::Activation,
                        mech_core::DimensionExpr::Constant(0),
                        None,
                    );
                    2
                ]
            );
            assert!(matches!(
                kind,
                mech_core::KindExpr::Matrix { dimensions, .. }
                    if dimensions.as_ref()
                        == [mech_core::DimensionExpr::Parameter(
                                mech_core::DimensionParameterId::new(0)),
                            mech_core::DimensionExpr::Parameter(
                            mech_core::DimensionParameterId::new(1))]
            ));
            let artifact = reified.compile_artifact().unwrap();
            let decoded = mech_engine::decode_program_artifact_bytecode_v1(
                &mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap(),
            )
            .unwrap();
            assert_eq!(decoded.revision(), artifact.revision());
            for raw in 0..artifact.constants().len() {
                let id = mech_core::ConstantId::new(raw as u32);
                let expected = artifact.constants().get(id).unwrap();
                let actual = decoded.constants().get(id).unwrap();
                assert_eq!(expected.schema_key(), actual.schema_key());
                assert_eq!(
                    expected.value_hash(artifact.schemas()).unwrap(),
                    actual.value_hash(decoded.schemas()).unwrap()
                );
            }
        } else if source == "<[u8]:1_024,2u8>" {
            let ValueData::Type(mech_core::snapshot::ReifiedType::Kind(kind)) =
                reified.constants().get(id).unwrap().data()
            else {
                panic!("matrix kind did not retain a canonical kind value")
            };
            let (kind, dimensions, _) = kind.decoded_closed_kind().unwrap();
            assert!(dimensions.is_empty());
            assert!(matches!(
                kind,
                mech_core::KindExpr::Matrix { dimensions, .. }
                    if dimensions.as_ref()
                        == [mech_core::DimensionExpr::Constant(1_024),
                            mech_core::DimensionExpr::Constant(2)]
            ));
        }
    }

    let blocks = CanonicalSourceFrontend
        .compile_expression(&expression("[(1..3) (4..6)]"))
        .unwrap();
    let SchemaBody::Matrix {
        element,
        dimensions,
    } = blocks
        .schemas()
        .get(blocks.program().outputs[0].schema)
        .unwrap()
        .body()
    else {
        panic!("matrix blocks did not produce a matrix schema")
    };
    assert!(matches!(
        element.as_ref(),
        SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
    ));
    assert_eq!(dimensions.len(), 2);
    assert_eq!(
        blocks
            .program()
            .nodes
            .last()
            .unwrap()
            .operation()
            .expect("ordinary operation fixture")
            .canonical_name(),
        "matrix/horzcat"
    );
    blocks
        .compile_artifact()
        .expect("matrix block concatenation must retain its shared contract");

    let optional = CanonicalSourceFrontend
        .compile_expression(&expression("[1 _]"))
        .unwrap();
    assert!(matches!(
        optional
            .schemas()
            .get(optional.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Matrix { element, dimensions }
            if matches!(element.as_ref(), SchemaBody::Option(payload)
                if matches!(payload.as_ref(), SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)))
                && dimensions.as_ref()
                    == [mech_core::DimensionExpr::Constant(1), mech_core::DimensionExpr::Constant(2)]
    ));
    let node = optional.program().nodes.last().unwrap();
    assert_eq!(
        node.operation()
            .expect("ordinary operation fixture")
            .canonical_name(),
        "matrix/literal"
    );
    assert_eq!(node.inputs.len(), 2);
    assert!(
        optional
            .source_map()
            .nodes
            .iter()
            .all(|node| { node.operation != "source/empty" && node.operation != "convert/kind" })
    );
    assert!(
        optional
            .source_map()
            .nodes
            .iter()
            .all(|node| { node.operation != "source/empty" && node.operation != "convert/kind" })
    );
    let values = node
        .inputs
        .iter()
        .map(|input| {
            let SourceValue::Constant(id) = input else {
                panic!("optional matrix elements must remain constants")
            };
            optional.constants().get(*id).unwrap().data()
        })
        .collect::<Vec<_>>();
    assert!(matches!(values[0], ValueData::Option(Some(_))));
    assert!(matches!(values[1], ValueData::Option(None)));
    optional
        .compile_artifact()
        .expect("optional matrix constants must produce a contracted artifact");

    for source in ["matrix/horzcat([1], [2])", "matrix/vertcat([1], [2])"] {
        let concatenated = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        // Concatenation builds the matrix. A separate unary boundary validates
        // the resulting floating lanes before publication.
        let guard = concatenated.program().nodes.last().unwrap();
        assert_eq!(
            guard.operation().unwrap().canonical_name(),
            "core/require-finite"
        );
        let [
            SourceValue::NodeOutput {
                node,
                output_ordinal: 0,
            },
        ] = guard.inputs.as_ref()
        else {
            panic!("expected a checked concatenation for {source}");
        };
        let producer = &concatenated.program().nodes[*node as usize];
        assert_eq!(
            producer.operation().unwrap().canonical_name(),
            source.split_once('(').unwrap().0
        );
        assert_eq!(
            concatenated
                .contracts()
                .last()
                .unwrap()
                .as_ref()
                .unwrap()
                .outputs[0]
                .construction,
            OutputConstruction::FullWrite {
                shape: ShapeRule::SameAsInput { input: 0 }
            }
        );
        let contract = concatenated.contracts()[*node as usize].as_ref().unwrap();
        assert!(matches!(
            contract.inputs,
            mech_core::InputPortLayout::Variadic { .. }
        ));
        assert!(matches!(
            contract.outputs[0].construction,
            OutputConstruction::Build { .. }
        ));
        assert_eq!(
            contract.outputs[0].change_detection,
            ChangeDetectionPolicy::KernelReported
        );
    }

    CanonicalSourceFrontend
        .compile_expression(&expression("math/abs(-1.0)"))
        .expect(
            "distribution-owned maintained operations must compile without an engine feature gate",
        );
}

#[test]
fn exact_table_columns_and_c32_are_first_class_source_schemas() {
    for (source, expected) in [
        (
            "╭─────────╮\n│ state   │\n├─────────┤\n│ :ready  │\n╰─────────╯",
            "atom",
        ),
        (
            "╭─────────╮\n│ kind    │\n├─────────┤\n│ <u8>    │\n╰─────────╯",
            "kind",
        ),
    ] {
        let table = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        let SchemaBody::Table { columns, .. } = table
            .schemas()
            .get(table.program().outputs[0].schema)
            .unwrap()
            .body()
        else {
            panic!("fancy table did not produce a table schema")
        };
        assert!(
            matches!(
                (&columns[0].schema, expected),
                (SchemaBody::Atom(_), "atom") | (SchemaBody::ReifiedType, "kind")
            ),
            "{source:?}: {:?}",
            columns[0].schema
        );
    }

    for source in ["<c32>", "<c32?>"] {
        let reified = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        let SourceValue::Constant(id) = reified.program().outputs[0].source else {
            panic!("{source:?} did not produce a reified kind constant")
        };
        assert!(matches!(
            reified.constants().get(id).unwrap().data(),
            ValueData::Type(_)
        ));
    }

    for source in ["1<c32>", "1+2i<c32>"] {
        let value = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        let SourceValue::Constant(id) = value.program().outputs[0].source else {
            panic!("{source:?} did not produce a constant")
        };
        assert!(matches!(
            value.constants().get(id).unwrap().data(),
            ValueData::Complex32(_)
        ));
        assert!(matches!(
            value
                .schemas()
                .get(value.program().outputs[0].schema)
                .unwrap()
                .body(),
            SchemaBody::Complex(mech_core::FloatWidth::W32)
        ));
    }

    let optional = CanonicalSourceFrontend
        .compile_expression(&expression("signal<c32?>"))
        .unwrap();
    assert!(matches!(
        optional
            .schemas()
            .get(optional.program().inputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Option(payload)
            if matches!(payload.as_ref(), SchemaBody::Complex(mech_core::FloatWidth::W32))
    ));

    let parameterized_table = CanonicalSourceFrontend
        .compile_expression(&expression(
            "╭──────────╮\n│ values   │\n├──────────┤\n│ (a..3)   │\n╰──────────╯",
        ))
        .unwrap();
    let table_schema = parameterized_table
        .schemas()
        .get(parameterized_table.program().outputs[0].schema)
        .unwrap();
    let SchemaBody::Table { columns, .. } = table_schema.body() else {
        panic!("parameterized fancy table did not produce a table schema")
    };
    assert!(matches!(columns[0].schema, SchemaBody::Matrix { .. }));
    assert!(!table_schema.dimension_parameters().is_empty());

    let matrix = CanonicalSourceFrontend
        .compile_expression(&expression("[1 2]"))
        .unwrap();
    assert_eq!(
        matrix
            .program()
            .nodes
            .last()
            .unwrap()
            .operation()
            .expect("ordinary operation fixture")
            .canonical_name(),
        "matrix/horzcat"
    );
    assert!(matches!(
        matrix
            .schemas()
            .get(matrix.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Matrix { .. }
    ));
    matrix
        .compile_artifact()
        .expect("matrix literals must construct canonical artifacts");

    let set = CanonicalSourceFrontend
        .compile_expression(&expression("{1u8, 2u8}"))
        .unwrap();
    assert!(matches!(
        set.schemas()
            .get(set.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Set { element, cardinality }
            if matches!(element.as_ref(), SchemaBody::UnsignedInteger(IntegerWidth::W8))
                && *cardinality == mech_core::CardinalitySpec::Exact(mech_core::DimensionExpr::Constant(2))
    ));
    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("{1+2i}"))
            .err()
            .expect("non-keyable set elements must be rejected")
            .code,
        "source-semantics/non-keyable-set-element-kind"
    );

    let call = CanonicalSourceFrontend
        .compile_expression(&expression("math/sin(1)"))
        .unwrap();
    assert!(matches!(
        call.schemas()
            .get(call.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
    ));
    assert!(call.contracts().last().unwrap().is_some());
    assert_eq!(
        call.contracts().last().unwrap().as_ref().unwrap().outputs[0].construction,
        OutputConstruction::FullWrite {
            shape: ShapeRule::SameAsInput { input: 0 }
        }
    );
    call.compile_artifact()
        .expect("maintained calls must produce contracted artifacts");
}

#[test]
fn compound_and_maintained_operations_retain_exact_source_schemas() {
    let tuple = CanonicalSourceFrontend
        .compile_expression(&expression("(1u8, (a..3))"))
        .unwrap();
    let tuple_schema = tuple
        .schemas()
        .get(tuple.program().outputs[0].schema)
        .unwrap();
    assert!(matches!(
        tuple_schema.body(),
        SchemaBody::Tuple(items)
            if matches!(items[0], SchemaBody::UnsignedInteger(IntegerWidth::W8))
                && matches!(items[1], SchemaBody::Matrix { .. })
    ));
    assert!(!tuple_schema.dimension_parameters().is_empty());

    let record = CanonicalSourceFrontend
        .compile_expression(&expression("{values: (a..3), ready: true}"))
        .unwrap();
    let record_schema = record
        .schemas()
        .get(record.program().outputs[0].schema)
        .unwrap();
    assert!(matches!(
        record_schema.body(),
        SchemaBody::Record(fields)
            if matches!(fields[0].schema, SchemaBody::Matrix { .. })
                && matches!(fields[1].schema, SchemaBody::Bool)
    ));
    assert!(!record_schema.dimension_parameters().is_empty());

    let map = CanonicalSourceFrontend
        .compile_expression(&expression("{1u8: (a..3), 2u8: (b..4)}"))
        .unwrap();
    let map_schema = map.schemas().get(map.program().outputs[0].schema).unwrap();
    assert!(matches!(
        map_schema.body(),
        SchemaBody::Map {
            key,
            value,
            cardinality
        } if matches!(key.as_ref(), SchemaBody::UnsignedInteger(IntegerWidth::W8))
            && matches!(value.as_ref(), SchemaBody::Matrix { .. })
            && *cardinality == mech_core::CardinalitySpec::Exact(
                mech_core::DimensionExpr::Constant(2)
            )
    ));
    assert!(!map_schema.dimension_parameters().is_empty());
    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("{1u8: true, 2u8: 3}"))
            .err()
            .expect("source compilation must fail")
            .code,
        "source-semantics/incompatible-map-value-kind"
    );
    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("{1+2i: true}"))
            .err()
            .expect("source compilation must fail")
            .code,
        "source-semantics/non-keyable-map-key-kind"
    );
    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("{:}"))
            .err()
            .expect("empty maps must require explicit kinds")
            .code,
        "source-semantics/unresolved-map-entry-kind"
    );

    for (source, expected_element) in [
        (
            "[1 2] + 3",
            SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
        ),
        ("[1 2] < 3", SchemaBody::Bool),
        ("[true false] && true", SchemaBody::Bool),
        (
            "[1 2] ** [3; 4]",
            SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
        ),
        (
            "[1.0 0.0; 0.0 1.0] \\ [2.0; 3.0]",
            SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
        ),
    ] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        assert!(matches!(
            compiled
                .schemas()
                .get(compiled.program().outputs[0].schema)
                .unwrap()
                .body(),
            SchemaBody::Matrix { element, .. } if element.as_ref() == &expected_element
        ));
    }

    let promoted_matrix = CanonicalSourceFrontend
        .compile_expression(&expression("[1u8 2u8] + 3u16"))
        .unwrap();
    assert!(matches!(
        promoted_matrix
            .schemas()
            .get(promoted_matrix.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Matrix { element, .. }
            if matches!(element.as_ref(), SchemaBody::UnsignedInteger(IntegerWidth::W16))
    ));

    let dot = CanonicalSourceFrontend
        .compile_expression(&expression("[1 2] · [3 4]"))
        .unwrap();
    assert!(matches!(
        dot.schemas()
            .get(dot.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
    ));
    let subset = CanonicalSourceFrontend
        .compile_expression(&expression("{1u8} ⊆ {1u8, 2u8}"))
        .unwrap();
    assert!(matches!(
        subset
            .schemas()
            .get(subset.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Bool
    ));

    let cartesian = CanonicalSourceFrontend
        .compile_expression(&expression("set/cartesian-product({1u8}, {true})"))
        .unwrap();
    assert!(matches!(
        cartesian
            .schemas()
            .get(cartesian.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Set { element, .. }
            if matches!(element.as_ref(), SchemaBody::Tuple(items)
                if matches!(items[0], SchemaBody::UnsignedInteger(IntegerWidth::W8))
                    && matches!(items[1], SchemaBody::Bool))
    ));
    let powerset = CanonicalSourceFrontend
        .compile_expression(&expression("set/powerset({1u8, 2u8})"))
        .unwrap();
    assert!(matches!(
        powerset
            .schemas()
            .get(powerset.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Set { element, .. }
            if matches!(element.as_ref(), SchemaBody::Set {
                element: nested,
                cardinality: mech_core::CardinalitySpec::Dynamic { upper_bound: Some(_) }
            } if matches!(nested.as_ref(), SchemaBody::UnsignedInteger(IntegerWidth::W8)))
    ));

    let union = CanonicalSourceFrontend
        .compile_expression(&expression("{1u8} ∪ {2u8}"))
        .unwrap();
    assert!(matches!(
        union
            .schemas()
            .get(union.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Set {
            element,
            cardinality: mech_core::CardinalitySpec::Dynamic { .. }
        } if matches!(element.as_ref(), SchemaBody::UnsignedInteger(IntegerWidth::W8))
    ));

    for source in ["[x | x <- {1u8, 2u8}]", "{x | x <- {1u8, 2u8}}"] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap();
        assert!(
            compiled.contracts().last().unwrap().is_none(),
            "typed collection roots do not fabricate ordinary call contracts"
        );
        assert!(matches!(
            compiled.program().nodes.last().unwrap().body,
            mech_engine::SourceNodeBody::Comprehension(_)
        ));
        compiled.compile_artifact().unwrap();
        let output = compiled
            .schemas()
            .get(compiled.program().outputs[0].schema)
            .unwrap()
            .body();
        if source.starts_with('[') {
            assert!(matches!(
                output,
                SchemaBody::Matrix { element, .. }
                    if matches!(element.as_ref(), SchemaBody::UnsignedInteger(IntegerWidth::W8))
            ));
        } else {
            assert!(matches!(
                output,
                SchemaBody::Set { element, .. }
                    if matches!(element.as_ref(), SchemaBody::UnsignedInteger(IntegerWidth::W8))
            ));
        }
    }

    let variadic = CanonicalSourceFrontend
        .compile_expression(&expression("matrix/horzcat([1], [2], [3])"))
        .unwrap();
    assert!(matches!(
        variadic
            .schemas()
            .get(variadic.program().outputs[0].schema)
            .unwrap()
            .body(),
        SchemaBody::Matrix { dimensions, .. }
            if dimensions[0] == mech_core::DimensionExpr::Constant(1)
                && dimensions[1] == mech_core::DimensionExpr::Constant(3)
    ));

    assert_eq!(
        CanonicalSourceFrontend
            .compile_expression(&expression("1'"))
            .err()
            .expect("source compilation must fail")
            .code,
        "source-semantics/incompatible-call-kind"
    );
}

#[test]
fn typed_match_blocks_and_fsm_diagnostics_preserve_owned_roles() {
    let matched = CanonicalSourceFrontend
        .compile_expression(&expression("x<bool> ? | *, true => 1 | * => 2"))
        .unwrap();
    let mech_engine::SourceNodeBody::Match(control) = &matched.program().nodes[0].body else {
        panic!("typed match body");
    };
    assert_eq!(control.arms.len(), 2);
    assert!(control.arms[0].guard.is_some());
    assert!(control.arms[1].guard.is_none());
    matched.compile_artifact().unwrap();

    let fsm = CanonicalSourceFrontend
        .compile_expression(&expression("#controller(left: 1, 2) -> :ready"))
        .unwrap();
    assert_eq!(
        fsm.source_map().nodes.last().unwrap().detail.as_deref(),
        Some("controller(left,)")
    );
}

#[test]
fn the_source_semantic_module_has_no_aggregate_program_boundary() {
    let source =
        fs::read_to_string(repository_root().join("src/engine/src/source_semantics/frontend.rs"))
            .unwrap();
    let aggregate_program_path = ["mech_core", "Program"].join("::");
    assert!(!source.contains(&aggregate_program_path));
    let legacy_lower_path = ["document", "lower"].join("::");
    assert!(!source.contains(&legacy_lower_path));
    assert!(!source.contains("parser::parse("));
}

#[test]
fn input_matrix_annotations_share_constraints_in_either_occurrence_order() {
    for source in [
        "(signal<[f64]>, signal<[f64]:2,3>)",
        "(signal<[f64]:2,3>, signal<[f64]>)",
    ] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
        assert_eq!(compiled.program().inputs.len(), 1);
        let schema = compiled
            .schemas()
            .get(compiled.program().inputs[0].schema)
            .unwrap();
        let SchemaBody::Matrix { dimensions, .. } = schema.body() else {
            panic!("matrix input lost its schema");
        };
        assert_eq!(
            dimensions.as_ref(),
            &[
                mech_core::DimensionExpr::Constant(2),
                mech_core::DimensionExpr::Constant(3)
            ]
        );
    }
    for source in [
        "(signal<[f64]>, signal<[u64]:2,3>)",
        "(signal<[f64]:3,2>, signal<[f64]:2,3>)",
    ] {
        assert!(
            CanonicalSourceFrontend
                .compile_expression(&expression(source))
                .is_err(),
            "{source}"
        );
    }
}

#[test]
fn absent_optional_matrix_annotations_have_valid_shape_witnesses() {
    for source in ["_<[f64]?>", "_<([f64],[u8])?>"] {
        let compiled = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap();
        let SourceValue::Constant(id) = compiled.program().outputs[0].source else {
            panic!("absent value must be constant");
        };
        let value = compiled.constants().get(id).unwrap();
        assert!(matches!(value.data(), ValueData::Option(None)));
        compiled.compile_artifact().unwrap();
        let schema = compiled.schemas().get(value.schema()).unwrap();
        schema
            .instantiate_shape(value.shape().parameter_values().to_vec().into_boxed_slice())
            .unwrap();
    }
    CanonicalSourceFrontend
        .compile_definition(&definition("x<[f64]?> := _"))
        .unwrap();
}

#[test]
fn matrix_bind_patterns_specialize_dimensions() {
    for source in [
        "[1.0 2.0] ? | y<[f64]> => y",
        "[y | y<[f64]> <- {[1.0 2.0]}]",
    ] {
        CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
    }
    assert!(
        CanonicalSourceFrontend
            .compile_expression(&expression("[1.0 2.0] ? | y<[u64]> => y"))
            .is_err()
    );
}

#[test]
fn static_output_projection_retains_state_dependencies_and_source_identity() {
    use std::collections::BTreeSet;
    let compiled = CanonicalSourceFrontend
        .compile_document_with_planning_contract(
            &document("unrelated := 7 + 8\n~answer := 40\nanswer += 2\nother := 9 + 10\n"),
            std::sync::Arc::new(mech_core::FunctionCatalogBuilder::new().build().unwrap()),
            Default::default(),
            Default::default(),
            &BTreeSet::new(),
            &BTreeSet::from(["answer".to_owned()]),
            &BTreeSet::new(),
        )
        .unwrap();
    let original_count = compiled.program().nodes.len();
    let compiled = compiled
        .retain_static_outputs(&BTreeSet::from(["answer".to_owned()]))
        .unwrap();
    assert!(compiled.program().nodes.len() < original_count);
    assert_eq!(compiled.program().outputs.len(), 1);
    assert_eq!(compiled.source_map().outputs.len(), 1);
    assert_eq!(
        compiled.source_map().nodes.len(),
        compiled.program().nodes.len()
    );
    assert_eq!(compiled.program().states.len(), 1);
    compiled.compile_artifact().unwrap();
    let empty = compiled.retain_static_outputs(&BTreeSet::new()).unwrap();
    assert!(empty.program().nodes.is_empty());
    assert!(empty.program().states.is_empty());
    match empty.retain_static_outputs(&BTreeSet::from(["missing".to_owned()])) {
        Ok(_) => panic!("missing output must fail"),
        Err(error) => assert_eq!(error.code, "source-semantics/unknown-published-binding"),
    }
}

#[test]
fn interactive_planning_projection_keeps_mutable_binding_state_identity() {
    use std::collections::BTreeSet;
    let compiled = CanonicalSourceFrontend
        .compile_interactive_document_with_planning_contract(
            &document("~answer := 40\nanswer += 2\nanswer\n"),
            std::sync::Arc::new(mech_core::FunctionCatalogBuilder::new().build().unwrap()),
            Default::default(),
            Default::default(),
            &BTreeSet::new(),
            &BTreeSet::from(["answer".to_owned()]),
            &BTreeSet::new(),
        )
        .unwrap();
    let artifact = compiled.compile_artifact().unwrap();
    let binding = artifact
        .interactive_symbol_bindings()
        .find(|binding| binding.lexical_name == "answer")
        .expect("mutable answer has one interactive identity");
    let mech_engine::ArtifactSource::Slot(slot) = binding.artifact_source else {
        panic!("mutable answer must retain a state slot")
    };
    assert_eq!(
        artifact.slots()[slot.get() as usize].role,
        mech_engine::SlotRole::State,
    );
}

#[test]
fn destination_guides_only_the_direct_literal_operation() {
    for (expression, integer) in [
        ("5 / 2", true),
        ("5 / 2 * 2", false),
        ("(5 / 2) * 2", false),
        ("5u32 / 2 * 2", true),
    ] {
        let source = format!("x<u32> := {expression}\nx\n");
        let graph = CanonicalSourceFrontend
            .compile_document(&document(&source))
            .unwrap();
        let first = graph.program().nodes.first().expect("division");
        assert_eq!(first.inputs.len(), 2);
        for input in &first.inputs {
            let SourceValue::Constant(id) = input else {
                panic!("expected literal operands")
            };
            let data = graph.constants().get(*id).unwrap().data();
            assert!(
                matches!(
                    (integer, data),
                    (true, ValueData::U32(_)) | (false, ValueData::F64(_))
                ),
                "{source} {data:?}"
            );
        }
    }
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
fn project_document(
    api: &CanonicalSourceFrontend,
    source: &str,
    opt: mech_engine::draft16::Optimizations,
) -> Result<mech_engine::CanonicalSourceProgram, mech_engine::SourceSemanticError> {
    let (graph, defaults) = api.compile_document_projection_with_grants(
        "root",
        &document(source),
        None,
        &Default::default(),
        &Default::default(),
        &Default::default(),
        opt,
        None,
        None,
        None,
        |_, _| Ok(None),
    )?;
    assert!(defaults.is_none());
    Ok(graph)
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
#[test]
fn live_roots_require_resolved_aliases_and_input_kinds() {
    use mech_engine::{ProjectionResources, draft16::Optimizations};
    let api = CanonicalSourceFrontend::default();
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let live = |source: &str| {
            api.compile_document_projection(
                "root",
                &document(source),
                None,
                &Default::default(),
                &Default::default(),
                &Default::default(),
                opt,
                ProjectionResources::Runtime,
                None,
                |_, _| Ok(None),
            )
        };
        for body in ["value := unknown\nvalue\n", "@alias := @missing\n42\n"] {
            assert!(project_document(&api, body, opt).is_ok(), "{body}");
            assert!(live(body).is_err(), "{body}");
        }
        for body in ["x<f64>\n", "x + 1\n"] {
            let (graph, _) = live(body).unwrap();
            assert_eq!(graph.program().inputs.len(), 1);
            assert_eq!(graph.program().inputs[0].name, "x");
        }
    }
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
#[test]
fn open_document_inputs_remain_distinct_from_module_bindings() {
    use mech_engine::draft16::Optimizations;
    let api = CanonicalSourceFrontend::default();
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "+> ./dep.mec\n", "Displayed {{x := 4}}.\n\n"] {
            let source = format!("{prefix}item := x\nx\nitem\n");
            let graph = project_document(&api, &source, opt).unwrap();
            let program = graph.program();
            assert_eq!(program.inputs.len(), 1);
            assert_eq!(program.inputs[0].name, "x");
            assert!(matches!(
                graph
                    .schemas()
                    .get(program.inputs[0].schema)
                    .unwrap()
                    .body(),
                SchemaBody::Dynamic
            ));
            assert_eq!(program.outputs[0].source, SourceValue::Input(0));
            graph.compile_artifact().unwrap();
        }
        for bad in [
            "item := x\nx := 4\n",
            "item := ans\n",
            "read(n<f64>) => <f64> := missing.\nread(1)\n",
        ] {
            assert!(project_document(&api, bad, opt).is_err(), "{bad}");
        }
    }
    for source in ["x\n", "+> ./dep.mec\nanswer := 4\n"] {
        assert!(
            api.check_module(&document(source), "lib", &[], None)
                .is_err()
        );
    }
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
#[test]
fn checked_declarations_prepare_only_in_an_interactive_root() {
    use mech_engine::draft16::Optimizations;
    let api = CanonicalSourceFrontend::default().with_nominal_origin(nominal_origin());
    let interactive = api.clone().with_interactive_bindings();
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for source in ["", "Only text.\n", "valid! := true\n"] {
            for mode in [&api, &interactive] {
                let error = project_document(mode, source, opt).err().unwrap();
                assert_eq!(error.code, "source-semantics/empty-document", "{source}");
            }
        }
        for source in interactive_declaration_preparation_cases() {
            let error = project_document(&api, source, opt).err().unwrap();
            assert_eq!(error.code, "source-semantics/empty-document", "{source}");
            let graph = project_document(&interactive, source, opt).unwrap();
            assert_eq!(graph.document_owner(), Some(document(source).scope_id()));
            let artifact = graph.compile_artifact().unwrap();
            assert!(artifact.nodes().is_empty() && artifact.inputs().is_empty());
            assert!(artifact.outputs().is_empty() && artifact.requirements().is_empty());
        }
    }
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
#[test]
fn checked_exports_preserve_diagnostic_order_and_resolver_scope() {
    use mech_engine::draft16::Optimizations;
    let api = CanonicalSourceFrontend::default();
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for source in [
            "n := 3\n<+ omitted\n",
            "n := 3\n<+ n\n<+ n\n",
            "+> @out := cli/stdout\n<+ omitted\n",
            "n := 3\nvalid! := 1\n",
        ] {
            let ordinary = api.compile_document(&document(source)).err().unwrap();
            let checked = project_document(&api, source, opt).err().unwrap();
            assert_eq!(checked.code, ordinary.code, "{source}");
            assert_eq!(checked.anchor, ordinary.anchor, "{source}");
        }
        let meta = "+> ./dep.mec\n@alias := @env\n";
        let graph = project_document(&api, &format!("{meta}n := 3\n<+ n\n"), opt).unwrap();
        assert!(graph.program().requirements.is_empty());
        assert_eq!(graph.document_exports()[0].name, "n");
        assert!(project_document(&api, &format!("{meta}n := @alias/home\n"), opt).is_err());
        assert!(
            api.check_module(&document("@alias := @env\n"), "lib", &[], None)
                .is_err()
        );
    }
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
#[test]
fn projected_writes_require_the_matching_grant_or_runtime_admission() {
    use mech_core::{
        ApplicationRequirement, ExecutionResourceRequest, ResourceDelivery, ResourceIntent,
    };
    use mech_engine::{ProjectionResources, draft16::Optimizations};
    use std::collections::BTreeMap;
    let grant = ExecutionResourceRequest {
        base_uri: "cli://cli/stdout".to_owned(),
        path: "line".to_owned(),
        context_name: "stdout".to_owned(),
        operation: "write".to_owned(),
        intent: ResourceIntent::Send,
        delivery: ResourceDelivery::Snapshot,
    };
    let api = CanonicalSourceFrontend::default();
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for source in [
            "+> @out := cli/stdout\n@out/line <- \"value\"\n",
            "+> @out := cli/stdout\n~> tick { @out/line <- \"later\" }\n42\n",
        ] {
            let doc = document(source);
            let compile = |resources| {
                api.compile_document_projection(
                    "root",
                    &doc,
                    None,
                    &Default::default(),
                    &Default::default(),
                    &Default::default(),
                    opt,
                    resources,
                    None,
                    |_, _| Ok(None),
                )
            };
            let error = project_document(&api, source, opt).err().unwrap();
            assert_eq!(error.code, "source-semantics/unbound-resource-send");
            if !source.contains("tick") {
                let ordinary = api.compile_document(&doc).err().unwrap();
                assert_eq!(ordinary.anchor, error.anchor);
            }
            let mut wrong = grant.clone();
            wrong.path = "text".to_owned();
            let rejected = BTreeMap::from([("@out/line".to_owned(), wrong)]);
            let error = compile(ProjectionResources::Granted {
                reads: None,
                writes: Some(&rejected),
            })
            .err()
            .unwrap();
            assert_eq!(error.code, "source-semantics/unbound-resource-send");
            let allowed = BTreeMap::from([("@out/line".to_owned(), grant.clone())]);
            for resources in [
                ProjectionResources::Granted {
                    reads: None,
                    writes: Some(&allowed),
                },
                ProjectionResources::Runtime,
            ] {
                let (graph, defaults) = compile(resources).unwrap();
                assert!(defaults.is_none());
                let required = ApplicationRequirement::Resource(grant.clone());
                assert!(
                    graph
                        .program()
                        .requirements
                        .iter()
                        .any(|(_, r)| r == &required)
                );
                let artifact = graph.compile_artifact().unwrap();
                let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
                let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
                assert!(decoded.requirements().iter().any(|(_, r)| r == &required));
            }
        }
    }
}

#[cfg(all(feature = "semantic-compiler", feature = "resident-artifact", not(feature = "no_std")))]
#[test]
fn set_lift_applies_a_unary_expression_once_per_key_and_keeps_whole_set_calls() {
    let source = "positive(n<f64>) => <bool> := n > 0.\n\
                  same(xs<{bool}>) => <{bool}> := xs.\n\
                  xs := {1, 2}\n\
                  same(positive(xs))\n";
    execute_document(
        source,
        [(
            Vec::new(),
            ValueDataDraft::Set(vec![ValueDataDraft::Bool(true)].into()),
        )],
    );
    let api = CanonicalSourceFrontend::default();
    use mech_engine::draft16::Optimizations;
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let graph = project_document(&api, source, opt).unwrap();
        let schema = graph
            .schemas()
            .get(graph.program().outputs[0].schema)
            .unwrap();
        assert!(matches!(
            schema.body(),
            SchemaBody::Set {
                cardinality: mech_core::CardinalitySpec::Dynamic { .. },
                ..
            }
        ));
        let artifact = graph.compile_artifact().unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        let invalid = "sum(x<f64>, y<f64>) => <f64> := x + y.\nsum({1, 2}, 3)\n";
        assert!(project_document(&api, invalid, opt).is_err());
    }
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
#[test]
fn tuple_lift_wildcards_have_independent_field_schemas_per_call() {
    use mech_engine::draft16::Optimizations;
    let api = CanonicalSourceFrontend::default();
    let prefix = "classify(x<(*,*)>) => <f64>\n  | (a, b) => 1.\n";
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let source = format!(
            "{prefix}a := classify(left<[(f64,bool)]>)\nb := classify(right<[(bool,u64)]>)\n(a,b)\n"
        );
        project_document(&api, &source, opt)
            .unwrap()
            .compile_artifact()
            .unwrap();
        for bad in ["signal<[(f64,bool,u64)]>", "signal<[bool]>"] {
            let source = format!("{prefix}classify({bad})\n");
            assert!(project_document(&api, &source, opt).is_err(), "{source}");
        }
    }
}

#[cfg(all(feature = "semantic-compiler", feature = "resident-artifact", not(feature = "no_std")))]
#[test]
fn nested_match_shadows_one_arm_then_restores_the_current_recursive_argument() {
    let source = "walk(n<f64>) => <f64>\n\
                    | 0 => 0\n\
                    | n => (1 ? | n => n) + n + walk(n - 1).\n\
                  walk(3)\n";
    execute_document(
        source,
        [(
            Vec::new(),
            ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(9.0)),
        )],
    );
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
#[test]
fn checked_cycles_distinguish_a_comprehension_call_from_a_recursive_edge() {
    use mech_engine::draft16::Optimizations;
    let api = CanonicalSourceFrontend::default();
    let cases = [
        (
            "walk(n<f64>) => <f64>\n  | 0 => 0\n  | n => [back(x) | x <- [n]].\nback(x<f64>) => <f64> := walk(x - 1).\nwalk(1)\n",
            "source-semantics/recursive-comprehension",
        ),
        (
            "walk(n<f64>) => <f64>\n  | 0 => n\n  | x => back(x - 1).\nback(x<f64>) => <f64> := walk(x).\nwalk(1)\n",
            "source-semantics/recursive-function-capture",
        ),
    ];
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for (source, code) in cases {
            let error = project_document(&api, source, opt).err().unwrap();
            assert_eq!(error.code, code, "{source}: {error}");
        }
        let valid = "walk(n<f64>) => <f64>\n  | 0 => 0\n  | n => walk(n - 1).\n\
                     [walk(x) | x <- [1 2]]\n";
        project_document(&api, valid, opt)
            .unwrap()
            .compile_artifact()
            .unwrap();
    }
}

#[cfg(all(
    feature = "semantic-compiler",
    feature = "resident-artifact",
    not(feature = "no_std")
))]
#[test]
fn matrix_initializer_keeps_literal_cells_and_uses_the_shared_catalog_fold() {
    use mech_engine::draft16::Optimizations;
    let api = CanonicalSourceFrontend::default();
    let mut catalog = mech_core::FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = std::sync::Arc::new(catalog.build().unwrap());
    let source = "xs := [1 2 3; 4 5 6]\nxs\n";
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let (graph, _) = api
            .compile_document_projection_with_grants(
                "root",
                &document(source),
                Some(catalog.clone()),
                &Default::default(),
                &Default::default(),
                &Default::default(),
                opt,
                None,
                None,
                None,
                |_, _| Ok(None),
            )
            .unwrap();
        let artifact = graph.compile_artifact().unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        for version in [
            artifact,
            mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
        ] {
            assert!(version.nodes().is_empty());
            let count = (0..version.constants().len())
                .filter(|i| {
                    let constant = version
                        .constants()
                        .get(mech_core::ConstantId::new(*i as u32))
                        .unwrap();
                    matches!(
                        version.schemas().get(constant.schema()).unwrap().body(),
                        SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
                    )
                })
                .count();
            assert_eq!(count, 6);
        }
    }
}

#[test]
fn resolved_writes_keep_the_exact_host_request_and_the_document_result() {
    use mech_core::{
        ApplicationRequirement, ExecutionResourceRequest, ResourceDelivery, ResourceIntent,
    };
    use std::collections::BTreeMap;
    let catalog = std::sync::Arc::new(mech_core::FunctionCatalogBuilder::new().build().unwrap());
    let port = ExecutionResourceRequest {
        base_uri: "test://stdout".into(),
        path: "line".into(),
        context_name: "stdout".into(),
        operation: "send".into(),
        intent: ResourceIntent::Send,
        delivery: ResourceDelivery::Snapshot,
    };
    let compile = |source: &str, target: &str, request: ExecutionResourceRequest| {
        CanonicalSourceFrontend.compile_interactive_document_with_catalog_and_resources(
            &document(source),
            catalog.clone(),
            BTreeMap::new(),
            BTreeMap::new(),
            BTreeMap::from([(target.to_owned(), request)]),
        )
    };
    for prefix in ["", "+> @out := cli/stdout\n"] {
        let source = format!("{prefix}42u64\n@out/line <- \"value\"\n");
        let graph = compile(&source, "@out/line", port.clone()).unwrap();
        let required = ApplicationRequirement::Resource(port.clone());
        assert!(
            graph
                .program()
                .requirements
                .iter()
                .any(|(_, r)| r == &required)
        );
        assert_eq!(graph.program().requirements.len(), 1);
        assert!(graph.document_outputs()[0].visible);
        let SourceValue::Constant(id) = graph.program().outputs[0].source else {
            panic!("send replaced the result")
        };
        assert!(matches!(
            graph.constants().get(id).unwrap().data(),
            ValueData::U64(42)
        ));
        assert!(compile(&source, "@other/line", port.clone()).is_err());
        for wrong in [
            ExecutionResourceRequest {
                path: "text".into(),
                ..port.clone()
            },
            ExecutionResourceRequest {
                delivery: ResourceDelivery::Live,
                ..port.clone()
            },
            ExecutionResourceRequest {
                operation: "read".into(),
                ..port.clone()
            },
            ExecutionResourceRequest {
                intent: ResourceIntent::Assign,
                ..port.clone()
            },
        ] {
            assert!(compile(&source, "@out/line", wrong).is_err());
        }
    }
    // A second name for the same provider cannot grant a different
    // lexical target. Both names have identical wire requirements.
    let declared = "@out := test://stdout{:write(line<string>)}\n@out/line <- \"value\"\n";
    let write = ExecutionResourceRequest {
        operation: "write".into(),
        ..port.clone()
    };
    compile(declared, "@out/line", write.clone()).unwrap();
    assert!(compile(declared, "@other/line", write).is_err());
    for source in [
        "@out := test://another{:write(line<string>)}\n@out/line <- \"value\"\n",
        "@out := test://stdout{:read(line<string>)}\n@out/line <- \"value\"\n",
        "+> @out := cli/stdout\n@out/bytes <- \"value\"\n",
        "+> @out := cli/stdout\n@out/line <- 1u64\n",
    ] {
        assert!(
            compile(source, "@out/line", port.clone()).is_err(),
            "{source}"
        );
    }
}

#[test]
fn projection_uses_only_the_current_documents_observation_origins() {
    use mech_core::{ExecutionResourceRequest, ResourceDelivery, ResourceIntent};
    use std::collections::{BTreeMap, BTreeSet};
    let source =
        "@sensor := test-resource://unit/frame{:read(sample<u64>)}\nx := @sensor/sample\nx\n";
    let doc = document(source);
    let mut api = CanonicalSourceFrontend::default();
    let mut grant = ExecutionResourceRequest {
        base_uri: "test-resource://unit/other".into(),
        path: "sample".into(),
        context_name: "sensor".into(),
        operation: "read".into(),
        intent: ResourceIntent::Read,
        delivery: ResourceDelivery::Live,
    };
    let name = "@sensor/sample".to_owned();
    let catalog = std::sync::Arc::new(mech_core::FunctionCatalogBuilder::new().build().unwrap());
    let compile = |api: &CanonicalSourceFrontend, source: &DocumentSyntax| {
        api.compile_document_with_planning_contract(
            source,
            catalog.clone(),
            BTreeMap::from([(name.clone(), SchemaBody::UnsignedInteger(IntegerWidth::W64))]),
            BTreeMap::new(),
            &BTreeSet::new(),
            &BTreeSet::new(),
            &BTreeSet::new(),
        )
    };
    api.resolve_observation_origins(&doc, &BTreeMap::from([(name.clone(), grant.clone())]))
        .unwrap();
    assert!(compile(&api, &doc).is_err());
    // The same text with fresh retained syntax has no association with that map.
    assert!(compile(&api, &document(source)).is_ok());
    grant.base_uri = "test-resource://unit/frame".into();
    api.resolve_observation_origins(&doc, &BTreeMap::from([(name.clone(), grant.clone())]))
        .unwrap();
    let graph = compile(&api, &doc).unwrap();
    assert_eq!(graph.program().inputs.len(), 1);
    assert_eq!(graph.program().inputs[0].name, name);
    let graph = api
        .compile_document_with_catalog_and_resources(
            &doc,
            catalog.clone(),
            BTreeMap::from([(name.clone(), SchemaBody::UnsignedInteger(IntegerWidth::W64))]),
            BTreeMap::from([(name, grant.clone())]),
            BTreeMap::new(),
        )
        .unwrap();
    assert!(graph.program().inputs.is_empty());
    assert!(
        graph
            .program()
            .requirements
            .iter()
            .any(|(_, r)| r == &mech_core::ApplicationRequirement::Resource(grant.clone()))
    );

    let cli = document("+> @args := cli/args\n(@args/count, @args/1)\n");
    api.resolve_observation_origins(
        &cli,
        &BTreeMap::from([(
            "@args/count".into(),
            ExecutionResourceRequest {
                base_uri: "cli://cli/args".into(),
                path: "count".into(),
                context_name: "args".into(),
                ..grant
            },
        )]),
    )
    .unwrap();
    let check = |count| {
        api.compile_document_with_catalog_and_input_schemas(
            &cli,
            catalog.clone(),
            BTreeMap::from([
                ("@args/count".into(), count),
                ("@args/1".into(), SchemaBody::String),
            ]),
        )
    };
    assert!(check(SchemaBody::String).is_err());
    let cli = check(SchemaBody::UnsignedInteger(IntegerWidth::W64)).unwrap();
    assert_eq!(cli.program().inputs.len(), 2);
}

#[test]
fn retained_and_requested_outputs_survive_the_checked_root() {
    use std::collections::{BTreeMap, BTreeSet};
    let catalog = std::sync::Arc::new(mech_core::FunctionCatalogBuilder::new().build().unwrap());
    let prefix = "first := 41u64\nfirst\n";
    let doc = document(&format!("{prefix}later := 42u64\nlater\n"));
    let boundary = TextSize(prefix.len() as u32);
    let api = CanonicalSourceFrontend::default().with_retained_result_boundary(boundary);
    let project = |name: &str| {
        api.compile_interactive_document_with_planning_contract(
            &doc,
            catalog.clone(),
            BTreeMap::new(),
            BTreeMap::new(),
            &BTreeSet::new(),
            &BTreeSet::from([name.to_owned()]),
            &BTreeSet::new(),
        )
    };
    assert_eq!(
        project("missing").err().unwrap().code,
        "source-semantics/unknown-published-binding"
    );
    for graph in [
        project("first").unwrap(),
        api.compile_interactive_document_with_retained_result(
            &doc,
            catalog.clone(),
            BTreeMap::new(),
            BTreeMap::new(),
            &BTreeSet::new(),
            boundary,
        )
        .unwrap(),
    ] {
        for (name, expected) in [("document:captured-result", 41), ("result", 42)] {
            let output = graph
                .program()
                .outputs
                .iter()
                .find(|o| o.name == name)
                .unwrap();
            let SourceValue::Constant(id) = output.source else {
                panic!("missing constant {name}")
            };
            assert!(
                matches!(graph.constants().get(id).unwrap().data(),ValueData::U64(n) if *n==expected)
            );
        }
        graph.compile_artifact().unwrap();
    }
}

#[test]
fn checked_document_ports_follow_first_use_in_evaluation_order() {
    let doc = document(
        "text/join([(entries<{string:string}>){piece} | piece <- source<string>], separator<string>)\n",
    );
    let graph = CanonicalSourceFrontend.compile_document(&doc).unwrap();
    assert_eq!(
        graph
            .program()
            .inputs
            .iter()
            .map(|input| input.name.as_str())
            .collect::<Vec<_>>(),
        ["source", "entries", "separator"]
    );
    graph.compile_artifact().unwrap();
}

#[test]
fn document_compiler_options_are_local_and_preserve_compatibility() {
    use std::collections::{BTreeMap, BTreeSet};
    let api = CanonicalSourceFrontend::default();
    let catalog = std::sync::Arc::new(mech_core::FunctionCatalogBuilder::new().build().unwrap());
    let prefix = "first := 41u64\nfirst\n";
    let doc = document(&format!("{prefix}later := 42u64\nlater\n"));
    let boundary = TextSize(prefix.len() as u32);
    let plain = api.compile(&doc).unwrap();
    let legacy = api.compile_document(&doc).unwrap();
    assert_eq!(plain.program(), legacy.program());
    assert_eq!(plain.source_map(), legacy.source_map());
    let interactive = api
        .with_catalog(catalog.clone())
        .interactive()
        .retain_at(boundary)
        .modules(&BTreeSet::new())
        .compile(&doc)
        .unwrap();
    let legacy = api
        .compile_interactive_document_with_retained_result(
            &doc,
            catalog.clone(),
            BTreeMap::new(),
            BTreeMap::new(),
            &BTreeSet::new(),
            boundary,
        )
        .unwrap();
    assert_eq!(interactive.program(), legacy.program());
    assert_eq!(interactive.source_map(), legacy.source_map());
    assert!(
        interactive
            .program()
            .outputs
            .iter()
            .any(|o| o.name == "document:captured-result")
    );
    assert!(
        !plain
            .program()
            .outputs
            .iter()
            .any(|o| o.name == "document:captured-result")
    );
    assert_eq!(plain.program(), api.compile(&doc).unwrap().program());

    let doc = document("x := signal\nx\n");
    let body = mech_core::SchemaBody::Bool;
    let from_body = api
        .with_catalog(catalog.clone())
        .inputs([("signal".into(), body.clone())])
        .compile(&doc)
        .unwrap();
    let from_draft = api
        .with_catalog(catalog)
        .inputs([("signal".into(), mech_core::SchemaDraft::from(body))])
        .compile(&doc)
        .unwrap();
    assert_eq!(from_body.program(), from_draft.program());
    assert_eq!(from_body.source_map(), from_draft.source_map());
    assert_eq!(from_body.program().inputs.len(), 1);
}

#[cfg(feature = "resident-artifact")]
#[test]
fn standalone_temporal_definitions_keep_patterns_and_refuse_missing_producers() {
    let mut catalog = FunctionCatalogBuilder::new();
    mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let frontend = CanonicalSourceFrontend;
    // Isolating a declaration cannot import a producer or change a match arm.
    let choice = "false? | true => 7u64 | false => 60u64.";
    let mut schema = None;
    for bound in [None, Some(":constant"), Some(":fixed"), Some(":on(tick)")] {
        let text = match bound {
            Some(bound) => format!("rate<u64 ~ {bound}> := {choice}"),
            None => choice.to_owned(),
        };
        for product in [
            frontend.compile(&document(&text)),
            if bound.is_some() {
                frontend.compile_definition(&definition(&text))
            } else {
                frontend.compile_expression(&expression(&text))
            },
        ] {
            let artifact = product.unwrap().compile_artifact().unwrap();
            let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
            let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
            for program in [&artifact, &decoded] {
                let mut instance = activate(
                    ReactiveInstanceId::new(0x540, 1),
                    program,
                    &catalog,
                    &ActivationFacts::default(),
                )
                .unwrap();
                assert!(instance.plan.inputs.is_empty());
                for _ in 0..2 {
                    instance.turn(&[]).unwrap();
                    let value = instance.copied_output(0).unwrap();
                    assert_eq!(
                        value.schema_key(),
                        *schema.get_or_insert(value.schema_key())
                    );
                    assert_eq!(
                        value.canonical_data_draft().unwrap(),
                        ValueDataDraft::U64(60)
                    );
                }
            }
        }
    }
    for bound in [":fresh(gps)", ":on(gps)"] {
        let text = format!("rate<u64 ~ {bound}> := 60u64");
        let whole = frontend
            .compile(&document(&text))
            .err()
            .expect("unbound event");
        let isolated = frontend
            .compile_definition(&definition(&text))
            .err()
            .expect("unbound event");
        assert_eq!(isolated.code, whole.code);
        assert_eq!(isolated.anchor.range, whole.anchor.range);
        assert_eq!(isolated.message, whole.message);
        assert!(isolated.message.contains("gps"), "{isolated}");
    }
}
