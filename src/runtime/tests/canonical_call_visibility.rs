#![cfg(all(feature = "full_source", feature = "resident-routing-source"))]

use mech_core::{
    CanonicalNominalPath, FunctionCatalog, FunctionExposure, MechSourceCode, ReactiveInstanceId,
};
use mech_engine::resident::{ActivationFacts, activate};
use mech_engine::{CanonicalSourceFrontend, SourceSemanticError};
use mech_runtime::resolver::InMemorySourceResolver;
use mech_runtime::{
    ModuleBuildOptions, ResolvedSource, RuntimeBuilder, RuntimeValueSnapshot, SourceDocument,
    SourceKind, SourceRequest,
};
use mech_syntax::document::{ParseConfig, Revision};
use std::collections::BTreeSet;
use std::sync::Arc;

fn document(source: &str) -> SourceDocument {
    let document = SourceDocument::parse_resolved(
        "visibility.mec",
        Revision(0),
        source,
        ParseConfig::default(),
    )
    .unwrap();
    assert!(
        document.is_strictly_clean(),
        "{source}: {:?}",
        document.snapshot().diagnostics
    );
    document
}

#[test]
fn product_compiler_uses_the_retained_defining_origin_for_enums() {
    let source = "<event> := :idle | :busy\nvalue<event> := :idle\nvalue\n";
    let origin = CanonicalNominalPath::new(vec!["sample-package".to_owned()]).unwrap();
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .build_compiler()
        .unwrap();
    assert!(compiler.compile_document(&document(source)).is_err());
    let compiled = compiler
        .compile_document(&document(source).with_nominal_origin(origin))
        .expect("product compilation receives the defining package");
    assert!(!compiled.bytecode().is_empty());
}

#[test]
fn recursive_graph_imports_reject_distinct_sources_of_one_enum_path() {
    let source = "<event> := :idle | :busy\nvalue<event> := :idle\n<+ value\n";
    let origin = CanonicalNominalPath::new(vec!["shared".to_owned()]).unwrap();
    let dependency = |name: &str, owner: &str| {
        ResolvedSource::new(
            name,
            format!("memory:app/{name}"),
            MechSourceCode::String(source.to_owned()),
        )
        .with_kind(SourceKind::Mech)
        .retain_source_document(Revision(0), ParseConfig::default())
        .unwrap()
        .with_nominal_origin(origin.clone())
        .with_nominal_package_id(owner)
    };
    for second_owner in ["package-a", "package-b"] {
        let resolver = InMemorySourceResolver::new()
            .with_string(
                "app/main.mec",
                "+> ./a.mec\n+> ./b.mec\nvalue := 1\nvalue\n",
            )
            .with_source("app/a.mec", dependency("a.mec", "package-a"))
            .with_source("app/b.mec", dependency("b.mec", second_owner));
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .source_resolver(resolver)
            .build_compiler()
            .unwrap();
        let error = compiler
            .compile_canonical_root(SourceRequest::new("app/main.mec"))
            .expect_err("distinct source files cannot own one nominal enum path");
        assert!(format!("{error:?}").contains("ambiguous-nominal-declaration-v1"));
    }
}

#[test]
fn ordered_root_and_detached_dependency_share_nominal_collision_registry() {
    let enum_source = "<event> := :idle | :busy\nvalue<event> := :idle\n<+ value\nvalue\n";
    let origin = CanonicalNominalPath::new(vec!["shared".to_owned()]).unwrap();
    let retained = |name: &str, owner: &str| {
        ResolvedSource::new(
            name,
            format!("memory:app/{name}"),
            MechSourceCode::String(enum_source.to_owned()),
        )
        .with_kind(SourceKind::Mech)
        .retain_source_document(Revision(0), ParseConfig::default())
        .unwrap()
        .with_nominal_origin(origin.clone())
        .with_nominal_package_id(owner)
    };
    let resolver = InMemorySourceResolver::new()
        .with_source("app/first.mec", retained("first.mec", "package-a"))
        .with_string(
            "app/second.mec",
            "+> ./dep.mec\nresult := dep/value\nresult\n",
        )
        .with_source("app/dep.mec", retained("dep.mec", "package-b"));
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .source_resolver(resolver)
        .build_compiler()
        .unwrap();
    let error = compiler
        .compile_canonical_roots(
            &[
                SourceRequest::new("app/first.mec"),
                SourceRequest::new("app/second.mec"),
            ],
            ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
        )
        .expect_err("root and detached dependency cannot own one nominal path");
    assert!(format!("{error:?}").contains("ambiguous-nominal-declaration-v1"));
}

#[test]
fn non_nominal_dependency_keeps_text_only_freshness_with_package_metadata() {
    let dependency_source = "value := 1\n<+ value\nvalue\n";
    let dependency = ResolvedSource::new(
        "dep.mec",
        "memory:app/dep.mec",
        MechSourceCode::String(dependency_source.to_owned()),
    )
    .with_kind(SourceKind::Mech)
    .retain_source_document(Revision(0), ParseConfig::default())
    .unwrap()
    .with_nominal_origin(CanonicalNominalPath::new(vec!["package-a".to_owned()]).unwrap())
    .with_nominal_package_id("package-a");
    let resolver = InMemorySourceResolver::new()
        .with_string(
            "app/main.mec",
            "+> ./dep.mec\nresult := dep/value\nresult\n",
        )
        .with_source("app/dep.mec", dependency);
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .source_resolver(resolver)
        .build_compiler()
        .unwrap();
    let product = compiler
        .compile_canonical_root(SourceRequest::new("app/main.mec"))
        .unwrap();
    assert_eq!(
        product.source_dependencies().get("memory:app/dep.mec"),
        Some(&mech_core::hash_str(dependency_source)),
    );
}

#[test]
fn imported_enum_uses_its_contextual_schema_for_qualified_payload_patterns() {
    let dependency_source =
        "<event> := :data<f64> | :idle\nvalue<event> := :data(3.0)\n<+ value\nvalue\n";
    document(dependency_source);
    let dependency = ResolvedSource::new(
        "dep.mec",
        "memory:app/dep.mec",
        MechSourceCode::String(dependency_source.to_owned()),
    )
    .with_kind(SourceKind::Mech)
    .retain_source_document(Revision(0), ParseConfig::default())
    .unwrap()
    .with_nominal_origin(CanonicalNominalPath::new(vec!["sample-package".to_owned()]).unwrap())
    .with_nominal_package_id("sample-package");
    let root_source =
        "+> ./dep.mec\nresult := dep/value?\n  | :event/data(x) => x\n  | * => 0.\nresult\n";
    document(root_source);
    let resolver = InMemorySourceResolver::new()
        .with_string("app/main.mec", root_source)
        .with_source("app/dep.mec", dependency);
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .source_resolver(resolver)
        .build_compiler()
        .unwrap();
    let compiled = compiler
        .compile_canonical_root(SourceRequest::new("app/main.mec"))
        .expect("an imported enum's exact schema admits its qualified payload pattern");
    assert!(!compiled.bytecode().is_empty());
}

#[test]
fn imported_enum_checks_the_payload_before_binding_it_to_an_arm() {
    let catalog = mech_stdlib::source_catalog();
    let compile = |pattern: &str| {
        let dependency = ResolvedSource::new(
            "dep.mec",
            "memory:app/dep.mec",
            MechSourceCode::String(
                "<event> := :data<f64> | :idle\nvalue<event> := :data(3.0)\n<+ value\nvalue\n"
                    .to_owned(),
            ),
        )
        .with_kind(SourceKind::Mech)
        .retain_source_document(Revision(0), ParseConfig::default())
        .unwrap()
        .with_nominal_origin(CanonicalNominalPath::new(vec!["sample-package".to_owned()]).unwrap())
        .with_nominal_package_id("sample-package");
        let root = format!(
            "+> ./dep.mec\nresult := dep/value?\n  | {pattern}, x > 2.0 => x\n  | * => 0.\nresult\n"
        );
        let resolver = InMemorySourceResolver::new()
            .with_string("app/main.mec", &root)
            .with_source("app/dep.mec", dependency);
        RuntimeBuilder::new()
            .function_catalog(Arc::clone(&catalog))
            .source_resolver(resolver)
            .build_compiler()
            .unwrap()
            .compile_canonical_root(SourceRequest::new("app/main.mec"))
    };
    let compiled = compile(":event/data(x)").unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(compiled.bytecode()).unwrap();
    for artifact in [compiled.artifact(), &decoded] {
        let mut instance = activate(
            ReactiveInstanceId::new(0x805, 0),
            artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        instance.turn(&[]).unwrap();
        let result = RuntimeValueSnapshot::from_value(instance.copied_output(0).unwrap()).unwrap();
        assert_eq!(result.format_canonical_inline(), "3");
    }
    let error = compile(":event/idle(x)").expect_err("a payload-free variant cannot bind x");
    assert!(
        error.kind_message().contains("does not accept a payload"),
        "{error:?}"
    );
}

#[test]
fn imported_enum_rejects_a_misspelled_qualified_payload_pattern() {
    let dependency_source =
        "<event> := :data<f64> | :idle\nvalue<event> := :data(3.0)\n<+ value\nvalue\n";
    let dependency = ResolvedSource::new(
        "dep.mec",
        "memory:app/dep.mec",
        MechSourceCode::String(dependency_source.to_owned()),
    )
    .with_kind(SourceKind::Mech)
    .retain_source_document(Revision(0), ParseConfig::default())
    .unwrap()
    .with_nominal_origin(CanonicalNominalPath::new(vec!["sample-package".to_owned()]).unwrap())
    .with_nominal_package_id("sample-package");
    let root_source =
        "+> ./dep.mec\nresult := dep/value?\n  | :evnet/data(x) => x\n  | * => 0.\nresult\n";
    document(root_source);
    let resolver = InMemorySourceResolver::new()
        .with_string("app/main.mec", root_source)
        .with_source("app/dep.mec", dependency);
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .source_resolver(resolver)
        .build_compiler()
        .unwrap();
    let error = compiler
        .compile_canonical_root(SourceRequest::new("app/main.mec"))
        .expect_err("a typo cannot borrow the imported enum schema");
    assert!(format!("{error:?}").contains("unknown enum qualifier"));
}

fn rejected(source: &str, catalog: Arc<FunctionCatalog>) -> SourceSemanticError {
    let document = document(source);
    CanonicalSourceFrontend
        .compile_document_with_catalog(&document.document(), catalog)
        .err()
        .unwrap_or_else(|| panic!("unexpectedly admitted: {source}"))
}

#[test]
fn configured_catalog_census_rejects_unbound_names_before_arguments() {
    let catalog = mech_stdlib::source_catalog();
    let names = catalog
        .all_exports()
        .map(|export| export.canonical_name.clone())
        .collect::<BTreeSet<_>>();
    // Keep the historical census independently visible, and account for each
    // deliberate math, text/number, map, collection, reduction and word addition by exact name.
    let mut additions = BTreeSet::from([
        "math/exp",
        "number/parse-u64",
        "number/format",
        "number/format-radix",
        "sequence/length",
        "map/histogram",
        "map/new",
        "map/insert",
        "map/contains-key",
        "map/keys",
        "map/values",
        "sequence/sort-indices",
        "table/sort-indices",
        "text/lines",
        "text/join",
        "text/split",
        "text/split-once",
        "text/replace",
        "text/byte-length",
        "stats/sum",
        "bits/and",
        "bits/or",
        "bits/xor",
        "bits/not",
        "bits/shift-left-wrap",
        "bits/shift-right-wrap",
        "bits/leading-zeros",
        "bits/trailing-zeros",
        "bits/count-ones",
        "bits/wrapping-add",
        "bits/wrapping-sub",
        "bits/wrapping-mul",
    ]);
    // A native host can enable sequence_buffers on the shared engine.
    // Require its whole family to agree with the independent runtime catalog
    // and check every module-only export with the unbound calls below.
    let buffers = [
        "sequence/with-capacity",
        "sequence/reserve",
        "sequence/append",
        "sequence/append-le-bytes",
        "sequence/append-sublist",
        "sequence/clear",
    ];
    let runtime = mech_stdlib::runtime_catalog();
    let has_factory = |name: &str| {
        runtime
            .runtime_entry(mech_core::RuntimeFunctionId::from_name(name))
            .is_some()
    };
    let enabled = has_factory(buffers[0]);
    for name in buffers {
        assert_eq!(has_factory(name), enabled, "{name} runtime factory");
        assert_eq!(names.contains(name), enabled, "{name} source export");
        let operation = mech_core::OperationId::from_name(name);
        assert_eq!(catalog.specializer(operation).is_some(), enabled, "{name}");
        if enabled {
            let (module, item) = name.split_once('/').unwrap();
            let export = catalog.module_export(module, item).unwrap();
            assert_eq!(export.operation, operation);
            assert_eq!(export.exposure, FunctionExposure::ModuleOnly);
            assert_eq!(catalog.exports_for_operation(operation).len(), 1);
            assert!(additions.insert(name));
        }
    }
    assert!(additions.iter().all(|name| names.contains(*name)));
    assert_eq!(
        names
            .iter()
            .filter(|name| !additions.contains(name.as_str()))
            .count(),
        120,
        "review any change to the retained catalog census"
    );
    assert_eq!(
        names.len(),
        120 + additions.len(),
        "review every catalog addition by name"
    );
    let mut checked = 0;
    for name in names {
        if catalog.all_exports().any(|export| {
            export.canonical_name == name && export.exposure == FunctionExposure::Prelude
        }) {
            continue;
        }
        // Underscores are not source identifier characters; these names cannot
        // reach semantic lookup. Every lexically callable name must fail there.
        if name.contains('_') {
            continue;
        }
        let source = format!("{name}(unbound-argument)\n");
        let error = rejected(&source, Arc::clone(&catalog));
        assert_eq!(
            error.code, "source-semantics/unknown-function",
            "{name}: {error}"
        );
        assert_eq!(
            &source[error.anchor.range.start.0 as usize..error.anchor.range.end.0 as usize],
            name
        );
        checked += 1;
    }
    assert!(
        checked >= 50,
        "the census must exercise module-only and internal names"
    );
}

#[test]
fn internal_names_cannot_be_imported_or_aliased() {
    let catalog = mech_stdlib::source_catalog();
    let names = catalog
        .all_exports()
        .filter(|export| export.exposure == FunctionExposure::Internal)
        .map(|export| export.canonical_name.clone())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        names.len(),
        18,
        "review changes to the internal operation census"
    );
    for name in names {
        if name.contains('_') {
            continue;
        }
        // An operation can have an explicitly callable module export as well
        // (string/concat). Only the module export may install that binding.
        let (module, item) = name.rsplit_once('/').unwrap();
        if catalog.module_export(module, item).is_some() {
            continue;
        }
        for source in [
            format!("+> hidden := {name}\nhidden(1)\n"),
            format!("+> {name}\n1\n"),
        ] {
            assert_eq!(
                rejected(&source, Arc::clone(&catalog)).code,
                "source-semantics/unknown-function-import",
                "{source}"
            );
        }
    }
}

#[test]
fn configured_empty_catalog_does_not_recover_global_named_declarations() {
    for source in ["math/add(unknown, 1)\n", "compare/eq(1,1)\n"] {
        assert_eq!(
            rejected(source, Arc::new(FunctionCatalog::empty())).code,
            "source-semantics/unknown-function"
        );
    }
}

#[test]
fn only_a_visible_prelude_name_can_be_shadowed_by_a_qualified_function() {
    let catalog = mech_stdlib::source_catalog();
    // An ordinary local with the same leaf remains a separate declaration.
    let source =
        "add(x<u64>) => <u64> := 4u64.\nmath/add(x<*T>) => <T> := x.\nmath/add(9u64) + add(2u64)\n";
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(Arc::clone(&catalog))
        .build_compiler()
        .unwrap();
    let product = compiler.compile_document(&document(source)).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
    let mut instance = activate(
        ReactiveInstanceId::new(0x804, 0),
        &decoded,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    instance.turn(&[]).unwrap();
    let actual = RuntimeValueSnapshot::from_value(instance.copied_output(0).unwrap()).unwrap();
    assert_eq!(actual.format_canonical_inline(), "13");

    for (name, distribution) in [
        ("other/add", Arc::clone(&catalog)),
        ("math/cos", catalog),
        ("math/add", Arc::new(FunctionCatalog::empty())),
    ] {
        let source = format!("{name}(x<u64>) => <u64> := x.\n{name}(9u64)\n");
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(distribution)
            .build_compiler()
            .unwrap();
        let error = compiler
            .compile_document(&document(&source))
            .expect_err("an unbound prefix cannot grant a local declaration");
        assert!(
            error.kind_message().contains("cannot contain /"),
            "{error:?}"
        );
    }
}

#[test]
fn imports_bind_only_the_requested_visible_names() {
    let catalog = mech_stdlib::source_catalog();
    for source in [
        "+> math\ncos(0f32)\n",
        "+> math/cos\nmath/cos(0f32)\n",
        "+> wave := math/cos\ncos(0f32)\n",
        "+> math/{sin}\ncos(0f32)\n",
        "+> math/*\nmath/cos(0f32)\n",
    ] {
        assert_eq!(
            rejected(source, Arc::clone(&catalog)).code,
            "source-semantics/unknown-function",
            "{source}"
        );
    }
}

#[test]
fn visible_calls_and_operators_preserve_source_and_bytecode_results() {
    let catalog = mech_stdlib::source_catalog();
    for (source, expected) in [
        ("+> math\nmath/cos(0f32)\n", "1"),
        ("+> math/*\ncos(0f32)\n", "1"),
        ("+> math/cos\ncos(0f32)\n", "1"),
        ("+> math/{sin, cos}\ncos(0f32)\n", "1"),
        ("+> wave := math/cos\nwave(0f32)\n", "1"),
        (
            "Import Report\n=============\nsection: Examples\n+> math/*\n=============\ncos(0f32)\n",
            "1",
        ),
        (
            "Import Report\n=============\n+> wave := math/cos\nsection: Examples\n=============\nwave(0f32)\n",
            "1",
        ),
        ("+> string\nstring/concat(\"a\",\"b\") == \"ab\"\n", "true"),
        ("compare/eq(1,1)\n", "true"),
        (
            "math/add(x<f64>, y<f64>) = out<f64> := out := 99.\nmath/add(1,2) + (1+2)\n",
            "102",
        ),
        ("1 > 0\n", "true"),
        ("xs := [1 2]\nxs[2]\n", "2"),
        ("r := 1..=3\nr[3]\n", "3"),
        (
            "at(xs<[u64]>, n<u64>) => out<u64> :=\n  out := (n == 1)? | true => xs[n] | false => at(xs, n - 1).\nvalues := [7u64 11u64]\nresult := [at(values, n) | n <- [1u64 2u64]]\nresult[2]\n",
            "7",
        ),
    ] {
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(Arc::clone(&catalog))
            .build_compiler()
            .unwrap();
        let product = compiler
            .compile_document(&document(source))
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
        for artifact in [product.artifact(), &decoded] {
            let mut instance = activate(
                ReactiveInstanceId::new(0x801, 0),
                artifact,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            for _ in 0..2 {
                instance.turn(&[]).unwrap();
                let actual = RuntimeValueSnapshot::from_value(instance.copied_output(0).unwrap())
                    .unwrap()
                    .format_canonical_inline();
                assert_eq!(actual, expected, "{source}");
            }
        }
    }
}

#[test]
fn ordered_roots_do_not_share_callable_imports() {
    use mech_engine::CanonicalOrderedDocument;
    use std::collections::BTreeMap;
    let root = |identity, source: &str| CanonicalOrderedDocument {
        identity,
        publish_result: true,
        document: document(source).document(),
        nominal_origin: None,
        nominal_package_id: None,
        input_schemas: BTreeMap::new(),
        resource_writes: BTreeMap::new(),
        imports: BTreeMap::new(),
        resolved_modules: BTreeSet::new(),
    };
    let catalog = mech_stdlib::source_catalog();
    let error = CanonicalSourceFrontend
        .compile_ordered_documents_with_catalog(
            &[
                root(0, "+> wave := math/cos\nwave(0f32)\n"),
                root(1, "wave(0f32)\n"),
            ],
            Arc::clone(&catalog),
        )
        .err()
        .expect("imports belong to their retained root");
    assert_eq!(error.code, "source-semantics/unknown-function");
    CanonicalSourceFrontend
        .compile_ordered_documents_with_catalog(
            &[
                root(0, "+> wave := math/cos\nwave(0f32)\n"),
                root(1, "+> wave := math/sin\nwave(0f32)\n"),
            ],
            catalog,
        )
        .expect("independent roots may reuse an import alias");
}

#[test]
fn ordered_roots_reject_fsm_dependency_provenance_changes_at_one_uri() {
    #[derive(Debug)]
    struct ChangingResolver {
        roots: InMemorySourceResolver,
        calls: std::sync::atomic::AtomicUsize,
        change_origin: bool,
        change_package: bool,
    }
    impl mech_runtime::SourceResolver for ChangingResolver {
        fn resolve(&self, request: &SourceRequest) -> mech_core::MResult<Option<ResolvedSource>> {
            if request.specifier != "./dep.mec" {
                return self.roots.resolve(request);
            }
            let second = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst) > 0;
            let origin = if second && self.change_origin {
                "owner-b"
            } else {
                "owner-a"
            };
            let package = if second && self.change_package {
                "package-b"
            } else {
                "package-a"
            };
            Ok(Some(ResolvedSource::new("dep.mec", "memory:app/dep.mec", MechSourceCode::String(
                "#Drive() => <f64>\n  | :Done.\n#Drive() -> :Done\n  :Done => 1.0.\nvalue := 1\n<+ value\nvalue\n".to_owned(),
            )).with_kind(SourceKind::Mech)
                .retain_source_document(Revision(0), ParseConfig::default())?
                .with_nominal_origin(CanonicalNominalPath::new([origin.to_owned()])?)
                .with_nominal_package_id(package)))
        }
    }
    for (change_origin, change_package) in [(false, false), (true, false), (false, true)] {
        let resolver = ChangingResolver {
            roots: InMemorySourceResolver::new()
                .with_string(
                    "app/first.mec",
                    "+> ./dep.mec\nfirst-result := dep/value\nfirst-result\n",
                )
                .with_string(
                    "app/second.mec",
                    "+> ./dep.mec\nsecond-result := dep/value + 1\nsecond-result\n",
                ),
            calls: std::sync::atomic::AtomicUsize::new(0),
            change_origin,
            change_package,
        };
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .source_resolver(resolver)
            .build_compiler()
            .unwrap();
        let result = compiler.compile_canonical_roots(
            &[
                SourceRequest::new("app/first.mec"),
                SourceRequest::new("app/second.mec"),
            ],
            ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
        );
        if change_origin || change_package {
            assert!(
                result
                    .unwrap_err()
                    .kind_message()
                    .contains("changed during compilation")
            );
        } else {
            assert_eq!(result.unwrap().source_dependencies().len(), 1);
        }
    }
}

#[test]
fn source_module_functions_use_their_defining_scope() {
    let catalog = mech_stdlib::source_catalog();
    for (import, call) in [
        ("+> ./arith.mec", "arith/double(5)"),
        ("+> ./arith.mec/double", "double(5)"),
        ("+> ./arith.mec/*", "double(5)"),
    ] {
        let program = format!("{import}\nscale := 100u64\nhelper(x<u64>) => y<u64> := y := x + 100.\n{call}\n");
        let resolver = InMemorySourceResolver::new()
            .with_string("app/main.mec", &program)
            .with_string(
                "app/arith.mec",
                "+> ./step.mec\nscale := 2u64\nhelper(x<u64>) => y<u64> := y := step/increment(x) - 1.\ndouble(x<u64>) => y<u64> := y := helper(x) * scale.\n<+ double\n",
            )
            .with_string(
                "app/step.mec",
                "increment(x<u64>) => y<u64> := y := x + 1.\n<+ increment\n",
            );
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(Arc::clone(&catalog))
            .source_resolver(resolver)
            .build_compiler()
            .unwrap();
        let request = SourceRequest::new("app/main.mec");
        let rooted = compiler.compile_canonical_root(request.clone()).unwrap();
        let ordered = compiler.compile_canonical_roots(
            &[request],
            ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
        ).unwrap();
        for product in [rooted, ordered] {
            let mut instance = activate(
                ReactiveInstanceId::new(0x801, 0),
                product.artifact(),
                &catalog,
                &ActivationFacts::default(),
            ).unwrap();
            instance.turn(&[]).unwrap();
            let result = RuntimeValueSnapshot::from_value(instance.copied_output(0).unwrap()).unwrap();
            assert_eq!(result.format_canonical_inline(), "10", "{import}");
        }
    }
}

#[test]
fn standard_graph_search_uses_unique_neighbors_and_reachable_distances() {
    let source = r#"+> graph
g := graph/undirected([(0u64, 80u64) (80u64, 0u64) (80u64, 4294967296u64) (0u64, 4294967296u64) (66u64, 66u64)])
adjacent := graph/neighbors(g, 80)
depths := graph/distances(g, 0, {0u64, 66u64, 80u64, 4294967296u64})
outer := graph/farthest(g, {0u64, 80u64})
expected-adjacent := {0u64, 4294967296u64}
expected-depths := {(0u64, 0u64), (80u64, 1u64), (4294967296u64, 1u64)}
expected-outer := {4294967296u64}
neighbors-match := (adjacent ⊆ expected-adjacent) ∧ (expected-adjacent ⊆ adjacent)
distances-match := (depths ⊆ expected-depths) ∧ (expected-depths ⊆ depths)
outer-match := (outer ⊆ expected-outer) ∧ (expected-outer ⊆ outer)
neighbors-match ∧ distances-match ∧ outer-match
"#;
    assert_standard_module_true(source);
}

#[test]
fn resident_weighted_search_preserves_imported_row_widths() {
    assert_standard_module_true(r#"+> graph/{search/a-star, search/node, search/edges}
routes := [(1u64,2u64,12u64) (1u64,3u64,2u64) (3u64,2u64,3u64) (2u64,4u64,5u64)]
key(n<u64>) => <node> := [8u64 n].
neighbors(p<node>) => <edges> := {(w,key(b)) | (a,b,w) <- routes, a == p[2]}.
estimate(p<node>) => <u64> := (p[2] == 4)? | true => 0u64 | * => 2u64.
(found,cost) := a-star(key(1),key(4),neighbors,estimate)
seen<{node}> := {key(1)}
also := seen ∪ {key(4)}
found ∧ cost == 10 ∧ key(4) ∈ also ∧ key(2) ∉ also
"#);
}

fn assert_standard_module_true(source: &str) {
    let (import, body) = source.split_once('\n').unwrap();
    let tagged = format!("{import}\ntag<m> := 1\n{body}");
    for text in [source, tagged.as_str()] {
        run_standard_module(text);
    }
}

fn run_standard_module(source: &str) {
    let mut resolver = InMemorySourceResolver::new().with_string("main.mec", source);
    for (name, code) in mech_stdlib::SOURCE_MODULES {
        resolver = resolver.with_string(*name, *code);
    }
    let mut runtime = RuntimeBuilder::new()
        .config(mech_runtime::RuntimeConfig {
            limits: mech_runtime::RuntimeLimits::trusted(),
            ..Default::default()
        })
        .function_catalog(mech_stdlib::execution_source_catalog())
        .source_resolver(resolver)
        .build()
        .unwrap();
    let outcome = runtime
        .load_root_program(
            SourceRequest::new("main.mec"),
            ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
            mech_runtime::ResidentDurabilityPolicy::Volatile,
        )
        .unwrap();
    assert_eq!(outcome.initial_value.format_canonical_inline(), "true");
}

#[test]
fn source_aliases_link_without_a_runtime_value() {
    let catalog = mech_stdlib::source_catalog();
    let compiler = |main: &str| {
        let resolver = InMemorySourceResolver::new()
            .with_string("app/main.mec", main)
            .with_string(
                "app/kinds.mec",
                "<word> := <u64>\n<row> := <[word]:1,_>\n<+ row\n",
            );
        RuntimeBuilder::new()
            .function_catalog(Arc::clone(&catalog))
            .source_resolver(resolver)
            .build_compiler()
            .unwrap()
    };
    for (import, kind) in [
        ("+> ./kinds.mec", "kinds/row"),
        ("+> ./kinds.mec/row", "row"),
        ("+> ./kinds.mec/*", "row"),
    ] {
        let main = format!(
            "{import}\n<local> := <{kind}>\nx<local> := [2u64 3u64]\ny<{kind}> := [7u64]\nx[2] + y[1]\n"
        );
        let mut compiler = compiler(&main);
        let request = SourceRequest::new("app/main.mec");
        let rooted = compiler.compile_canonical_root(request.clone()).unwrap();
        let ordered = compiler
            .compile_canonical_roots(
                &[request],
                ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
            )
            .unwrap();
        for product in [rooted, ordered] {
            let mut instance = activate(
                ReactiveInstanceId::new(0x802, 0),
                product.artifact(),
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            instance.turn(&[]).unwrap();
            let result = RuntimeValueSnapshot::from_value(instance.copied_output(0).unwrap()).unwrap();
            assert_eq!(result.format_canonical_inline(), "10", "{import}");
        }
    }
    for (main, code) in [
        ("+> ./kinds.mec/*\nx<word> := 1u64\nx\n", "unsupported-kind-annotation"),
        ("+> ./kinds.mec/*\n<row> := <bool>\ntrue\n", "duplicate-kind-declaration"),
    ] {
        let error = compiler(main)
            .compile_canonical_root(SourceRequest::new("app/main.mec"))
            .expect_err("private and conflicting aliases must not become visible");
        assert!(error.kind_message().contains(code), "{error:?}");
    }
}

#[test]
fn scalar_functions_broadcast_one_matrix_and_capture_other_arguments() {
    let catalog = mech_stdlib::source_catalog();
    for (expression, expected) in [
        ("combine(xs, 3u64)[2,1]", "33"),
        ("combine(2u64, xs)[1,2]", "22"),
        ("combine(b: xs, a: 7u64)[2,2]", "74"),
        ("combine(7u64, 3u64)", "73"),
    ] {
        let source = format!(
            "combine(a<u64>, b<u64>) => <u64> := 10 * a + b.\nxs := [1u64 2u64; 3u64 4u64]\n{expression}\n"
        );
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(Arc::clone(&catalog))
            .build_compiler()
            .unwrap();
        let product = compiler.compile_document(&document(&source)).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
        for artifact in [product.artifact(), &decoded] {
            let mut instance = activate(
                ReactiveInstanceId::new(0x803, 0),
                artifact,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            instance.turn(&[]).unwrap();
            let result = RuntimeValueSnapshot::from_value(instance.copied_output(0).unwrap()).unwrap();
            assert_eq!(result.format_canonical_inline(), expected, "{expression}");
        }
    }
    // Two matrix arguments require explicit pairing.
    let error = rejected(
        "combine(a<u64>, b<u64>) => <u64> := a + b.\ncombine([1u64 2u64], [3u64 4u64])\n",
        catalog,
    );
    assert_eq!(error.code, "source-semantics/incompatible-function-argument");
}
