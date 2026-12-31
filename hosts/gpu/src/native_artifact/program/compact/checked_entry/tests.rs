use super::*;
use crate::native_artifact::{NativeCompileLimits, NativeCompilerConfiguration, emit_checked_compact_object};
use mech_core::{
    DimensionEnvironmentBuilder, DimensionExpr as D, DimensionLifetime, DimensionParameterOrigin,
    IntegerWidth as I, SchemaBody as Body, SchemaDraft,
};
use mech_engine::{CanonicalSourceFrontend, ProgramArtifact};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};

fn document(source: &str) -> DocumentSyntax {
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0x3443), Revision(1), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(
        parsed.is_strictly_clean(),
        "{source}: {:?}",
        parsed.diagnostics
    );
    DocumentSyntax::cast(parsed.syntax()).unwrap()
}
fn artifact(source: &str) -> ProgramArtifact {
    CanonicalSourceFrontend
        .compile_document_with_catalog(&document(source), mech_stdlib::source_catalog())
        .unwrap()
        .compile_artifact()
        .unwrap()
}
fn checked(source: &str) -> Result<CheckedCompactObject, NativeCompileError> {
    emit_checked_compact_object(
        &artifact(source),
        &mech_stdlib::source_catalog(),
        &NativeCompilerConfiguration::capture([]),
        NativeCompileLimits::default(),
        "witness",
        None,
    )
}
#[test]
fn exact_semantic_ports_exclude_physical_aliases() {
    use mech_core::IntegerInterval;
    let port = |body| {
        admission::port(
            &SchemaDraft {
                dimension_parameters: Box::new([]),
                body,
            }
            .finalize()
            .unwrap(),
        )
    };
    assert_eq!(
        port(Body::Bool).unwrap().kind,
        crate::native_artifact::CompactPortKind::Bool
    );
    for ty in [
        Body::UnsignedInteger(I::W8),
        Body::UnsignedInteger(I::W16),
        Body::Id,
        Body::Index,
        Body::String,
        Body::IntegerInterval(IntegerInterval::Unsigned {
            width: I::W64,
            lower: 0,
            upper: 5,
            upper_inclusive: true,
        }),
    ] {
        assert!(port(ty).is_err());
    }
}
#[test]
fn schema_local_dimensions_preserve_bounds_repetition_and_expressions() {
    let mut env = DimensionEnvironmentBuilder::new();
    let p = env
        .declare(
            DimensionParameterOrigin::Explicit,
            DimensionLifetime::Turn,
            D::Constant(1),
            Some(D::Constant(3)),
        )
        .unwrap();
    let q = env
        .declare(
            DimensionParameterOrigin::Inferred,
            DimensionLifetime::Turn,
            D::Constant(0),
            None,
        )
        .unwrap();
    let matrix = |dimensions| {
        SchemaDraft {
            dimension_parameters: env.declarations().into(),
            body: Body::Matrix {
                element: Box::new(Body::UnsignedInteger(I::W8)),
                dimensions,
            },
        }
        .finalize()
        .unwrap()
    };
    let a = admission::port(&matrix(Box::new([D::Parameter(p), D::Parameter(p)])))
        .unwrap()
        .shape
        .unwrap();
    assert!(a.equal_extents);
    assert_eq!((a.row_min, a.row_max), (1, 3));
    let b = admission::port(&matrix(Box::new([D::Constant(1), D::Parameter(q)])))
        .unwrap()
        .shape
        .unwrap();
    assert!(!b.equal_extents);
    assert_eq!((b.column_min, b.column_max), (0, u64::MAX));
    assert!(
        admission::port(&matrix(Box::new([
            D::Constant(1),
            D::Add(vec![D::Parameter(q), D::Constant(2)].into())
        ])))
        .is_err()
    );
    let r = env
        .declare(
            DimensionParameterOrigin::Explicit,
            DimensionLifetime::Turn,
            D::Parameter(p),
            None,
        )
        .unwrap();
    let dependent = SchemaDraft {
        dimension_parameters: env.into_declarations(),
        body: Body::Matrix {
            element: Box::new(Body::UnsignedInteger(I::W8)),
            dimensions: Box::new([D::Constant(1), D::Parameter(r)]),
        },
    }
    .finalize()
    .unwrap();
    assert!(admission::port(&dependent).is_err());
}
#[test]
fn every_successful_path_must_own_the_byte_result() {
    let catalog = mech_stdlib::source_catalog();
    let mixed = document(
        "+> sequence\nxs := input<[u8]>\n(flag<bool>? | true => sequence/append(xs, 1u8) | false => xs)\n",
    );
    // A concrete two-row result cannot join the appended row. A wildcard
    // input, by contrast, permits a checked matrix conversion at the join.
    let incompatible = document(
        "+> sequence\nxs := input<[u8]>\n(flag<bool>? | true => sequence/append(xs, 1u8) | false => [1u8 2u8;3u8 4u8])\n",
    );
    let frontend_error = CanonicalSourceFrontend
        .compile_document_with_catalog(&incompatible, catalog.clone())
        .err()
        .unwrap();
    assert_eq!(
        frontend_error.code,
        "source-semantics/incompatible-match-result-kind"
    );
    let general = CanonicalSourceFrontend
        .compile_document_with_catalog(&mixed, catalog.clone())
        .unwrap()
        .compile_artifact()
        .unwrap();
    // A retained port preserves the live width of the row. A detached
    // snapshot would require an exact closed schema before native admission.
    let mut env = DimensionEnvironmentBuilder::new();
    let columns = env
        .declare(
            DimensionParameterOrigin::Inferred,
            DimensionLifetime::Turn,
            D::Constant(0),
            None,
        )
        .unwrap();
    let row = SchemaDraft {
        dimension_parameters: env.into_declarations(),
        body: Body::Matrix {
            element: Box::new(Body::UnsignedInteger(I::W8)),
            dimensions: Box::new([D::Constant(1), D::Parameter(columns)]),
        },
    };
    let root = mech_engine::CanonicalOrderedDocument {
        document: mixed,
        identity: 0,
        input_schemas: std::collections::BTreeMap::from([("input".into(), row)]),
        nominal_origin: None,
        nominal_package_id: None,
        publish_result: true,
        resource_writes: Default::default(),
        imports: Default::default(),
        resolved_modules: Default::default(),
    };
    let mixed = CanonicalSourceFrontend
        .compile_ordered_documents_with_catalog_schema_drafts(&[root], catalog.clone())
        .unwrap()
        .compile_artifact()
        .unwrap();
    let ownership = "checked compact byte output must be owned or empty on every successful path";
    for (original, expected) in [
        (artifact("input<[u8]>\n"), ownership),
        (mixed, ownership),
        (general, "unsupported checked compact library operation"),
    ] {
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for image in [original, decoded] {
            let denied = emit_checked_compact_object(
                &image,
                &catalog,
                &NativeCompilerConfiguration::capture([]),
                Default::default(),
                "borrowed",
                None,
            );
            assert!(matches!(
                denied,
                Err(NativeCompileError::InvalidPlan { node: Some(_), reason }) if reason == expected
            ));
        }
    }
    let result =
        checked("+> sequence\nsequence/append(sequence/append(input<[u8]>,1u8),2u8)\n").unwrap();
    assert_eq!(result.contract().append_site_count(), 2);
}
#[test]
fn reachable_loop_bulk_operation_and_provider_are_refused() {
    assert!(checked("+> sequence\nsequence/clear(input<[u8]>)\n").is_err());
    assert!(checked("step(x<u64>) => <u64> := x + 1u64\ninput<u64> |3> step\n").is_err());
    let source = "+> @out := cli/stdout\n@out/line <- \"hello\"\n";
    let catalog = mech_stdlib::source_catalog();
    let requests = std::collections::BTreeMap::from([(
        "@out/line".into(),
        mech_core::ExecutionResourceRequest {
            base_uri: "test://stdout".into(),
            path: "line".into(),
            context_name: "stdout".into(),
            operation: "send".into(),
            intent: mech_core::ResourceIntent::Send,
            delivery: mech_core::ResourceDelivery::Snapshot,
        },
    )]);
    let artifact = CanonicalSourceFrontend
        .compile_interactive_document_with_catalog_and_resources(
            &document(source),
            catalog.clone(),
            Default::default(),
            Default::default(),
            requests,
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
    let denied = emit_checked_compact_object(
        &artifact,
        &catalog,
        &NativeCompilerConfiguration::capture([]),
        Default::default(),
        "provider",
        None,
    );
    assert!(matches!(
        denied,
        Err(NativeCompileError::InvalidPlan {
            node: Some(_),
            reason: "checked compact invocation excludes providers and effects"
        })
    ));
}
#[test]
fn valid_symbols_and_compile_limits_are_checked() {
    for valid in ["a", "_x9", &"a".repeat(64)] {
        assert_eq!(
            symbol(valid, false).unwrap(),
            format!("mech_compact_{valid}_v1")
        );
        assert_eq!(
            symbol(valid, true).unwrap(),
            format!("mech_compact_{valid}_v2")
        );
    }
    for invalid in ["", "7x", "x.y", "é", &"x".repeat(65)] {
        assert!(symbol(invalid, false).is_err());
    }
    let a = artifact("left<u64> + right<u64>\n");
    let config = NativeCompilerConfiguration::capture([]);
    let collision = emit_checked_compact_object(
        &a,
        &mech_stdlib::source_catalog(),
        &config,
        Default::default(),
        "closed",
        None,
    )
    .unwrap();
    assert_eq!(collision.module_symbol(), "mech_compact_closed_v1");
    for limits in [
        NativeCompileLimits {
            max_inputs: 1,
            ..Default::default()
        },
        NativeCompileLimits {
            max_nodes: 1,
            ..Default::default()
        },
        NativeCompileLimits {
            max_outputs: 0,
            ..Default::default()
        },
        NativeCompileLimits {
            max_code_bytes: 1,
            ..Default::default()
        },
        NativeCompileLimits {
            max_stack_bytes: 1,
            ..Default::default()
        },
        NativeCompileLimits {
            max_definition_table_bytes: 0,
            ..Default::default()
        },
    ] {
        assert!(
            emit_checked_compact_object(
                &a,
                &mech_stdlib::source_catalog(),
                &config,
                limits,
                "limited",
                None
            )
            .is_err()
        );
    }
}

#[test]
fn normal_byte_row_concatenation_emits_a_checked_production_contract() {
    let source = artifact(include_str!("../../../../../tests/fixtures/native/production_row_join.mec"));
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&source).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let config = NativeCompilerConfiguration::capture([]);
    let mut results = Vec::new();
    for artifact in [source, decoded] {
        let compiled = crate::native_artifact::emit_checked_compact_library_object(
            &artifact, &mech_stdlib::source_catalog(), &config, NativeCompileLimits::default(),
            "production_row_join", None,
        ).unwrap();
        let contract = compiled.contract();
        assert_eq!(contract.format_version(), 9);
        assert_eq!(contract.work_policy_version(), 9);
        assert_eq!(contract.append_site_count(), 0);
        assert!(contract.uses_heap());
        assert!(contract.fixed_work() > 0 && contract.generated_code_bytes() > 0);
        assert!(contract.native_stack_bytes() > 0);
        results.push((contract.fixed_work(), contract.generated_code_bytes(), contract.native_stack_bytes()));
    }
    assert_eq!(results[0], results[1]);
}

#[test]
fn checked_limits_cover_every_root_in_the_emitted_object() {
    use crate::native_artifact::{
        NativeCompilationReport, emit_checked_compact_library_object,
    };
    use cranelift_object::object::{File, Object, ObjectSection, SectionKind};

    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    for (library, source) in [
        (false, "left<u64> + right<u64>\n"),
        (true, include_str!("../../../../../tests/fixtures/native/production_row_join.mec")),
    ] {
        let original = artifact(source);
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        let mut previous = None;
        for image in [original, decoded] {
            let emit = if library {
                emit_checked_compact_library_object
            } else {
                emit_checked_compact_object
            };
            let run = |limits, report: Option<&mut NativeCompilationReport>| {
                emit(&image, &catalog, &config, limits, "physical", report)
            };
            let baseline = run(Default::default(), None).unwrap();
            let parsed = File::parse(baseline.object_bytes()).unwrap();
            let text: u64 = parsed.sections().filter(|s| s.kind() == SectionKind::Text)
                .map(|s| s.size()).sum();
            assert_eq!(baseline.contract().generated_code_bytes(), text);
            let stack = baseline.contract().native_stack_bytes();
            assert!(text > 1 && stack > 1);
            let digest = contract::digest(&baseline.contract, baseline.contract().format_version());
            for data in [baseline.contract.as_slice(), digest.as_slice()] {
                assert_eq!(
                    baseline.object_bytes().windows(data.len()).filter(|&s| s == data).count(),
                    1
                );
            }
            if let Some(earlier) = previous.replace((stack, text)) {
                assert_eq!(earlier, (stack, text));
            }
            for (dimension, required) in [("stack_bytes", stack), ("code_bytes", text)] {
                for cap in [required - 1, required, required + 1] {
                    for observed in [false, true] {
                        let mut report = NativeCompilationReport::default();
                        let mut limits = NativeCompileLimits::default();
                        if dimension == "stack_bytes" {
                            limits.max_stack_bytes = cap;
                        } else {
                            limits.max_code_bytes = cap;
                        }
                        let result = run(limits, observed.then_some(&mut report));
                        if cap < required {
                            assert!(matches!(
                                result,
                                Err(NativeCompileError::Limit {
                                    dimension: name, required: actual, limit
                                }) if (name, actual, limit) == (dimension, required, cap)
                            ));
                        } else {
                            let actual = result.unwrap();
                            assert_eq!(actual.contract, baseline.contract);
                            assert_eq!(actual.object_bytes(), baseline.object_bytes());
                        }
                    }
                }
            }
        }
    }
}
