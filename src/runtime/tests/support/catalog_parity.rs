//! Source declarations and receiver projections use the installed catalog.
use super::*;

#[test]
fn installed_catalog_does_not_depend_on_an_unrelated_quantity() {
    cpu(calls);
}

pub fn calls(ex: &GraphNumericBackend, opt: Optimizations) {
    let float = |x| Data::F64(F64Bits::from_f64(x));
    for prefix in ["", "tag<m> := 1\n"] {
        for (program, expected) in [
            ("x := math/add(3.0, 4.0)", float(7.)),
            ("x := compare/eq(3.0, 4.0)", Data::Bool(false)),
            ("x := logic/not(false)", Data::Bool(true)),
            ("a := [1.0 2.0 3.0]\nx := matrix/dot(a, a)", float(14.)),
            ("x := sequence/length([1 2])", Data::U64(2)),
            (
                "+> text\ns := \"µ\"\nx := text/byte-length(s)",
                Data::U64(2),
            ),
            ("+> stats\nx := stats/sum([1.0 2.0 3.0])", float(6.)),
            ("+> stats/*\nx := sum([1.0 2.0 3.0])", float(6.)),
            ("+> stats/{sum}\nx := sum([1.0 2.0 3.0])", float(6.)),
            (
                "+> reduce := stats/sum\nx := reduce([1.0 2.0 3.0])",
                float(6.),
            ),
            (
                "+> reduce := stats/sum\na := [1.0 2.0 3.0]\nx := a_sum",
                float(6.),
            ),
        ] {
            let src = format!("{prefix}{program}\nx");
            on_routes(ex, opt, &src, |rt| {
                assert_eq!(output(rt), expected, "{src}")
            });
        }
        let source = format!("{prefix}~a<f64> := 1\n~> tick {{ a = 4 }}\nx := math/add(a, 2.0)\nx");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), float(3.));
            ex.reset_stats();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), float(6.));
            assert_eq!(ex.stats().calls, [1, 0, 0, 0], "one live addition");
            assert_float_dispatch(ex);
        });
        let source = format!("{prefix}x := math/add([1.0 2.0], [4.0 6.0])\nx");
        on_routes(ex, opt, &source, |rt| assert_row(rt, &[5., 8.]));
        let source = format!(
            "{prefix}+> stats\n~a<[f64]:1,2> := [1 2]\n~> tick {{ a[1] = 4 }}\nx := stats/sum(a)\nx"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), float(3.));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), float(6.));
        });
    }
    let module = "+> stats/sum\ntotal(x<[f64]:1,3>) => <f64> := sum(x).\n<+ total";
    let source = "tag<m> := 1\n+> totals/total\nx := total([1.0 2.0 3.0])\nx";
    on_modules(
        ex,
        opt,
        source,
        Default::default(),
        &[("totals", module)],
        |rt| {
            assert_eq!(output(rt), float(6.));
        },
    );
}

#[test]
fn catalog_visibility_survives_linking() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n"] {
            for program in [
                "x := compare/min(1.0, 2.0)",
                "x := math/sqrt(4.0)",
                "+> reduce := stats/sum\nx := stats/sum([3.0 4.0])",
            ] {
                rejects(opt, &format!("{prefix}{program}\nx"), "unknown-function");
            }
            rejects(
                opt,
                &format!("{prefix}+> stats/no-such-item\nx := 2\nx"),
                "unknown-function-import",
            );
        }
        rejects(
            opt,
            "+> math\na<m> := 4\nx := math/sqrt(a)\nx",
            "incompatible dimensions",
        );
    }
}

#[test]
fn linking_revalidates_the_actual_export_not_just_its_operation() {
    use mech_core::{
        FunctionCatalog, FunctionCatalogBuilder, FunctionExport, FunctionExposure, OperationId,
    };
    use mech_engine::{
        CanonicalSourceFrontend,
        draft16::{Module, Program},
    };
    use std::sync::Arc;

    let ordinary = mech_stdlib::source_catalog();
    let mut host = FunctionCatalogBuilder::from_catalog(&ordinary);
    host.insert_export(FunctionExport {
        operation: OperationId::from_name("stats/sum"),
        canonical_name: "stats/sum".into(),
        module: Some("example".into()),
        item: Some("total".into()),
        exposure: FunctionExposure::ModuleOnly,
    })
    .unwrap();
    let configured = Arc::new(host.build().unwrap());
    let src = "+> example/total\nx := total([1.0 2.0 3.0])\nx";
    let doc = mech_syntax::draft16::parse_document(src).unwrap();
    let module = Module::compile_with_catalog("test", src, &[], configured.clone()).unwrap();
    let mut program = Program::default();
    program.link(module).unwrap();
    let emit = |catalog| {
        CanonicalSourceFrontend::default().compile_resolved_sources(
            &[(0, "test", doc.clone())],
            1,
            &program,
            catalog,
            Default::default(),
        )
    };
    emit(configured).unwrap().compile_artifact().unwrap();
    let denied = emit(ordinary).err().expect("removed export");
    assert_eq!(denied.code, "source-semantics/unknown-function");
    assert!(denied.message.contains("stats/sum"), "{denied:?}");

    let empty = Arc::new(FunctionCatalog::empty());
    let err = Module::compile_with_catalog("test", "x := math/add(1,2)", &[], empty).unwrap_err();
    assert!(
        err.contains("unknown-function") && err.contains("math/add"),
        "{err}"
    );
}

#[test]
fn projected_collections_are_calls_before_selection_or_conversion() {
    cpu(collections);
}

pub fn collections(ex: &GraphNumericBackend, opt: Optimizations) {
    let text = |s: &str| Data::String(s.to_owned());
    for prefix in ["", "tag<m> := 1\n"] {
        for (imports, call) in [
            ("+> map\n+> sequence", "map/keys"),
            ("+> labels := map/keys", "labels"),
        ] {
            let source = format!("{prefix}{imports}\ncounts := {{\"a\": 2u64, \"b\": 1u64}}\n");
            for form in [format!("{call}(counts)"), "counts_keys".to_string()] {
                for (expr, expected) in [
                    (
                        format!("keys := {form}\nkeys"),
                        Data::Matrix([text("a"), text("b")].into()),
                    ),
                    (
                        format!("keys<{{string}}> := {form}\nkeys"),
                        Data::Set([text("a"), text("b")].into()),
                    ),
                    (format!("keys := {form}\nn := keys_length\nn"), Data::U64(2)),
                    (format!("x := {form}[1u64]\nx"), text("a")),
                    (format!("keys := {form}\nx := keys[2u64]\nx"), text("b")),
                ] {
                    let program = format!("{source}{expr}");
                    on_routes(ex, opt, &program, |rt| {
                        assert_eq!(output(rt), expected, "{program}")
                    });
                }
            }
        }
        for (expr, expected) in [
            (
                "+> map\nx := map/keys({\"a\": 2, \"b\": 1})",
                Data::Matrix([text("a"), text("b")].into()),
            ),
            (
                "+> map\ncounts := {\"a\": 2u64, \"b\": 1u64}\nx := counts_values",
                Data::Matrix([Data::U64(2), Data::U64(1)].into()),
            ),
            ("x := set/size({1, 2, 2})", Data::U64(2)),
            ("a := {1,2}\nb := {1,2,3}\nx := a ⊊ b", Data::Bool(true)),
            ("a := {1,2}\nb := {2,3}\nx := set/size(a ∪ b)", Data::U64(3)),
            ("x := set/proper-subset({1,2}, {1,2,3})", Data::Bool(true)),
            ("words := \"abc\"\nx := words_length", Data::U64(3)),
            ("x := set/not-equals({1,2}, {1,2,3})", Data::Bool(true)),
        ] {
            let program = format!("{prefix}{expr}\nx");
            on_routes(ex, opt, &program, |rt| {
                assert_eq!(output(rt), expected, "{program}")
            });
        }
    }
}

#[test]
fn call_renaming_preserves_the_exported_member() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n"] {
            for expr in ["counts_labels", "counts_missing"] {
                rejects(
                    opt,
                    &format!(
                        "{prefix}+> labels := map/keys\ncounts := {{\"a\": 1u64}}\nx := {expr}\nx"
                    ),
                    "unavailable-underscore-address",
                );
            }
        }
    }
}

#[test]
fn qualified_receiver_candidates_cannot_be_chosen_by_a_result_annotation() {
    use mech_core::{FunctionCatalogBuilder, FunctionExport, FunctionExposure, OperationId};
    use std::sync::Arc;
    let base = mech_stdlib::source_catalog();
    let mut host = FunctionCatalogBuilder::from_catalog(&base);
    let delegate = "map/keys";
    // Simulate a legacy host that can still advertise the whole spelling.
    // Its binding must not win over either compatible qualified operation.
    for (name, module, item, exposure) in [
        (
            "other/keys",
            Some("other".into()),
            Some("keys".into()),
            FunctionExposure::ModuleOnly,
        ),
        ("counts_keys", None, None, FunctionExposure::Prelude),
    ] {
        let op = host
            .insert_canonical_specializer_with_contract(
                name,
                base.source_type_declaration(delegate).unwrap().clone(),
                base.source_operation_contract(delegate, 1, true)
                    .unwrap()
                    .clone(),
                base.specializer(OperationId::from_name(delegate))
                    .unwrap()
                    .specializer
                    .clone(),
            )
            .unwrap();
        host.insert_export(FunctionExport {
            operation: op,
            canonical_name: name.into(),
            module,
            item,
            exposure,
        })
        .unwrap();
    }
    let host = Arc::new(host.build().unwrap());
    assert!(
        mech_engine::FunctionEnvironment::from_catalog_defaults(&host)
            .unwrap()
            .resolve_name("counts_keys")
            .is_some()
    );
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n"] {
            for target in ["keys", "keys<{string}>"] {
                let source = format!(
                    "{prefix}+> map\n+> alternate := other/keys\ncounts := {{\"a\": 1u64}}\n{target} := counts_keys\nkeys"
                );
                let error = RuntimeBuilder::new()
                    .function_catalog(host.clone())
                    .build_compiler()
                    .unwrap()
                    .with_graph_optimizations(opt)
                    .compile_source_artifact(&source)
                    .err()
                    .expect("ambiguous receiver");
                let diagnostic = format!("{error:?}");
                for part in ["ambiguous-underscore-address", "map/keys", "other/keys"] {
                    assert!(diagnostic.contains(part), "{source}: {diagnostic}");
                }
            }
        }
    }
}

#[test]
fn unit_suffixes_and_resource_segments_are_not_members() {
    cpu(suffixes);
}

pub fn suffixes(ex: &GraphNumericBackend, opt: Optimizations) {
    use super::super::sample_feed::{SampleFeed, sample_and_step};
    on_routes(ex, opt, "v<m_f64> := 1_000\nv", |rt| {
        assert_eq!(output(rt), Data::F64(F64Bits::from_f64(1000.0)));
    });
    for signature in ["(m_f64) => f64", "(x<m_f64>) => f64"] {
        let program = format!(
            "measure(d<m_f64>) => <f64> := d / 1<m>.\nf<{signature}> := measure\nx := f(2<m>)\nx"
        );
        on_routes(ex, opt, &program, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(2.0)))
        });
        rejects(
            opt,
            &program.replace("f(2<m>)", "f(2<s>)"),
            "incompatible dimensions",
        );
    }
    let feed = SampleFeed {
        base: "sensor://browser/body",
        fields: &["body/content/mech-sandbox/input/_value"],
    };
    let path = feed.fields[0];
    let program = format!(
        "@browser := {}{{:read({path}<m_f64>)}}\n~out<m> := 0\n~> tick {{ out = @browser/{path} }}\nout",
        feed.base
    );
    on_host(
        ex,
        opt,
        &program,
        Default::default(),
        &[],
        Some(feed),
        |rt| {
            for value in [1.25, 2.5] {
                sample_and_step(feed, rt, value).unwrap();
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(value)));
            }
        },
    );
}

#[test]
fn obsolete_operation_names_never_create_catalog_aliases() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n"] {
            for name in ["proper_subset", "not_equals"] {
                let source = format!("{prefix}x := set/{name}({{1,2}}, {{1,2,3}})\nx");
                rejects(opt, &source, "unavailable-underscore-address");
            }
        }
    }
}

#[test]
fn declaration_errors_locate_the_separator_and_suggest_a_spelling() {
    for (declaration, suggestion) in [
        ("ab_cd := 3", "ab-cd"),
        ("counts_keys := 7", "counts-keys"),
        ("<bad_name> := <u8>", "bad-name"),
        ("⟨bad_name⟩ := ⟨u8⟩", "bad-name"),
    ] {
        for prefix in ["", "tag<m> := 1\n"] {
            for opt in [Optimizations::NONE, Optimizations::ALL] {
                let source = format!("{prefix}n := 1_000\n{declaration}");
                let offset = source.rfind('_').unwrap();
                let error = builder()
                    .build_compiler()
                    .unwrap()
                    .with_graph_optimizations(opt)
                    .compile_source_artifact(&source)
                    .err()
                    .expect("forbidden declaration");
                let diagnostic = format!("{error:?}");
                for part in [
                    suggestion,
                    &format!("source bytes {offset}..{}", offset + 1),
                ] {
                    assert!(diagnostic.contains(part), "{source}: {diagnostic}");
                }
            }
        }
    }
}

#[test]
fn set_operation_identity_survives_rebuilding_but_stale_bytecode_cannot_load() {
    use mech_engine::{ArtifactBuildError, ArtifactBytecodeError};

    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for (expr, item) in [
            ("set/proper-subset(A, B)", "proper-subset"),
            ("A ⊊ B", "proper-subset"),
            ("set/not-equals(A, B)", "not-equals"),
        ] {
            let source = format!("A := {{1, 2}}\nB := {{1, 2, 3}}\nanswer := {expr}\nanswer");
            let product = builder()
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt)
                .compile_source_artifact(&source)
                .unwrap();
            let current = format!("set/{item}");
            let old = item.replace('-', "_");
            let stale = mech_core::hash_str(&format!("set/{old}"));
            let artifact = product.artifact();
            let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
            let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
            for graph in [artifact, &decoded] {
                let ops = graph.operation_references();
                assert!(
                    ops.iter().any(|op| op.canonical_name() == current),
                    "{source}: {ops:?}"
                );
            }
            // Change only the historical name, then rebuild a valid envelope.
            // A checksum error would not exercise operation validation.
            let mut sections = mech_engine::encode_program_artifact_sections(artifact).unwrap();
            let mut ops: Vec<serde_json::Value> =
                serde_json::from_slice(&sections.operations).unwrap();
            let operation = ops
                .iter_mut()
                .find(|op| op["operation_name"] == item)
                .unwrap();
            operation["operation_name"] = old.into();
            sections.operations = serde_json::to_vec(&ops).unwrap();
            let invalid = mech_core::write_bytecode_with_artifact(
                &mech_core::BytecodeProgram {
                    register_count: 0,
                    constants: Vec::new(),
                    symbols: Default::default(),
                    mutable_symbols: Default::default(),
                    instructions: Vec::new(),
                    dictionary: Default::default(),
                    requirements: Vec::new(),
                },
                &sections,
            )
            .unwrap();
            match mech_engine::decode_program_artifact_bytecode_v1(&invalid) {
                Err(ArtifactBytecodeError::Artifact(
                    ArtifactBuildError::StaleOperationIdentity {
                        stale_id,
                        replacement,
                        ..
                    },
                )) => {
                    assert_eq!(stale_id, stale);
                    assert_eq!(replacement, current);
                }
                other => panic!("wrong decode result for {source}: {other:?}"),
            }
            let mut rt = builder().build().unwrap();
            let failure = rt.load_bytecode_program(&invalid, Retained).err().unwrap();
            let detail = format!("{failure:?}");
            assert!(
                detail.contains("StaleOperationIdentity") && detail.contains(&current),
                "{detail}"
            );
            rt.load_bytecode_program(&bytes, Retained).unwrap();
            assert_eq!(output(&rt), Data::Bool(true));
        }
    }
}
