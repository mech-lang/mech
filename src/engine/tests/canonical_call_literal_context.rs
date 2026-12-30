#![cfg(feature = "source_default")]

use std::sync::Arc;

use mech_core::{
    AccessMode, AliasPolicy, BuiltinScalarKind, CanonicalFunctionSpecializer,
    ChangeDetectionPolicy, DeliveryMode, ExternalInteraction, FunctionCatalog,
    FunctionCatalogBuilder, FunctionExport, FunctionExposure, FunctionTypeDeclaration,
    InputKindScheme, InputPortLayout, InputPortPolicy, KindExpr, KindParameter, KindParameterId,
    KindScheme, MResult, OperationContractDeclaration, OutputConstruction, OutputPortPolicy,
    ShapeRule, SpecializationContext, SpecializationInvocation, SpecializedFunction, ValueData,
};
use mech_engine::{
    CanonicalSourceFrontend, CanonicalSourceProgram, SourceSemanticError, SourceValue,
};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};

struct MetadataOnly;

impl CanonicalFunctionSpecializer for MetadataOnly {
    fn specialize_invocation(
        &self,
        _invocation: &SpecializationInvocation,
        _context: &mut SpecializationContext<'_>,
    ) -> MResult<SpecializedFunction> {
        panic!("source metadata tests must not invoke an execution factory")
    }
}

fn kind(kind: BuiltinScalarKind) -> KindExpr {
    KindExpr::Named(kind.kind_id())
}

fn fixed(inputs: Vec<KindExpr>, output: KindExpr) -> KindScheme {
    KindScheme::new(
        Box::new([]),
        Box::new([]),
        InputKindScheme::Fixed(inputs.into_boxed_slice()),
        Box::new([output]),
        Box::new([]),
    )
    .unwrap()
}

fn register(
    builder: &mut FunctionCatalogBuilder,
    item: &str,
    schemes: Vec<KindScheme>,
    names: Option<&[&str]>,
) {
    let contracts = schemes
        .iter()
        .map(|scheme| {
            let InputKindScheme::Fixed(inputs) = scheme.inputs() else {
                unreachable!()
            };
            OperationContractDeclaration {
                inputs: InputPortLayout::Fixed(
                    vec![
                        InputPortPolicy {
                            access: AccessMode::Read,
                            delivery: DeliveryMode::Signal
                        };
                        inputs.len()
                    ]
                    .into_boxed_slice(),
                ),
                outputs: Box::new([OutputPortPolicy {
                    access: AccessMode::Write,
                    delivery: DeliveryMode::Signal,
                    construction: OutputConstruction::FullWrite {
                        shape: ShapeRule::Declared,
                    },
                    alias: AliasPolicy::NoAlias,
                    change_detection: ChangeDetectionPolicy::ExactScalar,
                }]),
                interaction: ExternalInteraction::Pure,
            }
        })
        .collect();
    let mut declaration = FunctionTypeDeclaration::from_schemes(schemes);
    declaration.parameter_names = names.map(|names| {
        names
            .iter()
            .map(|name| (*name).to_string())
            .collect::<Vec<_>>()
            .into_boxed_slice()
    });
    let canonical_name = format!("fixture/{item}");
    let operation = builder
        .insert_canonical_specializer_with_contracts(
            &canonical_name,
            declaration,
            contracts,
            Arc::new(MetadataOnly),
        )
        .unwrap();
    builder
        .insert_export(FunctionExport {
            operation,
            canonical_name,
            module: Some("fixture".into()),
            item: Some(item.into()),
            exposure: FunctionExposure::ModuleOnly,
        })
        .unwrap();
}

fn catalog() -> Arc<FunctionCatalog> {
    use BuiltinScalarKind::{Bool, F32, F64, I64, String as Text, U64};
    let mut builder = FunctionCatalogBuilder::new();
    for (item, scalar) in [
        ("unsigned", U64),
        ("signed", I64),
        ("string", Text),
        ("boolean", Bool),
    ] {
        register(
            &mut builder,
            item,
            vec![fixed(vec![kind(scalar)], kind(scalar))],
            Some(&["value"]),
        );
    }
    register(
        &mut builder,
        "shared",
        vec![
            fixed(vec![kind(F32), kind(U64)], kind(F32)),
            fixed(vec![kind(F64), kind(U64)], kind(F64)),
        ],
        Some(&["value", "precision"]),
    );
    register(
        &mut builder,
        "ambiguous",
        vec![
            fixed(vec![kind(U64)], kind(U64)),
            fixed(vec![kind(F64)], kind(F64)),
        ],
        None,
    );
    register(
        &mut builder,
        "arity",
        vec![
            fixed(vec![kind(U64)], kind(U64)),
            fixed(vec![kind(F64), kind(F64)], kind(F64)),
        ],
        None,
    );
    let parameter = KindParameterId::new(0);
    let generic = KindScheme::new(
        Box::new([KindParameter {
            id: parameter,
            upper_bound: None,
        }]),
        Box::new([]),
        InputKindScheme::Fixed(Box::new([KindExpr::Parameter(parameter)])),
        Box::new([KindExpr::Parameter(parameter)]),
        Box::new([]),
    )
    .unwrap();
    register(&mut builder, "generic", vec![generic], None);
    register(&mut builder, "first", vec![fixed(vec![], kind(U64))], None);
    register(&mut builder, "second", vec![fixed(vec![], kind(F64))], None);
    Arc::new(builder.build().unwrap())
}

fn compile(source: &str) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    let source = format!("+> fixture\n{source}");
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0xC011), Revision(0), source.as_str()).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean(), "{source}");
    let document = DocumentSyntax::cast(parsed.syntax()).unwrap();
    CanonicalSourceFrontend.compile_document_with_catalog(&document, catalog())
}

fn argument(compiled: &CanonicalSourceProgram, ordinal: usize) -> &ValueData {
    let call = compiled
        .program()
        .nodes
        .iter()
        .rev()
        .find(|node| {
            node.operation()
                .is_some_and(|op| op.canonical_name().starts_with("fixture/"))
        })
        .expect("fixture invocation");
    let SourceValue::Constant(id) = call.inputs[ordinal] else {
        panic!("expected a literal argument")
    };
    compiled.constants().get(id).unwrap().data()
}

#[test]
fn concrete_argument_context_is_generic_and_checked_before_default_f64_lowering() {
    let compiled = compile("x := fixture/unsigned(18446744073709551615)\n").unwrap();
    assert!(matches!(argument(&compiled, 0), ValueData::U64(u64::MAX)));
    let compiled = compile("x := fixture/signed(-9223372036854775808)\n").unwrap();
    assert!(matches!(argument(&compiled, 0), ValueData::I64(i64::MIN)));
    // An exact untyped spelling can fill an integer argument if its
    // mathematical value is whole and in range (§§4.1–4.2).
    for (token, expected) in [("-0", 0), ("9.0", 9), ("1e1", 10)] {
        let source = format!("x := fixture/unsigned({token})\n");
        let compiled = compile(&source).unwrap();
        assert!(
            matches!(argument(&compiled, 0), ValueData::U64(x) if *x == expected),
            "{source}"
        );
    }
    for value in [
        "-1",
        "18446744073709551616",
        "9.5",
        "1e-1",
        "9<f64>",
        "9<i64>",
    ] {
        assert!(
            compile(&format!("x := fixture/unsigned({value})\n")).is_err(),
            "{value}"
        );
    }
}

#[test]
fn contexts_use_arity_consensus_and_skip_ambiguous_or_generic_parameters() {
    let compiled = compile("x := fixture/arity(9)\n").unwrap();
    assert!(matches!(argument(&compiled, 0), ValueData::U64(9)));
    for item in ["ambiguous", "generic"] {
        let compiled = compile(&format!("x := fixture/{item}(9)\n")).unwrap();
        assert!(matches!(argument(&compiled, 0), ValueData::F64(value) if value.to_f64() == 9.0));
    }
    for item in ["string", "boolean"] {
        assert!(compile(&format!("x := fixture/{item}(9)\n")).is_err());
    }
}

#[test]
fn aliases_and_bound_names_share_the_same_parameter_context() {
    for source in [
        "x := fixture/shared(1.25, 9)\n",
        "x := fixture/shared(precision: 9, value: 1.25)\n",
        "+> chosen := fixture/shared\nx := chosen(precision: 9, 1.25)\n",
    ] {
        let compiled = compile(source).unwrap();
        assert!(matches!(argument(&compiled, 0), ValueData::F64(value) if value.to_f64() == 1.25));
        assert!(matches!(argument(&compiled, 1), ValueData::U64(9)));
    }
    let compiled = compile("x := fixture/shared(1.25<f32>, 9)\n").unwrap();
    assert!(matches!(argument(&compiled, 0), ValueData::F32(value) if value.to_f32() == 1.25));
    assert!(compile("x := fixture/shared(1.25, 9<f64>)\n").is_err());
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
#[test]
fn checked_catalog_calls_only_contextualize_open_unambiguous_formals() {
    let checked = |body: &str| {
        let source = format!("+> fixture\n{body}\n");
        let document = mech_syntax::draft16::parse_document(&source).unwrap();
        CanonicalSourceFrontend
            .compile_document_projection_with_grants(
                "main",
                &document,
                Some(catalog()),
                &Default::default(),
                &Default::default(),
                &Default::default(),
                Default::default(),
                None,
                None,
                None,
                |_, _| Ok(None),
            )
            .map(|(live, defaults)| {
                assert!(defaults.is_none());
                live
            })
    };
    let unsigned = checked("x := fixture/unsigned(18446744073709551615)").unwrap();
    assert!(matches!(argument(&unsigned, 0), ValueData::U64(u64::MAX)));
    let signed = checked("x := fixture/signed(-9223372036854775808)").unwrap();
    assert!(matches!(argument(&signed, 0), ValueData::I64(i64::MIN)));
    let single = checked("x := fixture/arity(9)").unwrap();
    assert!(matches!(argument(&single, 0), ValueData::U64(9)));
    for name in ["ambiguous", "generic"] {
        let graph = checked(&format!("x := fixture/{name}(9)")).unwrap();
        assert!(matches!(argument(&graph, 0), ValueData::F64(value) if value.to_f64() == 9.0));
    }
    for call in [
        "x := fixture/shared(precision: 9, value: 1.25<f32>)",
        "+> chosen := fixture/shared\nx := chosen(precision: 9, 1.25<f32>)",
    ] {
        let actual = checked(call).unwrap_or_else(|error| panic!("{call}: {error}"));
        assert!(matches!(argument(&actual, 0), ValueData::F32(_)));
        assert!(matches!(argument(&actual, 1), ValueData::U64(9)));
    }
    for arg in ["-1", "18446744073709551616", "9.5", "9<f64>", "9<i64>"] {
        let call = format!("x := fixture/unsigned({arg})");
        assert!(checked(&call).is_err(), "{call}");
    }
}

#[test]
fn named_argument_reordering_preserves_source_operation_order() {
    let compiled =
        compile("x := fixture/shared(precision: fixture/first(), value: fixture/second())\n")
            .unwrap();
    let nodes = &compiled.program().nodes;
    assert_eq!(
        nodes
            .iter()
            .map(|node| node.operation().unwrap().canonical_name())
            .collect::<Vec<_>>(),
        [
            "fixture/first",
            "fixture/second",
            "core/require-finite",
            "fixture/shared",
            "core/require-finite"
        ]
    );
    let edge = |node| SourceValue::NodeOutput {
        node,
        output_ordinal: 0,
    };
    assert_eq!(nodes[2].inputs.as_ref(), &[edge(1)]);
    assert_eq!(nodes[3].inputs.as_ref(), &[edge(2), edge(0)]);
    assert_eq!(nodes[4].inputs.as_ref(), &[edge(3)]);
    assert_eq!(compiled.constants().len(), 0);
}

/// Matching number schemas do not authorize a primitive with different
/// effects. A substitution must fail before any artifact can be published.
#[test]
fn numeric_operator_rejects_catalog_observation_with_identical_types() {
    reject_observing_addition("math/add", "1 + 2");
}

#[test]
fn string_addition_rejects_an_observing_replacement_at_the_operator() {
    for expression in [r#""a" + "b""#, r#"left + "b""#, r#""a" + right"#] {
        reject_observing_addition("string/concat", expression);
    }
}

fn reject_observing_addition(name: &str, expression: &str) {
    use mech_core::{ObservationContract, ObservationReplayPolicy};
    let mut builder = FunctionCatalogBuilder::new();
    let source = format!("x := {expression}");
    let (module, item) = name.split_once('/').unwrap();
    let mut contract = mech_core::maintained_operation_contract(name, 2, false).unwrap();
    contract.interaction = ExternalInteraction::Observation(ObservationContract {
        replay: ObservationReplayPolicy::CaptureAsInputFact,
    });
    let operation = builder
        .insert_canonical_specializer_with_contracts(
            name,
            mech_core::maintained_source_type_declaration(name).unwrap(),
            vec![contract],
            Arc::new(MetadataOnly),
        )
        .unwrap();
    builder
        .insert_export(FunctionExport {
            operation,
            canonical_name: name.into(),
            module: Some(module.into()),
            item: Some(item.into()),
            exposure: FunctionExposure::ModuleOnly,
        })
        .unwrap();
    let catalog = Arc::new(builder.build().unwrap());
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0xC011), Revision(0), source.as_str()).unwrap(),
        ParseConfig::default(),
    );
    let document = DocumentSyntax::cast(parsed.syntax()).unwrap();
    let error = CanonicalSourceFrontend
        .compile_document_with_catalog(&document, catalog)
        .err()
        .expect("an observation cannot implement addition");
    assert_eq!(
        error.code,
        "source-semantics/incompatible-operator-contract"
    );
    assert!(error.message.contains(name));
    let range = error.anchor.range;
    assert_eq!(
        &source[range.start.0 as usize..range.end.0 as usize],
        expression
    );
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
#[test]
fn linked_modules_must_agree_on_the_intermediate_float_policy() {
    use mech_engine::{CanonicalSourceFrontend, draft16::Program};
    use mech_syntax::draft16::parse_document;
    let producer = parse_document("ratio(x<f64>) => <f64> := x / (x * x).\n<+ ratio").unwrap();
    let consumer = parse_document("+> dep/{ratio}\nanswer := ratio(1.0)").unwrap();
    for policy in [false, true] {
        let frontend = CanonicalSourceFrontend::default().with_ieee_intermediates(policy);
        let dep = frontend.check_module(&producer, "dep", &[], None).unwrap();
        let imports = [dep.interface().clone()];
        let mut program = Program::default();
        program.link(dep).unwrap();
        let mismatched = CanonicalSourceFrontend::default()
            .with_ieee_intermediates(!policy)
            .check_module(&consumer, "app", &imports, None)
            .unwrap();
        let message = program
            .link(mismatched)
            .expect_err("incompatible float policies");
        assert!(
            message.message.contains("float policy") && message.message.contains("dep"),
            "{message}"
        );
        assert!(program.module("app").is_none());
        let matched = frontend
            .check_module(&consumer, "app", &imports, None)
            .unwrap();
        program.link(matched).unwrap();
    }
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
#[test]
fn linked_emission_rejects_substituting_an_unchecked_document() {
    use mech_engine::draft16::{Optimizations, Program};

    let source = "+> fixture\nx := fixture/unsigned(12u64)";
    let parse = |text: &str| mech_syntax::draft16::parse_document(text).unwrap();
    let frontend = CanonicalSourceFrontend::default();
    let mut program = Program::default();
    let original = parse(source);
    program
        .link(
            frontend
                .check_module(&original, "app", &[], Some(catalog()))
                .unwrap(),
        )
        .unwrap();

    // String clients can parse the same source separately. Both parser
    // calls start with the same document id and revision, even after an edit.
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let emit = |tree: &DocumentSyntax| {
            frontend.compile_resolved_sources(
                &[(0, "app", tree.clone())],
                1,
                &program,
                catalog(),
                options,
            )
        };
        emit(&original).unwrap();
        emit(&parse(source)).unwrap();
        let replacement = parse(&source.replace("12u64", "99u64"));
        let error = emit(&replacement)
            .err()
            .expect("the same-length edit must be checked before graph construction");
        assert_eq!(error.code, "source-semantics/stale-module");
        // A host-created root may reuse the original green tree with
        // a different backing snapshot. It has no parser identity proof.
        let rebuilt = DocumentSyntax::cast(mech_syntax::document::SyntaxNode::new_root(
            original.syntax().green().clone(),
            replacement.syntax().source().clone(),
        ))
        .unwrap();
        assert!(emit(&rebuilt).is_err());
        // The reverse pairing is stale too. The bytes match the checked
        // input, but the caller's tree describes an addition, not a literal.
        let other = parse(&source.replace("12u64", "1 + 2"));
        let wrong_tree = DocumentSyntax::cast(mech_syntax::document::SyntaxNode::new_root(
            other.syntax().green().clone(),
            original.syntax().source().clone(),
        ))
        .unwrap();
        let error = emit(&wrong_tree)
            .err()
            .expect("matching text cannot authenticate a different host-built tree");
        assert_eq!(error.code, "source-semantics/stale-module");
        let restored = DocumentSyntax::cast(mech_syntax::document::SyntaxNode::new_root(
            original.syntax().green().clone(),
            original.syntax().source().clone(),
        ))
        .unwrap();
        emit(&restored).unwrap();
        let policy_error = CanonicalSourceFrontend::default()
            .with_ieee_intermediates(true)
            .compile_resolved_sources(
                &[(0, "app", original.clone())],
                1,
                &program,
                catalog(),
                options,
            )
            .err()
            .expect("changing the float policy requires a fresh check");
        assert_eq!(policy_error.code, "source-semantics/stale-module");
    }
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
#[test]
fn set_symbols_use_operator_exports_without_exposing_internal_names() {
    use mech_engine::draft16::Program;
    use mech_syntax::draft16::parse_document;

    let mut builder = FunctionCatalogBuilder::new();
    let operators = [
        ("1u64", "∈", "set/element-of"),
        ("2u64", "∉", "set/not-element-of"),
        ("{1u64,2u64}", "⊃", "set/proper-superset"),
        ("{1u64,2u64}", "Δ", "set/symmetric-difference"),
    ];
    for (_, _, name) in operators {
        let operation = builder
            .insert_maintained_specializer_with_contracts(
                name,
                vec![mech_core::maintained_operation_contract(name, 2, false).unwrap()],
                Arc::new(MetadataOnly),
            )
            .unwrap();
        builder
            .insert_export(FunctionExport {
                operation,
                canonical_name: name.into(),
                module: None,
                item: None,
                exposure: FunctionExposure::Internal,
            })
            .unwrap();
    }
    let host = Arc::new(builder.build().unwrap());
    let empty = Arc::new(FunctionCatalog::empty());
    let frontend = CanonicalSourceFrontend::default();
    for (left, symbol, name) in operators {
        let doc = parse_document(&format!("answer := {left} {symbol} {{1u64}}\nanswer")).unwrap();
        let named = parse_document(&format!("answer := {name}({left}, {{1u64}})")).unwrap();
        assert!(
            frontend
                .check_module(&named, "app", &[], Some(host.clone()))
                .is_err()
        );
        assert!(
            frontend
                .check_module(&doc, "app", &[], Some(empty.clone()))
                .is_err()
        );
        let ordinary = frontend
            .compile_document_with_catalog(&doc, host.clone())
            .unwrap();
        for catalog in [None, Some(host.clone())] {
            let module = frontend.check_module(&doc, "app", &[], catalog).unwrap();
            let mut program = Program::default();
            program.link(module).unwrap();
            let compile = |catalog| {
                frontend.compile_resolved_sources(
                    &[(0, "app", doc.clone())],
                    1,
                    &program,
                    catalog,
                    Default::default(),
                )
            };
            let checked = compile(host.clone()).unwrap();
            for graph in [&ordinary, &checked] {
                assert!(
                    graph
                        .source_map()
                        .nodes
                        .iter()
                        .any(|node| node.operation == name)
                );
                graph.compile_artifact().unwrap();
            }
            assert!(compile(empty.clone()).is_err());
        }
    }
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
#[test]
fn checked_catalog_replacement_must_keep_the_selected_export_declaration_and_contract() {
    use mech_core::{ObservationContract, ObservationReplayPolicy};
    use mech_engine::draft16::Program;

    let source = "+> fixture\nx := fixture/unsigned(12u64)";
    let document = mech_syntax::draft16::parse_document(source).unwrap();
    let frontend = CanonicalSourceFrontend::default();
    let original = catalog();
    let module = frontend
        .check_module(&document, "app", &[], Some(original.clone()))
        .unwrap();
    let mut program = Program::default();
    program.link(module).unwrap();

    let name = "fixture/unsigned";
    for change in ["none", "alias", "parameter", "interaction"] {
        let mut export = original
            .module_export("fixture", "unsigned")
            .unwrap()
            .clone();
        let mut declaration = original.source_type_declaration(name).unwrap().clone();
        let mut contract = original
            .source_operation_contract(name, 1, false)
            .unwrap()
            .clone();
        let code = match change {
            "alias" => {
                export.item = Some("renamed".into());
                Some("source-semantics/unknown-function")
            }
            "parameter" => {
                declaration.parameter_names = None;
                Some("source-semantics/unsupported-checked-call")
            }
            "interaction" => {
                contract.interaction = ExternalInteraction::Observation(ObservationContract {
                    replay: ObservationReplayPolicy::CaptureAsInputFact,
                });
                Some("source-semantics/unsupported-checked-call")
            }
            "none" => None,
            _ => unreachable!(),
        };
        let mut builder = FunctionCatalogBuilder::new();
        builder
            .insert_canonical_specializer_with_contracts(
                name,
                declaration,
                vec![contract],
                Arc::new(MetadataOnly),
            )
            .unwrap();
        builder.insert_export(export).unwrap();
        let replacement = Arc::new(builder.build().unwrap());
        let result = frontend.compile_resolved_sources(
            &[(0, "app", document.clone())],
            1,
            &program,
            replacement,
            Default::default(),
        );
        let Some(code) = code else {
            let checked = result.unwrap();
            let projection = compile("n := 12u64\nx := n_unsigned\n").unwrap();
            for program in [&checked, &projection] {
                assert!(matches!(argument(program, 0), ValueData::U64(12)));
            }
            assert_eq!(
                checked.program().nodes[0].operation(),
                projection.program().nodes[0].operation()
            );
            assert_eq!(checked.contracts(), projection.contracts());
            continue;
        };
        let error = result.err().expect("a changed binding must fail");
        assert_eq!(error.code, code, "{change}");
        let range = error.anchor.range;
        assert_eq!(
            &source[range.start.0 as usize..range.end.0 as usize],
            "fixture/unsigned(12u64)",
            "{change}"
        );
    }
}
