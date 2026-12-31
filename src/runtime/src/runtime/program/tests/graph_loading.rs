use crate::MechRuntime;
use crate::{
    BasicCapability, BasicConstraints, CapabilityId, InMemorySourceResolver,
    ResidentDurabilityPolicy::Volatile, RuntimeBuilder, RuntimeResourceProvider,
    RuntimeResourceReadRequest,
};
use mech_core::MResult;
use mech_core::{OperationContractDeclaration, ValueCell, ValueData};
use mech_engine::draft16::Optimizations;
use std::sync::{
    Arc,
    atomic::{AtomicU64, AtomicUsize, Ordering::SeqCst},
};

fn value(runtime: &MechRuntime, name: &str) -> f64 {
    let snapshot = runtime.root_symbol_value(name).unwrap();
    let ValueData::F64(x) = snapshot.value().data() else {
        panic!("expected f64")
    };
    x.to_f64()
}

#[test]
fn declared_document_inputs_keep_live_and_specialized_matrix_axes() {
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .build_compiler()
        .unwrap();
    for prefix in ["", "tag<m> := 1\n"] {
        for (body, open) in [
            ("x := signal<[bool]>\nx", true),
            ("x := signal<[bool]>\nsignal<[bool]:1,3>", false),
            ("x := signal<[bool]:1,3>\nsignal<[bool]>", false),
        ] {
            let document = super::canonical_planning_test_document(&format!("{prefix}{body}"));
            let product = compiler
                .compile_document(&document)
                .unwrap_or_else(|error| panic!("{body}: {error:?}"));
            let decoded =
                mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
            for artifact in [product.artifact(), &decoded] {
                assert_eq!(artifact.inputs().len(), 1);
                let port = &artifact.inputs()[0];
                assert_eq!(port.name, mech_engine::encode_source_input_name("signal"));
                let schema = artifact.schemas().get(port.schema).unwrap();
                let mech_core::SchemaBody::Matrix { dimensions, .. } = schema.body() else {
                    panic!("expected a matrix for {body}");
                };
                assert_eq!(!schema.dimension_parameters().is_empty(), open);
                if !open {
                    assert_eq!(
                        dimensions.as_ref(),
                        &[
                            mech_core::DimensionExpr::Constant(1),
                            mech_core::DimensionExpr::Constant(3)
                        ]
                    );
                }
            }
        }
        for body in [
            "x := signal<[bool]:1,3>\nsignal<[bool]:3,1>",
            "x := signal<[bool]>\nsignal<[f64]:1,3>",
            "<ticket!> ::= <u64>\nvalue := signal<ticket>\nvalue",
        ] {
            let document = super::canonical_planning_test_document(&format!("{prefix}{body}"));
            assert!(
                compiler.compile_document(&document).is_err(),
                "{prefix}{body}"
            );
        }
    }
    // With no supplied value, annotation or inferred kind the checked
    // frontend cannot manufacture a live port for a bare name.
    let untyped = super::canonical_planning_test_document("tag<m> := 1\nvalue := unknown\nvalue");
    assert!(compiler.compile_document(&untyped).is_err());
}

#[test]
fn graph_loaders_share_diagnostics_and_rounded_outputs() {
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let mut runtime = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .build()
            .unwrap();
        runtime.set_graph_optimizations(options);
        for source in [
            "ab_cd := 1",
            "x := 1.0 / 0.0",
            "wide<u64> := 5\ny := wide + 1.0<f64>",
            "<bad> := <no-writes(string)>",
        ] {
            assert!(
                runtime.load_source_program(source, Volatile).is_err(),
                "{source}"
            );
            assert!(runtime.program_execution_info().program_revision.is_none());
        }
        let source = "a<m_f64> := 0.5\nb<ft_f64> := 1\ny<cm_f64> := a + b";
        let outcome = runtime.load_source_program(source, Volatile).unwrap();
        assert!(outcome.info.program_revision.is_some());
        assert_eq!(value(&runtime, "result").to_bits(), 0x40541eb851eb851f);
        assert_eq!(
            runtime.program_output_value().unwrap(),
            Some(outcome.initial_value)
        );
        assert!(runtime.load_source_program(source, Volatile).is_err());
        runtime.unload_active_program().unwrap();
        assert!(runtime.program_execution_info().program_revision.is_none());
    }
}

#[test]
fn independent_modules_go_through_the_runtime_resolver_and_checked_interface() {
    let relay = include_str!("../../../../../../examples/draft16/relay.mec");
    let mut runtime = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .source_resolver(InMemorySourceResolver::new().with_string("./relay.mec", relay))
        .build()
        .unwrap();
    let header = "+> relay/{<writer>, <limited>, <quiet>, log}\n";
    let error = runtime
        .load_source_program(&format!("{header}bad<quiet> := log"), Volatile)
        .unwrap_err();
    assert!(format!("{error:?}").contains("limit"), "{error:?}");
    assert!(runtime.program_execution_info().program_revision.is_none());
}

#[derive(Debug, Clone, Default)]
struct Sensor {
    planned: Arc<AtomicUsize>,
    reads: Arc<AtomicUsize>,
    bits: Arc<AtomicU64>,
}
impl RuntimeResourceProvider for Sensor {
    fn scheme(&self) -> &str {
        "test"
    }
    fn base_uris(&self) -> Vec<String> {
        vec!["test://a/frame".into()]
    }
    fn semantic_read_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(crate::resource_observation_contract())
    }
    fn plan_read(&self, _: RuntimeResourceReadRequest) -> MResult<mech_core::Value> {
        self.planned.fetch_add(1, SeqCst);
        ValueCell::from_exact(1.0f64)?.snapshot()
    }
    fn read(&self, _: RuntimeResourceReadRequest) -> MResult<mech_core::Value> {
        self.reads.fetch_add(1, SeqCst);
        ValueCell::from_exact(f64::from_bits(self.bits.load(SeqCst)))?.snapshot()
    }
}

fn deliver(runtime: &mut MechRuntime, sensor: &Sensor, sample: f64) -> MResult<()> {
    assert!(submit_sample(runtime, sensor, sample)?);
    Ok(())
}

fn sample_then_step(runtime: &mut MechRuntime, sensor: &Sensor, sample: f64) -> MResult<()> {
    assert!(!submit_sample(runtime, sensor, sample)?);
    runtime.step_active_program()
}

fn submit_sample(runtime: &mut MechRuntime, sensor: &Sensor, sample: f64) -> MResult<bool> {
    use crate::{
        RuntimeHostInput, RuntimeHostInputSource, RuntimeHostInputUpdate, RuntimeHostInputValue,
    };
    let source = RuntimeHostInputSource::new("test://a/frame", "n")?;
    runtime.authorize_resident_input(&source)?;
    sensor.bits.store(sample.to_bits(), SeqCst);
    let value = sensor.read(RuntimeResourceReadRequest {
        base_uri: "test://a/frame".into(),
        path: "n".into(),
        context_name: "src".into(),
    })?;
    runtime
        .ingress()
        .submit(RuntimeHostInput::new(vec![RuntimeHostInputUpdate {
            source,
            value: RuntimeHostInputValue::from_numeric_value(&value)?,
        }])?)?;
    let turns = runtime.drain_host_inputs(1)?;
    assert_eq!(turns.len(), 1);
    Ok(turns[0].resident_turn.is_some())
}

fn sensor_runtime(uses: Option<u64>) -> (MechRuntime, Sensor) {
    let mut runtime = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .input_driver(super::ResidentTestInputDriver)
        .build()
        .unwrap();
    let sensor = Sensor::default();
    runtime
        .register_resource_provider(Box::new(sensor.clone()))
        .unwrap();
    let subject = runtime.runtime_context().unwrap().subject;
    let capability =
        BasicCapability::from_keys(CapabilityId(410), subject, "test://a/frame/n", ["read"])
            .with_constraints(BasicConstraints {
                max_uses: uses,
                ..Default::default()
            });
    runtime.grant_capability(Arc::new(capability)).unwrap();
    (runtime, sensor)
}

fn station_builder(sensor: &Sensor) -> RuntimeBuilder {
    use mech_core::{ModuleManifestConfig, ModuleManifestExportConfig, ModuleManifestExportKind};
    let exported = |name: &str, uri: &str, operation: &str| ModuleManifestExportConfig {
        name: name.into(),
        kind: ModuleManifestExportKind::Context,
        base_uri: uri.into(),
        operations: vec![operation.into()],
    };
    RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .module_manifest(ModuleManifestConfig {
            name: "station".into(),
            exports: vec![
                exported("clock", "test://a/frame", "read"),
                exported("output", "scene://orbit/frame", "write"),
            ],
        })
        .unwrap()
        .resource_provider(Box::new(sensor.clone()))
        .resource_provider(Box::new(super::ProductSceneProvider {
            trace: Default::default(),
            contract: super::ProductSceneContract::AtMostOnce,
            prepare_delay: std::time::Duration::ZERO,
        }))
}

#[test]
fn imported_contexts_plan_only_used_paths_and_preserve_exported_operations() {
    use mech_core::{ApplicationRequirement, ResourceIntent};
    let sensor = Sensor::default();
    let mut compiler = station_builder(&sensor).build_compiler().unwrap();
    let header = "+> @src := station/clock\n+> @out := station/output\n";
    let source = |body: &str| format!("{header}{body}\n");
    compiler
        .compile_source(&source("answer := 1.0\nanswer"))
        .unwrap();
    for denied in [
        "@src/n <- 1.0",
        "invalid := @out/points",
        "value := @src/n\n@src/n <- value",
    ] {
        assert!(
            compiler.compile_source(&source(denied)).is_err(),
            "{denied}"
        );
    }
    assert_eq!(sensor.planned.load(SeqCst), 0);
    let product = compiler
        .compile_source(&source(
            "@view := @src{:read(n), :read(spare)}\nvalue := @view/n\nanswer := value + value\n@out/points <- [value answer]\nanswer",
        ))
        .unwrap();
    assert_eq!(sensor.planned.load(SeqCst), 1);
    assert_eq!(sensor.reads.load(SeqCst), 0);
    let decoded = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
    assert_eq!(decoded.requirements(), product.artifact().requirements());
    for (uri, path, operation, intent) in [
        ("test://a/frame", "n", "read", ResourceIntent::Read),
        (
            "scene://orbit/frame",
            "points",
            "write",
            ResourceIntent::Send,
        ),
    ] {
        assert!(decoded.requirements().iter().any(|(_, req)| matches!(req,
            ApplicationRequirement::Resource(r) if r.base_uri == uri && r.context_name == "frame"
                && r.path == path && r.operation == operation && r.intent == intent
        )));
    }
}

#[test]
fn linked_manifest_imports_check_all_grants_before_planning_the_used_path() {
    use crate::SourceRequest;
    use mech_core::{ApplicationRequirement, ResourceDelivery, ResourceIntent};

    let sensor = Sensor::default();
    let compile = |extra: &str| {
        // Only the value-producing dependency owns a live sample.
        // Its unused path must not be planned or retained.
        let resolver = InMemorySourceResolver::new()
            .with_string(
                "data.mec",
                "+> @src := station/clock\n@view := @src{:read(n), :read(spare)}\nreading := @view/n\n<+ reading",
            )
            .with_string("mathops.mec", "twice(x<f64>) => <f64> := x + x.\n<+ twice")
            .with_string("main.mec", format!(
                "+> ./data.mec\n+> ./mathops.mec\n{extra}answer := mathops/twice(data/reading)\nanswer"
            ));
        station_builder(&sensor)
            .source_resolver(resolver)
            .build_compiler()
            .unwrap()
            .compile_canonical_root(SourceRequest::new("main.mec"))
    };
    for (extra, denied) in [
        (
            "+> @src := station/clock\n@src/n <- 1.0\n",
            "does not permit :write at n",
        ),
        (
            "+> @out := station/output\nbad := @out/points\n",
            "does not permit :read at points",
        ),
    ] {
        let error = compile(extra).unwrap_err();
        assert!(error.display_message().contains(denied), "{error:?}");
        assert_eq!(sensor.planned.load(SeqCst), 0);
        assert_eq!(sensor.reads.load(SeqCst), 0);
    }
    let product = compile("").unwrap();
    assert_eq!(sensor.planned.load(SeqCst), 1);
    assert_eq!(sensor.reads.load(SeqCst), 0);
    let decoded = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
    assert_eq!(decoded.requirements(), product.artifact().requirements());
    assert_eq!(decoded.requirements().len(), 1);
    assert!(decoded.requirements().iter().any(|(_, req)| matches!(req,
        ApplicationRequirement::Resource(r) if r.base_uri == "test://a/frame"
            && r.context_name == "frame" && r.path == "n" && r.operation == "read"
            && r.intent == ResourceIntent::Read && r.delivery == ResourceDelivery::Live
    )));
    let (mut runtime, live) = sensor_runtime(None);
    runtime
        .load_bytecode_program(product.bytecode(), Volatile)
        .unwrap();
    for sample in [21.0, 4.0] {
        deliver(&mut runtime, &live, sample).unwrap();
        let result = runtime
            .output_value(mech_core::OutputId::new(0))
            .unwrap()
            .unwrap();
        assert_eq!(super::canonical_f64(result.value()), 2.0 * sample);
    }
}

#[test]
fn interactive_write_preflight_reuses_the_observation_plan() {
    use crate::{SourceRequest, SourceResolver};
    let source = "@src := test://a/frame{:read(n)}\n\
                  @scene := scene://orbit/frame{:write(points)}\n\
                  value := @src/n\n@scene/points <- [value; value]\nvalue\n";
    let sensor = Sensor::default();
    let resolver = InMemorySourceResolver::new().with_string("main.mec", source);
    let root = resolver
        .resolve(&SourceRequest::new("main.mec"))
        .unwrap()
        .unwrap();
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .source_resolver(resolver)
        .resource_provider(Box::new(sensor.clone()))
        .resource_provider(Box::new(super::ProductSceneProvider {
            trace: Default::default(),
            contract: super::ProductSceneContract::AtMostOnce,
            prepare_delay: std::time::Duration::ZERO,
        }))
        .build_compiler()
        .unwrap();
    let document = super::canonical_planning_test_document(source);
    compiler
        .plan_interactive_document(&document, &Default::default())
        .unwrap();
    assert_eq!(sensor.planned.swap(0, SeqCst), 1, "inline");
    compiler
        .plan_canonical_interactive_resolved_root(root)
        .unwrap();
    assert_eq!(sensor.planned.load(SeqCst), 1, "rooted");
    assert_eq!(sensor.reads.load(SeqCst), 0);
}

#[test]
fn ordered_roots_cannot_silently_detach_a_dependency_turn() {
    use crate::{ModuleBuildOptions, SourceRequest};
    for declaration in [
        "~> tick { idle := 1.0 }",
        "@src := test://a/frame{:read(n<f64>)}",
        "@src := test://a/frame{:read(n)}\nsample := @src/n",
    ] {
        let sensor = Sensor::default();
        let resolver = InMemorySourceResolver::new()
            .with_string(
                "first.mec",
                "@early := test://a/frame{:read(n)}\nfirst := @early/n\nseed<m> := 2",
            )
            .with_string("second.mec", "+> steps/{next}\nanswer := next(seed)")
            .with_string(
                "steps",
                format!("{declaration}\nnext(d<m>) => <m> := d.\n<+ next"),
            );
        let error = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .source_resolver(resolver)
            .resource_provider(Box::new(sensor.clone()))
            .build_compiler()
            .unwrap()
            .compile_canonical_roots(
                &["first.mec", "second.mec"].map(SourceRequest::new),
                ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
            )
            .unwrap_err();
        assert!(
            error
                .display_message()
                .contains("requires live top-level evaluation"),
            "{declaration}: {error:?}"
        );
        assert_eq!(sensor.planned.load(SeqCst), 0, "{declaration}");
        assert_eq!(sensor.reads.load(SeqCst), 0);
    }
}

#[test]
fn ordered_roots_keep_observations_live_and_authority_local() {
    use crate::{ModuleBuildOptions, SourceRequest};
    for options in [Optimizations::NONE, Optimizations::ALL] {
        for extra in ["", "distance<m> := 1\n"] {
            let sensor = Sensor::default();
            let compile = |second: &str| {
                let resolver = InMemorySourceResolver::new()
                    .with_string(
                        "first.mec",
                        format!("@src := test://a/frame{{:read(n)}}\n{extra}sample := @src/n"),
                    )
                    .with_string("second.mec", second);
                RuntimeBuilder::new()
                    .function_catalog(mech_stdlib::source_catalog())
                    .source_resolver(resolver)
                    .resource_provider(Box::new(sensor.clone()))
                    .build_compiler()
                    .unwrap()
                    .with_graph_optimizations(options)
                    .compile_canonical_roots(
                        &[
                            SourceRequest::new("first.mec"),
                            SourceRequest::new("second.mec"),
                        ],
                        ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
                    )
            };
            let product = compile("answer := sample + 1.0").unwrap();
            assert_eq!(sensor.planned.swap(0, SeqCst), 1);
            assert_eq!(sensor.reads.load(SeqCst), 0);
            let decoded = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
            assert_eq!(decoded.requirements(), product.artifact().requirements());
            assert_eq!(decoded.requirements().len(), 1);
            let (mut rt, provider) = sensor_runtime(None);
            rt.set_graph_optimizations(options);
            rt.load_bytecode_program(product.bytecode(), Volatile)
                .unwrap();
            for n in [41.0, 9.0] {
                deliver(&mut rt, &provider, n).unwrap();
                assert_eq!(value(&rt, "sample"), n);
                assert_eq!(value(&rt, "answer"), n + 1.0);
            }
            let error = compile("answer := @src/n").unwrap_err();
            assert!(error.display_message().contains("src"), "{error:?}");
            assert_eq!(sensor.planned.load(SeqCst), 0);
            assert_eq!(sensor.reads.load(SeqCst), 0);
        }
    }
}

#[test]
fn ordered_roots_keep_the_predecessors_live_interval_when_the_bound_changes() {
    use crate::{ModuleBuildOptions, SourceRequest};
    let catalog = mech_stdlib::source_catalog();
    let resolver = InMemorySourceResolver::new()
        .with_string("first.mec", "~n<u64> := 4\n~v<u64:1..=n> := 3\nseed := v")
        .with_string("second.mec", "n -= 1u64\nanswer := v");
    let product = RuntimeBuilder::new()
        .function_catalog(catalog.clone())
        .source_resolver(resolver)
        .build_compiler()
        .unwrap()
        .compile_canonical_roots(
            &["first.mec", "second.mec"].map(SourceRequest::new),
            ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
        )
        .unwrap();
    let decoded = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
    for artifact in [product.artifact(), &decoded] {
        let mut instance = mech_engine::resident::activate(
            mech_core::ReactiveInstanceId::new(0x849, 0),
            artifact,
            &catalog,
            &mech_engine::resident::ActivationFacts::default(),
        )
        .unwrap();
        instance.turn(&[]).unwrap();
        assert!(matches!(
            instance.copied_output(1).unwrap().data(),
            ValueData::U64(3)
        ));
        // The second candidate takes n below the still-retained v. It
        // must fail and leave both the published value and bound intact.
        for _ in 0..2 {
            assert!(instance.turn(&[]).is_err());
            assert!(matches!(
                instance.copied_output(1).unwrap().data(),
                ValueData::U64(3)
            ));
        }
    }
}

#[test]
fn ordered_roots_keep_handler_writes_and_cross_file_state() {
    use crate::{ModuleBuildOptions, SourceRequest};
    let catalog = mech_stdlib::source_catalog();
    for extra in ["", "distance<m> := 1\n"] {
        let resolver = InMemorySourceResolver::new()
            .with_string(
                "first.mec",
                format!("{extra}~total<f64> := 0\n~> tick {{ total += 1.0 }}\nseed := total"),
            )
            .with_string("second.mec", "answer := seed + 1.0");
        let product = RuntimeBuilder::new()
            .function_catalog(catalog.clone())
            .source_resolver(resolver)
            .build_compiler()
            .unwrap()
            .compile_canonical_roots(
                &[
                    SourceRequest::new("first.mec"),
                    SourceRequest::new("second.mec"),
                ],
                ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
            )
            .unwrap();
        let decoded = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
        for artifact in [product.artifact(), &decoded] {
            let mut instance = mech_engine::resident::activate(
                mech_core::ReactiveInstanceId::new(0x848, 0),
                artifact,
                &catalog,
                &mech_engine::resident::ActivationFacts::default(),
            )
            .unwrap();
            for n in [1.0, 2.0, 3.0] {
                instance.turn(&[]).unwrap();
                assert_eq!(super::canonical_f64(&instance.copied_output(0).unwrap()), n);
                assert_eq!(
                    super::canonical_f64(&instance.copied_output(1).unwrap()),
                    n + 1.0
                );
            }
        }
    }
}

#[test]
fn ordered_roots_check_later_selectors_before_planning_earlier_reads() {
    use crate::{ModuleBuildOptions, SourceRequest};
    let sensor = Sensor::default();
    let resolver = InMemorySourceResolver::new()
        .with_string(
            "first.mec",
            "@src := test://a/frame{:read(n)}\nanswer := @src/n",
        )
        .with_string("./data.mec", "sample := 2\n<+ sample")
        .with_string("second.mec", "+> data/{missing}\n42");
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .source_resolver(resolver)
        .resource_provider(Box::new(sensor.clone()))
        .build_compiler()
        .unwrap();
    let error = compiler
        .compile_canonical_roots(
            &[
                SourceRequest::new("first.mec"),
                SourceRequest::new("second.mec"),
            ],
            ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
        )
        .unwrap_err();
    assert!(error.display_message().contains("missing"), "{error:?}");
    assert_eq!(sensor.planned.load(SeqCst), 0);
    assert_eq!(sensor.reads.load(SeqCst), 0);
}

#[test]
fn value_imports_check_selected_names_before_planning_any_observation() {
    let sensor = Sensor::default();
    for prefix in ["", "tag<m> := 1\n"] {
        let producer =
            format!("{prefix}@src := test://a/frame{{:read(n)}}\nsample := @src/n\n<+ sample");
        let resolver = InMemorySourceResolver::new()
            .with_string("./data.mec", producer)
            .with_string("./relay.mec", "+> data/{missing}\nvalue := 1\n<+ value\n");
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .source_resolver(resolver)
            .resource_provider(Box::new(sensor.clone()))
            .build_compiler()
            .unwrap();
        for source in [
            "+> data/{missing}\n42",
            "+> relay/{value}\nvalue",
            "+> data/{sample}\n+> relay/{value}\nvalue",
        ] {
            let error = compiler
                .compile_source(source)
                .err()
                .expect("missing export");
            assert!(error.display_message().contains("missing"), "{error:?}");
            assert_eq!(sensor.planned.load(SeqCst), 0, "{source}");
            assert_eq!(sensor.reads.load(SeqCst), 0);
        }
    }
}

#[test]
fn two_generators_preserve_dependency_order_with_a_private_quantity() {
    use crate::SourceRequest;
    for options in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n"] {
            for (inner, expected) in [
                ("seed", &[11., 12., 21., 22.][..]),
                ("[x x]", &[11., 11., 22., 22.]),
                ("seed, x < y", &[12.]),
                ("[x x], x < y", &[]),
            ] {
                let producer = format!(
                    "{prefix}seed := [1f64 2f64]\nvalue := [x * 10f64 + y | x <- seed, y <- {inner}]\n<+ value\nvalue"
                );
                let resolver = InMemorySourceResolver::new()
                    .with_string("dep.mec", producer.clone())
                    .with_string("main.mec", "+> ./dep.mec\nanswer := dep/value\nanswer");
                let catalog = mech_stdlib::source_catalog();
                let mut compiler = RuntimeBuilder::new()
                    .function_catalog(Arc::clone(&catalog))
                    .source_resolver(resolver)
                    .build_compiler()
                    .unwrap()
                    .with_graph_optimizations(options);
                let product = compiler
                    .compile_canonical_root(SourceRequest::new("main.mec"))
                    .unwrap_or_else(|e| panic!("{producer}: {e:?}"));
                let decoded =
                    super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
                for artifact in [product.artifact(), &decoded] {
                    let mut instance = mech_engine::resident::activate(
                        mech_core::ReactiveInstanceId::new(0x841, 0),
                        artifact,
                        &catalog,
                        &mech_engine::resident::ActivationFacts::default(),
                    )
                    .unwrap();
                    instance.turn(&[]).unwrap();
                    let result = instance.copied_output(0).unwrap();
                    assert_eq!(
                        super::canonical_matrix_shape(&result),
                        (1, expected.len()),
                        "{producer}"
                    );
                    assert_eq!(super::canonical_f64_matrix(&result), expected, "{producer}");
                }
            }
        }
    }
}

#[test]
fn two_generators_charge_the_same_planning_steps_with_a_private_quantity() {
    use crate::RuntimeHostInputValue::F32Matrix;
    use std::collections::BTreeMap;
    for prefix in ["", "tag<m> := 1\n"] {
        let document = super::canonical_planning_test_document(&format!(
            "{prefix}port := [x + y | x <- seed, y <- seed]\nport\n"
        ));
        let mut config = crate::RuntimeConfig::default();
        config.limits.max_steps_per_turn = Some(16);
        let mut compiler = RuntimeBuilder::new()
            .config(config)
            .function_catalog(mech_stdlib::source_native_plan_catalog())
            .build_compiler()
            .unwrap();
        for columns in [1, 4, 1] {
            let inputs = BTreeMap::from([(
                "seed".to_owned(),
                F32Matrix {
                    rows: 1,
                    columns,
                    values: vec![1.0; columns],
                },
            )]);
            let result = compiler.evaluate_static_document_symbols_with_inputs(
                &document,
                &inputs,
                &["port"],
            );
            if columns == 4 {
                let error = result.unwrap_err();
                assert!(
                    error
                        .display_message()
                        .contains("canonical planning exceeds the configured 16 step limit"),
                    "{error:?}"
                );
            } else {
                assert_eq!(
                    result.unwrap()["port"],
                    F32Matrix {
                        rows: 1,
                        columns: 1,
                        values: vec![2.0],
                    }
                );
            }
        }
    }
}

#[test]
fn private_quantity_in_a_value_dependency_preserves_the_importing_document() {
    use crate::{ModuleBuildOptions, SourceRequest, SourceResolver};
    for (prefix, consumer, import) in [
        ("", "", "+> ./data.mec"),
        ("tag<m> := 1\n", "", "+> ./data.mec"),
        ("", "tag<m> := 1\n", "+> ./data.mec"),
        ("tag<m> := 1\n", "width<m> := 1\n", "+> data"),
    ] {
        let source = format!("{import}\n{consumer}n<u32> := 5\nanswer := n / data/divisor\nanswer");
        let producer = format!("{prefix}divisor := 2u32\n<+ divisor\n");
        let resolver = InMemorySourceResolver::new()
            .with_string("data.mec", producer.clone())
            .with_string("./data.mec", producer.clone())
            .with_string("data", producer)
            .with_string("main.mec", source);
        let root = resolver
            .resolve(&SourceRequest::new("main.mec"))
            .unwrap()
            .unwrap();
        let catalog = mech_stdlib::source_catalog();
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(Arc::clone(&catalog))
            .source_resolver(resolver)
            .build_compiler()
            .unwrap();
        let options = ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]);
        let product = compiler
            .compile_canonical_roots_retained(&[SourceRequest::new("main.mec")], options)
            .unwrap();
        assert_eq!(product.sources().dependencies().len(), 1);
        let decoded =
            super::decode_program_artifact_bytecode_v1(product.product().bytecode()).unwrap();
        let interactive = compiler
            .plan_canonical_interactive_resolved_root(root)
            .unwrap();
        let interactive = interactive.compile_artifact().unwrap();
        for artifact in [product.product().artifact(), &decoded, &interactive] {
            assert!(artifact.inputs().is_empty());
            let mut instance = mech_engine::resident::activate(
                mech_core::ReactiveInstanceId::new(0x840, 0),
                artifact,
                &catalog,
                &mech_engine::resident::ActivationFacts::default(),
            )
            .unwrap();
            instance.turn(&[]).unwrap();
            assert!(matches!(
                instance.copied_output(0).unwrap().data(),
                ValueData::U32(2)
            ));
        }
    }
}

#[test]
fn ordered_roots_keep_a_selected_hidden_value_live_only_through_value_imports() {
    use crate::{ModuleBuildOptions, SourceRequest};

    for prefix in ["", "tag<m> := 1\n"] {
        let planner = Sensor::default();
        let compile = |import: &str, expression: &str| {
            let resolver = InMemorySourceResolver::new()
                .with_string(
                    "dep.mec",
                    "@src := test://a/frame{:read(n)}\nreading := @src/n\n\
                     twice(x<f64>) => <f64> := x + x.\n<+ reading\n<+ twice",
                )
                .with_string("relay.mec", "+> ./dep.mec/reading\n<+ reading")
                .with_string(
                    "main.mec",
                    format!("+> ./{import}\n{prefix}answer := {expression}\nanswer"),
                )
                .with_string("other.mec", "independent := 7.0\nindependent");
            RuntimeBuilder::new()
                .function_catalog(mech_stdlib::source_catalog())
                .source_resolver(resolver)
                .resource_provider(Box::new(planner.clone()))
                .build_compiler()
                .unwrap()
                .compile_canonical_roots(
                    &["main.mec", "other.mec"].map(SourceRequest::new),
                    ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
                )
        };
        for path in ["dep.mec/reading", "relay.mec/reading"] {
            let product = compile(path, "reading").unwrap();
            assert_eq!(planner.planned.load(SeqCst), 1);
            assert_eq!(planner.reads.load(SeqCst), 0);
            let decoded = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
            for artifact in [product.artifact(), &decoded] {
                assert_eq!(artifact.requirements().len(), 1);
                assert_eq!(artifact.outputs().len(), 2);
                assert_eq!(artifact.outputs()[0].name, "answer");
                assert_eq!(artifact.outputs()[1].name, "independent");
                let (mut runtime, sensor) = sensor_runtime(None);
                runtime
                    .load_compiled_program(artifact.clone(), Volatile)
                    .unwrap();
                for sample in [21., 4.] {
                    deliver(&mut runtime, &sensor, sample).unwrap();
                    let output = runtime
                        .output_value(mech_core::OutputId::new(0))
                        .unwrap()
                        .unwrap();
                    assert_eq!(super::canonical_f64(output.value()), sample);
                }
                assert_eq!(sensor.reads.load(SeqCst), 2);
            }
            planner.planned.store(0, SeqCst);
        }
        for (name, expression, reason) in [
            ("dep.mec/missing", "0.0", "missing"),
            (
                "dep.mec/twice",
                "twice(1.0)",
                "requires live top-level evaluation",
            ),
        ] {
            let error = compile(name, expression).unwrap_err();
            assert!(error.display_message().contains(reason), "{error:?}");
            assert_eq!(planner.planned.load(SeqCst), 0);
            assert_eq!(planner.reads.load(SeqCst), 0);
        }
    }
}

#[test]
fn ordered_aliases_preflight_roles_before_a_live_read() {
    use crate::{ModuleBuildOptions, SourceRequest};
    let planner = Sensor::default();
    let compile = |selectors: &str| {
        let resolver = InMemorySourceResolver::new()
            .with_string(
                "dep",
                "@src := test://a/frame{:read(n)}\nreading := @src/n\n\
                 twice(x<f64>) => <f64> := x + x.\n<+ reading\n<+ twice",
            )
            .with_string("main.mec", format!("{selectors}\nanswer := 1.0\nanswer"))
            .with_string("other.mec", "other := 7.0\nother");
        RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .source_resolver(resolver)
            .resource_provider(Box::new(planner.clone()))
            .build_compiler()
            .unwrap()
            .compile_canonical_roots(
                &["main.mec", "other.mec"].map(SourceRequest::new),
                ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
            )
    };
    for selectors in [
        "+> <alias> := dep/reading",
        "+> ⟨alias⟩ := dep/reading",
        "+> same := dep/reading\n+> same := dep/twice",
    ] {
        let error = compile(selectors).unwrap_err();
        assert_eq!(planner.planned.load(SeqCst), 0, "{selectors}: {error:?}");
        assert_eq!(planner.reads.load(SeqCst), 0);
    }
    compile("+> same := dep/reading\n+> same := dep/reading").unwrap();
    assert_eq!(planner.planned.load(SeqCst), 1);
    assert_eq!(planner.reads.load(SeqCst), 0);
}

#[test]
fn relative_value_imports_share_a_live_producer_and_keep_caller_order() {
    use crate::{ModuleBuildOptions, SourceRequest};
    for options in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n"] {
            for ordered in [false, true] {
                let planner = Sensor::default();
                let resolver = InMemorySourceResolver::new()
                    .with_string("dep.mec", "@src := test://a/frame{:read(n)}\nreading := @src/n\n<+ reading\nreading")
                    .with_string("middle.mec", "+> ./dep.mec\nrelay := dep/reading\n<+ relay\nrelay")
                    .with_string("mathops.mec", "twice(x<f64>) => <f64> := x + x.\n<+ twice")
                    .with_string("main.mec", format!("+> ./mathops.mec/twice\n+> ./middle.mec\n+> ./dep.mec\n{prefix}answer := twice(middle/relay) + dep/reading\nanswer"));
                let mut compiler = RuntimeBuilder::new()
                    .function_catalog(mech_stdlib::source_catalog())
                    .source_resolver(resolver)
                    .resource_provider(Box::new(planner.clone()))
                    .build_compiler()
                    .unwrap()
                    .with_graph_optimizations(options);
                let requests = ["main.mec", "dep.mec"].map(SourceRequest::new);
                let product = compiler
                    .compile_canonical_roots(
                        &requests[..if ordered { 2 } else { 1 }],
                        ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
                    )
                    .unwrap_or_else(|e| panic!("{ordered} {prefix}: {e:?}"));
                assert_eq!(planner.planned.load(SeqCst), 1);
                assert_eq!(planner.reads.load(SeqCst), 0);
                let decoded =
                    super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
                for artifact in [product.artifact(), &decoded] {
                    assert_eq!(artifact.requirements().len(), 1);
                    assert_eq!(artifact.outputs()[0].name, "answer");
                    if ordered {
                        assert_eq!(
                            artifact
                                .outputs()
                                .iter()
                                .map(|o| o.name.as_str())
                                .collect::<Vec<_>>(),
                            ["answer", "reading"]
                        );
                    }
                    let (mut runtime, sensor) = sensor_runtime(None);
                    runtime.set_graph_optimizations(options);
                    runtime
                        .load_compiled_program(artifact.clone(), Volatile)
                        .unwrap();
                    for sample in [21., 4.] {
                        deliver(&mut runtime, &sensor, sample).unwrap();
                        let output = |id| {
                            super::canonical_f64(
                                runtime
                                    .output_value(mech_core::OutputId::new(id))
                                    .unwrap()
                                    .unwrap()
                                    .value(),
                            )
                        };
                        assert_eq!(output(0), 3. * sample);
                        if ordered {
                            assert_eq!(output(1), sample);
                        }
                    }
                    assert_eq!(sensor.reads.load(SeqCst), 2);
                }
            }
        }
    }
}

#[test]
fn relative_alias_imports_keep_open_axes_and_private_names() {
    use crate::SourceRequest;

    let catalog = mech_stdlib::source_catalog();
    for prefix in ["", "tag<m> := 1\n"] {
        let compile = |suffix: &str, body: &str| {
            let resolver = InMemorySourceResolver::new()
                .with_string(
                    "app/main.mec",
                    format!("+> ./kinds.mec{suffix}\n{prefix}{body}"),
                )
                .with_string(
                    "app/kinds.mec",
                    "<word> := <u64>\n<row> := <[word]:1,_>\n<+ row\n",
                );
            RuntimeBuilder::new()
                .function_catalog(Arc::clone(&catalog))
                .source_resolver(resolver)
                .build_compiler()
                .unwrap()
                .compile_canonical_root(SourceRequest::new("app/main.mec"))
        };
        for (suffix, kind) in [("", "kinds/row"), ("/row", "row"), ("/*", "row")] {
            let body = format!(
                "<local> := <{kind}>\nx<local> := [2u64 3u64]\ny<{kind}> := [7u64]\nx[2] + y[1]"
            );
            let product =
                compile(suffix, &body).unwrap_or_else(|err| panic!("{prefix}{body}: {err:?}"));
            let decoded = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
            for artifact in [product.artifact(), &decoded] {
                let mut instance = mech_engine::resident::activate(
                    mech_core::ReactiveInstanceId::new(0x84d, 0),
                    artifact,
                    &catalog,
                    &mech_engine::resident::ActivationFacts::default(),
                )
                .unwrap();
                instance.turn(&[]).unwrap();
                assert!(matches!(
                    instance.copied_output(0).unwrap().data(),
                    ValueData::U64(10)
                ));
            }
        }
        for (source, code) in [
            ("x<word> := 1u64\nx", "unsupported-kind-annotation"),
            ("<row> := <bool>\ntrue", "duplicate-kind-declaration"),
        ] {
            let error = compile("/*", source).expect_err("private or conflicting kind");
            assert!(
                error.kind_message().contains(code),
                "{prefix}{source}: {error:?}"
            );
        }
        assert!(compile("/*", "x<row> := [1u64; 2u64]\nx").is_err());
    }
}

#[test]
fn nested_source_selectors_keep_their_leaf_alias_and_producer() {
    use crate::SourceRequest;
    let catalog = mech_stdlib::source_catalog();
    for prefix in [
        "",
        "tag<m> := 1\n",
        "+> pkg/{one/step}\n+> second := pkg/two/step\ntag<m> := 1\n",
    ] {
        let resolver = InMemorySourceResolver::new()
            .with_string(
                "pkg/one",
                "<word> := <u64>\nstep(x<word>) => <word> := x + 1u64.\n<+ word\n<+ step",
            )
            .with_string("pkg/two", "step(x<u64>) => <u64> := x + 5u64.\n<+ step")
            .with_string(
                "main.mec",
                format!("+> pkg/{{one/word, one/step}}\n+> second := pkg/two/step\n{prefix}x<word> := 7u64\nanswer := second(step(x))\nanswer"),
            );
        let product = RuntimeBuilder::new()
            .function_catalog(Arc::clone(&catalog))
            .source_resolver(resolver)
            .build_compiler()
            .unwrap()
            .compile_canonical_root(SourceRequest::new("main.mec"))
            .unwrap();
        let decoded = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
        for artifact in [product.artifact(), &decoded] {
            let mut instance = mech_engine::resident::activate(
                mech_core::ReactiveInstanceId::new(0x84e, 0),
                artifact,
                &catalog,
                &mech_engine::resident::ActivationFacts::default(),
            )
            .unwrap();
            instance.turn(&[]).unwrap();
            assert!(matches!(
                instance.copied_output(0).unwrap().data(),
                ValueData::U64(13)
            ));
        }
    }
}

#[test]
fn relative_callable_imports_publish_root_and_interactive_results_under_their_own_names() {
    use crate::{SourceRequest, SourceResolver};
    let catalog = mech_stdlib::source_catalog();
    for prefix in ["", "tag<m> := 1\n"] {
        let resolver = InMemorySourceResolver::new()
            .with_string(
                "mathops.mec",
                "scale := 2u64\ntwice(x<u64>) => <u64> := x * scale.\n<+ twice",
            )
            .with_string(
                "main.mec",
                format!(
                    "+> ./mathops.mec/twice\n{prefix}seed := 7u64\nanswer := twice(seed)\nanswer"
                ),
            );
        let request = SourceRequest::new("main.mec");
        let root = resolver.resolve(&request).unwrap().unwrap();
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(Arc::clone(&catalog))
            .source_resolver(resolver)
            .build_compiler()
            .unwrap();
        let product = compiler.compile_canonical_root(request.clone()).unwrap();
        assert_eq!(product.artifact().outputs()[0].name, "answer");
        assert!(
            product
                .artifact()
                .outputs()
                .iter()
                .all(|out| out.interactive_binding.is_none())
        );
        let plan = compiler
            .plan_canonical_interactive_resolved_root(root)
            .unwrap()
            .compile_artifact()
            .unwrap();
        let interactive = compiler
            .compile_canonical_interactive_root(request)
            .unwrap();
        let decoded = super::decode_program_artifact_bytecode_v1(interactive.bytecode()).unwrap();
        for artifact in [&plan, interactive.artifact(), &decoded] {
            assert_eq!(artifact.outputs()[0].name, "result");
            let binding = |name: &str| {
                artifact.outputs().iter().position(|out| {
                    out.interactive_binding
                        .as_ref()
                        .is_some_and(|b| b.lexical_name == name)
                })
            };
            assert!(binding("scale").is_none() && binding("twice").is_none());
            assert_eq!(binding("tag").is_some(), !prefix.is_empty());
            let mut instance = mech_engine::resident::activate(
                mech_core::ReactiveInstanceId::new(0x84f, 0),
                artifact,
                &catalog,
                &mech_engine::resident::ActivationFacts::default(),
            )
            .unwrap();
            instance.turn(&[]).unwrap();
            for (name, expected) in [("seed", 7), ("answer", 14), ("ans", 14)] {
                let id = binding(name).unwrap_or_else(|| panic!("missing {name} in {prefix:?}"));
                assert!(matches!(
                    instance.copied_output(id).unwrap().data(),
                    ValueData::U64(actual) if *actual == expected
                ));
            }
        }
    }
}

#[test]
fn relative_callable_imports_keep_the_defining_scope_and_selected_names() {
    use crate::{ModuleBuildOptions, SourceRequest};
    let catalog = mech_stdlib::source_catalog();
    for options in [Optimizations::NONE, Optimizations::ALL] {
        for extra in ["", "tag<m> := 1\n"] {
            let compile = |suffix: &str, call: &str| {
                let root = format!(
                    "+> ./lib/arith.mec{suffix}\n{extra}scale := 100u64\nanswer := {call}\nanswer"
                );
                let resolver = InMemorySourceResolver::new()
                    .with_string("app/main.mec", root)
                    .with_string(
                        "app/lib/arith.mec",
                        "+> ../shared/step.mec\nscale := 2u64\nhelper(x<u64>) => <u64> := step/increment(x) - 1u64.\ndouble(x<u64>) => <u64> := helper(x) * scale.\n<+ double",
                    )
                    .with_string(
                        "app/shared/step.mec",
                        "increment(x<u64>) => <u64> := x + 1u64.\n<+ increment",
                    );
                RuntimeBuilder::new()
                    .function_catalog(Arc::clone(&catalog))
                    .source_resolver(resolver)
                    .build_compiler()
                    .unwrap()
                    .with_graph_optimizations(options)
                    .compile_canonical_roots_retained(
                        &[SourceRequest::new("app/main.mec")],
                        ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
                    )
            };
            for (suffix, call) in [
                ("", "arith/double(5u64)"),
                ("/double", "double(5u64)"),
                ("/*", "double(5u64)"),
            ] {
                let compiled =
                    compile(suffix, call).unwrap_or_else(|e| panic!("{extra}{suffix}: {e:?}"));
                let mut paths = compiled
                    .sources()
                    .dependencies()
                    .iter()
                    .map(|source| source.canonical_uri())
                    .collect::<Vec<_>>();
                paths.sort_unstable();
                assert_eq!(
                    paths,
                    ["memory:app/lib/arith.mec", "memory:app/shared/step.mec"]
                );
                let product = compiled.product();
                let decoded =
                    super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
                for artifact in [product.artifact(), &decoded] {
                    let mut instance = mech_engine::resident::activate(
                        mech_core::ReactiveInstanceId::new(0x84a, 0),
                        artifact,
                        &catalog,
                        &mech_engine::resident::ActivationFacts::default(),
                    )
                    .unwrap();
                    instance.turn(&[]).unwrap();
                    assert!(matches!(
                        instance.copied_output(0).unwrap().data(),
                        ValueData::U64(10)
                    ));
                }
            }
            for (suffix, call) in [
                ("", "double(5u64)"),
                ("", "arith/helper(5u64)"),
                ("/*", "helper(5u64)"),
                ("/double", "step/increment(5u64)"),
                ("/helper", "helper(5u64)"),
            ] {
                assert!(compile(suffix, call).is_err(), "{extra}{suffix}: {call}");
            }
        }
    }
}

#[test]
fn callable_imports_do_not_repeat_an_earlier_observation_plan() {
    use crate::{ModuleBuildOptions, SourceRequest};
    let sensor = Sensor::default();
    for (first, second) in [("data", "mathops"), ("mathops", "data")] {
        let resolver = InMemorySourceResolver::new()
            .with_string("data.mec", "@src := test://a/frame{:read(n)}\nvalue := @src/n\n<+ value\n")
            .with_string("mathops.mec", "twice(x<f64>) => <f64> := x + x.\n<+ twice\n")
            .with_string("main.mec", format!(
                "+> ./{first}.mec\n+> ./{second}.mec\nanswer := mathops/twice(data/value)\nanswer"
            ));
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_native_plan_catalog())
            .source_resolver(resolver)
            .resource_provider(Box::new(sensor.clone()))
            .build_compiler()
            .unwrap();
        let product = compiler
            .compile_canonical_roots_retained(
                &[SourceRequest::new("main.mec")],
                ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
            )
            .unwrap();
        assert_eq!(sensor.planned.swap(0, SeqCst), 1, "first import {first}");
        assert_eq!(sensor.reads.load(SeqCst), 0);
        assert_eq!(product.sources().roots().len(), 1);
        assert_eq!(product.sources().dependencies().len(), 2);
        let artifact =
            super::decode_program_artifact_bytecode_v1(product.product().bytecode()).unwrap();
        assert_eq!(artifact.requirements().len(), 1);
        assert_eq!(artifact.outputs()[0].name, "answer");
    }
}

#[test]
fn relative_callable_imports_distinguish_identical_stems_across_referrers() {
    use crate::SourceRequest;
    let catalog = mech_stdlib::source_catalog();
    for options in [Optimizations::NONE, Optimizations::ALL] {
        for extra in ["", "tag<m> := 1\n"] {
            let resolver = InMemorySourceResolver::new()
                .with_string(
                    "app/main.mec",
                    format!("+> ./left/first.mec\n+> ./right/second.mec\n{extra}answer := first/apply(2u64) * 10u64 + second/apply(2u64)\nanswer"),
                )
                .with_string("app/left/step.mec","increment(x<u64>) => <u64> := x + 1u64.\n<+ increment")
                .with_string("app/right/step.mec","increment(x<u64>) => <u64> := x + 5u64.\n<+ increment");
            let relay = "+> ./step.mec\napply(x<u64>) => <u64> := step/increment(x).\n<+ apply";
            let mut compiler = RuntimeBuilder::new()
                .function_catalog(Arc::clone(&catalog))
                .source_resolver(
                    resolver
                        .with_string("app/left/first.mec", relay)
                        .with_string("app/right/second.mec", relay),
                )
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options);
            let product = compiler
                .compile_canonical_root(SourceRequest::new("app/main.mec"))
                .unwrap();
            assert_eq!(product.source_dependencies().len(), 4);
            let decoded = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
            for artifact in [product.artifact(), &decoded] {
                let mut instance = mech_engine::resident::activate(
                    mech_core::ReactiveInstanceId::new(0x84b, 0),
                    artifact,
                    &catalog,
                    &mech_engine::resident::ActivationFacts::default(),
                )
                .unwrap();
                instance.turn(&[]).unwrap();
                // If the first or last step.mec wins globally this gives 33 or 77.
                assert!(matches!(
                    instance.copied_output(0).unwrap().data(),
                    ValueData::U64(37)
                ));
            }
        }
    }
}

#[test]
fn linked_imports_fail_before_an_earlier_producer_can_plan_a_host_observation() {
    const MEASURES: &str = r#"
@src := test://a/frame{:read(n)}
sample := @src/n
offset(x<m>) => <m> := x + 2<m>.
<+ offset
"#;
    let sensor = Sensor::default();
    let resolver = InMemorySourceResolver::new()
        .with_string("./measures.mec", MEASURES)
        .with_string(
            "pkg/one",
            "hidden(x<u64>) => <u64> := x.\nvisible(x<m>) => <m> := x.\n<+ visible",
        )
        .with_string(
            "./relay.mec",
            "+> absent/{lost}\nforward(x<m>) => <m> := x.\n<+ forward",
        );
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .source_resolver(resolver)
        .resource_provider(Box::new(sensor.clone()))
        .build_compiler()
        .unwrap();
    for (later, expected) in [
        ("+> absent/{lost}", "absent"),
        ("+> relay/{forward}", "absent"),
        ("+> measures/{sample}", "sample"),
        ("+> pkg/{one/hidden}", "hidden"),
        ("+> math/{nonexistent}", "nonexistent"),
    ] {
        let source = format!("+> measures/{{offset}}\n{later}\noffset(4<m>)");
        let error = compiler
            .compile_source(&source)
            .err()
            .expect("invalid import");
        assert!(
            error.display_message().contains(expected),
            "{later}: {error:?}"
        );
        assert_eq!(sensor.planned.load(SeqCst), 0, "{later}");
        assert_eq!(sensor.reads.load(SeqCst), 0, "{later}");
    }
    compiler
        .compile_source("+> measures/{offset}\noffset(4<m>)")
        .unwrap();
    assert_eq!(sensor.planned.load(SeqCst), 1);
    assert_eq!(sensor.reads.load(SeqCst), 0);
    compiler
        .compile_source("+> measures/{offset}\n+> pkg/{one/visible}\nvisible(offset(4<m>))")
        .unwrap();
    assert_eq!(sensor.planned.load(SeqCst), 2);
    assert_eq!(sensor.reads.load(SeqCst), 0);
}

#[test]
fn relative_callable_imports_validate_selectors_before_planning_and_keep_samples_live() {
    use crate::SourceRequest;
    for options in [Optimizations::NONE, Optimizations::ALL] {
        for extra in ["", "tag<m> := 1\n"] {
            let planner = Sensor::default();
            let compile = |selected: &str| {
                let root = format!(
                    "+> ./lib/arith.mec/{selected}\n{extra}@src := test://a/frame{{:read(n)}}\nsample := @src/n\nanswer := {selected}(sample)\nanswer"
                );
                let resolver = InMemorySourceResolver::new()
                    .with_string("app/main.mec", root)
                    .with_string("app/lib/arith.mec", "hidden(x<f64>) => <f64> := x + x.\ntwice(x<f64>) => <f64> := hidden(x).\n<+ twice");
                RuntimeBuilder::new()
                    .function_catalog(mech_stdlib::source_catalog())
                    .source_resolver(resolver)
                    .resource_provider(Box::new(planner.clone()))
                    .build_compiler()
                    .unwrap()
                    .with_graph_optimizations(options)
                    .compile_canonical_root(SourceRequest::new("app/main.mec"))
            };
            let error = compile("hidden").unwrap_err();
            assert!(error.display_message().contains("hidden"), "{error:?}");
            assert_eq!(planner.planned.load(SeqCst), 0);
            let product = compile("twice").unwrap();
            assert_eq!(planner.planned.load(SeqCst), 1);
            assert_eq!(planner.reads.load(SeqCst), 0);
            let decoded = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
            for artifact in [product.artifact(), &decoded] {
                assert_eq!(artifact.requirements().len(), 1);
                let (mut runtime, sensor) = sensor_runtime(None);
                runtime.set_graph_optimizations(options);
                runtime
                    .load_compiled_program(artifact.clone(), Volatile)
                    .unwrap();
                for sample in [21.0, 4.0] {
                    deliver(&mut runtime, &sensor, sample).unwrap();
                    let result = runtime
                        .output_value(mech_core::OutputId::new(0))
                        .unwrap()
                        .unwrap();
                    assert_eq!(super::canonical_f64(result.value()), 2.0 * sample);
                }
                assert_eq!(sensor.reads.load(SeqCst), 2);
            }
        }
    }
}

#[test]
fn linked_grants_fail_before_an_earlier_producer_can_plan_a_host_observation() {
    let sensor = Sensor::default();
    let resolver = InMemorySourceResolver::new()
        .with_string(
            "./measures.mec",
            "@src := test://a/frame{:read(n)}\nsample := @src/n\noffset(x<m>) => <m> := x + 2<m>.\n<+ offset",
        )
        .with_string(
            "./relay.mec",
            "@view := test://a/frame{:read(n<f64>)}\nsample := @view/other\nforward(x<m>) => <m> := x.\n<+ forward",
        );
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .source_resolver(resolver)
        .resource_provider(Box::new(sensor.clone()))
        .build_compiler()
        .unwrap();
    for later in [
        "@view := test://a/frame{:read(n<f64>)}\nsample := @view/other",
        "+> relay/{forward}",
    ] {
        let source = format!("+> measures/{{offset}}\n{later}\noffset(4<m>)");
        let error = compiler.compile_source(&source).err().expect("denied path");
        assert!(error.display_message().contains("other"), "{error:?}");
        assert_eq!(sensor.planned.load(SeqCst), 0, "{later}");
        assert_eq!(sensor.reads.load(SeqCst), 0, "{later}");
    }
    compiler.compile_source("+> measures/{offset}\n@view := test://a/frame{:read(n<f64>)}\nsample := @view/n\noffset(4<m>)").unwrap();
    assert_eq!(sensor.planned.load(SeqCst), 1);
    assert_eq!(sensor.reads.load(SeqCst), 0);
}

#[test]
fn explicit_inputs_keep_live_ports_and_defaults_across_checked_quantities() {
    use crate::RuntimeHostInputValue::F32;
    use std::collections::{BTreeMap, BTreeSet};
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    let external = BTreeSet::from(["port".to_owned()]);
    for prefix in ["", "distance<m> := 1\n"] {
        let closed =
            super::canonical_planning_test_document(&format!("{prefix}answer := 42f32\nanswer"));
        let expected = BTreeMap::from([("answer".to_owned(), F32(42.))]);
        assert_eq!(
            compiler
                .evaluate_static_document_symbols(&closed, &["answer"])
                .unwrap(),
            expected
        );
        assert_eq!(
            compiler
                .evaluate_static_document_symbols_with_inputs(
                    &closed,
                    &BTreeMap::from([("unused".to_owned(), F32(1.))]),
                    &["answer"],
                )
                .unwrap(),
            expected
        );
        for (name, body, default, value) in [
            ("port", "next := port + 2f32\nnext", 40., 52.),
            (
                "sample",
                "(port, step) := (sample + 2f32, 3f32)\nnext := port + step\nnext",
                42.,
                53.,
            ),
            (
                "sample",
                "port := sample + 2f32\nnext := port + 2f32\nnext",
                42.,
                52.,
            ),
            (
                "sample",
                "port := 0f32\nnext := 25f32 / port\nnext",
                0.,
                0.5,
            ),
        ] {
            let supplied = BTreeMap::from([(name.to_owned(), F32(40.))]);
            let doc = super::canonical_planning_test_document(&format!("{prefix}{body}"));
            let (product, defaults) = compiler
                .compile_document_artifact_with_input_initializers(&doc, &supplied, &external)
                .unwrap();
            assert_eq!(
                defaults,
                BTreeMap::from([("port".to_owned(), F32(default))])
            );
            super::assert_live_port(product.artifact(), value);
            let bytes = mech_engine::encode_program_artifact_sections(product.artifact()).unwrap();
            let decoded = mech_engine::decode_program_artifact_sections(&bytes).unwrap();
            super::assert_live_port(&decoded, value);
        }
        let supplied = BTreeMap::from([("port".to_owned(), F32(40.))]);
        let doc = super::canonical_planning_test_document(&format!(
            "{prefix}offset := port + 2f32\nnext := offset + 1f32\nnext"
        ));
        let (_, defaults) = compiler
            .compile_document_artifact_with_input_initializers(
                &doc,
                &supplied,
                &BTreeSet::from(["port".to_owned(), "offset".to_owned()]),
            )
            .unwrap();
        assert_eq!(defaults["port"], F32(40.));
        assert_eq!(defaults["offset"], F32(42.));
        let values = compiler
            .evaluate_static_document_symbols_with_inputs(&doc, &supplied, &["offset"])
            .unwrap();
        assert_eq!(values["offset"], F32(42.));
    }
}

#[test]
fn checked_explicit_inputs_project_only_reachable_state_identities() {
    use crate::RuntimeHostInputValue::F32;
    use std::collections::{BTreeMap, BTreeSet};

    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    let doc = super::canonical_planning_test_document(
        "~distance<m> := 1\nanswer := sample + 2f32\nanswer",
    );
    let supplied = BTreeMap::from([("sample".to_owned(), F32(40.))]);
    let values = compiler
        .evaluate_static_document_symbols_with_inputs(&doc, &supplied, &["answer"])
        .unwrap();
    assert_eq!(values["answer"], F32(42.));

    // Retain the second state as an internal dependency, without its
    // interactive output. Its unit survives the change of state ordinal.
    let doc = super::canonical_planning_test_document(
        "~duration<s> := 1\n~distance<m> := 2\ndistance + distance",
    )
    .document();
    let frontend = mech_engine::CanonicalSourceFrontend::default();
    let mut program = mech_engine::draft16::Program::default();
    program
        .link(frontend.check_module(&doc, "main", &[], None).unwrap())
        .unwrap();
    let graph = frontend
        .compile_resolved_sources(
            &[(0, "main", doc)],
            1,
            &program,
            mech_stdlib::source_native_plan_catalog(),
            Default::default(),
        )
        .unwrap();
    let keys = |artifact: &mech_engine::ProgramArtifact| {
        artifact
            .slots()
            .iter()
            .filter_map(|slot| artifact.state_unit_key(slot.slot))
            .collect::<Vec<_>>()
    };
    let all = keys(&graph.compile_artifact().unwrap());
    assert_eq!(all.len(), 2);
    assert_ne!(all[0], all[1]);
    let retained = graph
        .retain_static_outputs(&BTreeSet::from(["result".to_owned()]))
        .unwrap();
    assert_eq!(retained.program().states.len(), 1);
    assert_eq!(keys(&retained.compile_artifact().unwrap()), vec![all[1]]);
}

#[test]
fn detached_grants_reject_conflicting_inputs_before_planning_observations() {
    use crate::RuntimeHostInputValue::F64;
    use std::collections::{BTreeMap, BTreeSet};
    let sensor = Sensor::default();
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .resource_provider(Box::new(sensor.clone()))
        .build_compiler()
        .unwrap();
    for prefix in ["", "distance<m> := 1\n"] {
        let doc = super::canonical_planning_test_document(&format!(
            "@src := test://a/frame{{:read(n)}}\n{prefix}answer := @src/n + port\nanswer"
        ));
        let supplied = BTreeMap::from([("port".to_owned(), F64(2.0))]);
        let mut conflict = supplied.clone();
        conflict.insert("@src/n".to_owned(), F64(5.0));
        for (inputs, external) in [
            (&supplied, BTreeSet::from(["@src/n".to_owned()])),
            (&conflict, BTreeSet::new()),
        ] {
            let error = compiler
                .compile_document_artifact_with_inputs(&doc, inputs, &external)
                .err()
                .expect("host input must not shadow a read");
            assert!(error.display_message().contains("conflicts"), "{error:?}");
            assert_eq!(sensor.planned.load(SeqCst), 0);
            assert_eq!(sensor.reads.load(SeqCst), 0);
        }
        let invalid = BTreeMap::from([("port".to_owned(), F64(f64::NAN))]);
        assert!(
            compiler
                .evaluate_static_document_symbols_with_inputs(&doc, &invalid, &["answer"])
                .is_err()
        );
        assert_eq!(sensor.planned.load(SeqCst), 0);
        assert_eq!(sensor.reads.load(SeqCst), 0);
    }
}

#[test]
fn explicit_inputs_ignore_unused_contexts_and_require_grants_before_planning() {
    use crate::RuntimeHostInputValue::F64;
    use std::collections::{BTreeMap, BTreeSet};
    let sensor = Sensor::default();
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .resource_provider(Box::new(sensor.clone()))
        .build_compiler()
        .unwrap();
    let supplied = BTreeMap::from([("port".to_owned(), F64(40.))]);
    let external = BTreeSet::from(["port".to_owned()]);
    for prefix in ["", "distance<m> := 1\n"] {
        for path in ["n", "n<f64>"] {
            let doc = super::canonical_planning_test_document(&format!(
                "@src := test://a/frame{{:read({path})}}\n{prefix}answer := port + 2.0\nanswer"
            ));
            let values = compiler
                .evaluate_static_document_symbols_with_inputs(&doc, &supplied, &["answer"])
                .unwrap();
            assert_eq!(values["answer"], F64(42.));
            let (product, defaults) = compiler
                .compile_document_artifact_with_input_initializers(&doc, &supplied, &external)
                .unwrap();
            assert_eq!(defaults, supplied);
            assert_eq!(product.artifact().requirements().len(), 0);
        }
        let denied = super::canonical_planning_test_document(&format!(
            "@src := test://a/frame{{:read(n)}}\n{prefix}answer := @src/n + @src/other + port"
        ));
        let error = compiler
            .compile_document_artifact_with_inputs(&denied, &supplied, &external)
            .err()
            .expect("ungranted observation");
        assert!(error.display_message().contains("other"), "{error:?}");
        assert_eq!(sensor.planned.load(SeqCst), 0);
        assert_eq!(sensor.reads.load(SeqCst), 0);
    }
}

#[test]
fn explicit_inputs_project_defaults_without_freezing_live_observations() {
    use crate::RuntimeHostInputValue::F64;
    use std::collections::{BTreeMap, BTreeSet};
    for options in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "distance<m> := 1\n"] {
            let sensor = Sensor::default();
            let mut compiler = RuntimeBuilder::new()
                .function_catalog(mech_stdlib::source_native_plan_catalog())
                .resource_provider(Box::new(sensor.clone()))
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options);
            let source = format!(
                "@src := test://a/frame{{:read(n)}}\n{prefix}answer := @src/n + port\nanswer"
            );
            let doc = super::canonical_planning_test_document(&source);
            let supplied = BTreeMap::from([("port".to_owned(), F64(2.))]);
            let product = compiler
                .compile_document_artifact_with_inputs(&doc, &supplied, &BTreeSet::new())
                .unwrap();
            assert_eq!(sensor.planned.swap(0, SeqCst), 1);
            assert_eq!(sensor.reads.load(SeqCst), 0);
            assert_eq!(product.artifact().requirements().len(), 1);
            let bytes = super::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
            let (mut rt, live) = sensor_runtime(None);
            rt.set_graph_optimizations(options);
            rt.load_bytecode_program(&bytes, Volatile).unwrap();
            for sample in [40., 7.] {
                deliver(&mut rt, &live, sample).unwrap();
                assert_eq!(value(&rt, "result"), sample + 2.);
            }
            let values = compiler
                .evaluate_static_document_symbols_with_inputs(&doc, &supplied, &["answer"])
                .unwrap();
            assert_eq!(values["answer"], F64(3.));
            assert_eq!(sensor.planned.swap(0, SeqCst), 1);

            let external = BTreeSet::from(["port".to_owned()]);
            for term in ["1.0", "@src/n"] {
                let doc = super::canonical_planning_test_document(&format!(
                    "@src := test://a/frame{{:read(n<f64>)}}\n{prefix}port := @src/n + 2.0\nanswer := port + {term}\nanswer"
                ));
                let (product, defaults) = compiler
                    .compile_document_artifact_with_input_initializers(
                        &doc,
                        &BTreeMap::new(),
                        &external,
                    )
                    .unwrap();
                assert_eq!(defaults["port"], F64(3.));
                assert_eq!(product.artifact().inputs().len(), 1);
                assert_eq!(
                    product.artifact().requirements().len(),
                    usize::from(term == "@src/n")
                );
                assert_eq!(sensor.planned.swap(0, SeqCst), 1);
                assert_eq!(sensor.reads.load(SeqCst), 0);
            }
        }
    }
}

#[test]
fn checked_explicit_inputs_preserve_only_live_observation_units() {
    use crate::RuntimeHostInputValue::F64;
    use std::collections::{BTreeMap, BTreeSet};
    let sensor = Sensor::default();
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .resource_provider(Box::new(sensor.clone()))
        .build_compiler()
        .unwrap();
    let supplied = BTreeMap::from([("port".to_owned(), F64(40.))]);
    let doc = super::canonical_planning_test_document(
        "@src := test://a/frame{:read(n<m_f64>)}\nanswer := port + 2.0\ndistance := @src/n + 1<m_f64>\ndistance",
    );
    let product = compiler
        .compile_document_artifact_with_inputs(&doc, &supplied, &BTreeSet::new())
        .unwrap();
    let bytes = super::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
    let artifact = super::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let report = crate::preflight_artifact_resource_schemas(&artifact, |site| {
        let key = artifact
            .slot_unit_key(site.observation_output.unwrap())
            .unwrap();
        assert_eq!(
            artifact.slot_unit_key(artifact.outputs()[0].source),
            Some(key)
        );
        Ok(crate::ResourceSchemaPreflight::Validated)
    })
    .unwrap();
    assert_eq!(report.resources.len(), 1);
    assert_eq!(sensor.planned.swap(0, SeqCst), 1);
    let values = compiler
        .evaluate_static_document_symbols_with_inputs(&doc, &supplied, &["answer"])
        .unwrap();
    assert_eq!(values["answer"], F64(42.));
    assert!(
        compiler
            .evaluate_static_document_symbols_with_inputs(&doc, &supplied, &["distance"])
            .is_err()
    );
    // The unrelated observation has a declared schema. Neither its
    // discarded projection nor an inadmissible host port needs a sample.
    assert_eq!(sensor.planned.load(SeqCst), 0);
    assert_eq!(sensor.reads.load(SeqCst), 0);
}

#[test]
fn checked_explicit_inputs_refuse_effects_before_inferred_observations() {
    use std::collections::{BTreeMap, BTreeSet};
    let sensor = Sensor::default();
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .resource_provider(Box::new(sensor.clone()))
        .build_compiler()
        .unwrap();
    for prefix in ["", "distance<m> := 1\n"] {
        for body in [
            "~total<f64> := 5\n~> tick {\n  total = total + @src/n\n}",
            "@sink := test://a/frame{:write(m<f64>)}\n@sink/m <- @src/n",
            "+> missing/{value}\nanswer := @src/n",
        ] {
            let doc = super::canonical_planning_test_document(&format!(
                "@src := test://a/frame{{:read(n)}}\n{prefix}{body}"
            ));
            assert!(
                compiler
                    .compile_document_artifact_with_inputs(&doc, &BTreeMap::new(), &BTreeSet::new())
                    .is_err(),
                "{body}"
            );
            assert_eq!(sensor.planned.load(SeqCst), 0, "{body}");
            assert_eq!(sensor.reads.load(SeqCst), 0, "{body}");
        }
    }
}

#[test]
fn unused_machine_input_declarations_do_not_publish_ports() {
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .build_compiler()
        .unwrap();
    let machine = "#Reads() => <u8>\n  | :Start\n  | :Later.\n#Reads() -> :Start\n  :Start\n    => signal\n    ~> :Later\n  :Later => signal<u8>.";
    for (tail, used) in [("1", false), ("#Reads()", true)] {
        let document = super::canonical_planning_test_document(&format!("{machine}\n{tail}\n"));
        let product = compiler.compile_document(&document).unwrap();
        assert_eq!(product.artifact().inputs().len(), usize::from(used));
        if used {
            assert_eq!(
                product.artifact().inputs()[0].name,
                mech_engine::encode_source_input_name("signal")
            );
        }
    }
}

#[test]
fn checked_explicit_inputs_reject_unsupported_ports_before_provider_access() {
    use crate::RuntimeHostInputValue::F32;
    use std::collections::{BTreeMap, BTreeSet};
    let sensor = Sensor::default();
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .resource_provider(Box::new(sensor.clone()))
        .build_compiler()
        .unwrap();
    let supplied = BTreeMap::from([("port".to_owned(), F32(1.))]);
    let none = BTreeMap::new();
    let external = BTreeSet::from(["port".to_owned()]);
    for (body, inputs) in [
        ("answer := 2f32", &supplied),
        ("~port := 0f32\nport", &none),
        ("port<m> := 1\nport", &none),
        (
            "@src := test://a/frame{:read(n)}\nanswer := @src/other + port",
            &supplied,
        ),
    ] {
        let doc = super::canonical_planning_test_document(&format!("distance<m> := 1\n{body}"));
        assert!(
            compiler
                .compile_document_artifact_with_inputs(&doc, inputs, &external)
                .is_err(),
            "{body}"
        );
        assert_eq!(sensor.planned.load(SeqCst), 0);
        assert_eq!(sensor.reads.load(SeqCst), 0);
    }
    let doc =
        super::canonical_planning_test_document("distance<m> := 1\nnext := port + 2f32\ndistance");
    for name in ["distance", "result"] {
        assert!(
            compiler
                .evaluate_static_document_symbols_with_inputs(&doc, &supplied, &[name])
                .is_err(),
            "{name}"
        );
    }
    let values = compiler
        .evaluate_static_document_symbols_with_inputs(&doc, &supplied, &["next"])
        .unwrap();
    assert_eq!(values["next"], F32(3.));
    let doc = super::canonical_planning_test_document(
        "distance<m> := 1\nresult := port + 2f32\ndistance",
    );
    let values = compiler
        .evaluate_static_document_symbols_with_inputs(&doc, &supplied, &["result"])
        .unwrap();
    assert_eq!(values["result"], F32(3.));
}

#[test]
fn checked_host_observation_preserves_the_provider_scalar() {
    let source = "@typed := test://typed/value{:read(data)}\ndistance<m> := 1\nsample := @typed/data\nsample";
    for planned in [
        ValueCell::from_exact(0.25f32).unwrap().snapshot().unwrap(),
        ValueCell::from_exact(u64::MAX).unwrap().snapshot().unwrap(),
        ValueCell::from_exact(true).unwrap().snapshot().unwrap(),
    ] {
        let product = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .resource_provider(Box::new(super::TypedObservationProvider {
                planned: planned.clone(),
            }))
            .build_compiler()
            .unwrap()
            .compile_source(source)
            .unwrap();
        let artifact = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
        let report = crate::preflight_artifact_resource_schemas(&artifact, |site| {
            assert_eq!(site.request.context_name, "value");
            crate::validate_artifact_resource_read_schema(&artifact, &site, &planned)?;
            Ok(crate::ResourceSchemaPreflight::Validated)
        })
        .unwrap();
        assert_eq!(report.resources.len(), 1);
    }
}

#[test]
fn checked_host_observation_reuses_only_the_inferred_plan_at_write_preflight() {
    let sensor = Sensor::default();
    let trace = Arc::new(std::sync::Mutex::new(super::ProductSceneTrace::default()));
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::new(sensor.clone()))
        .resource_provider(Box::new(super::ProductSceneProvider {
            trace: trace.clone(),
            contract: super::ProductSceneContract::AtMostOnce,
            prepare_delay: std::time::Duration::ZERO,
        }))
        .build_compiler()
        .unwrap();
    let source = r#"
@src := test://a/frame{:read(m<f64>), :read(n)}
@scene := scene://orbit/frame{:write(points<[f64]:1,2>)}
answer := @src/m + @src/n
@scene/points <- [answer answer]
answer
"#;
    let product = compiler.compile_source(source).unwrap();
    assert_eq!(product.artifact().requirements().len(), 3);
    // n supplied the inferred schema. m still needs provider validation.
    assert_eq!(sensor.planned.load(SeqCst), 2);
    assert_eq!(sensor.reads.load(SeqCst), 0);
    assert_eq!(trace.lock().unwrap().preparations, 0);
}

const TURN: &str = r#"
@src := test://a/frame{:read(n<f64>)}
~total<f64> := 5
~> tick {
  total = (total + @src/n) / @src/n
}
"#;

#[test]
fn host_observation_schema_survives_an_unrelated_quantity() {
    use mech_core::{ApplicationRequirement, ResourceDelivery, ResourceIntent};

    for options in [Optimizations::NONE, Optimizations::ALL] {
        for extra in ["", "distance<m> := 1\n"] {
            let planning = Sensor::default();
            let mut compiler = RuntimeBuilder::new()
                .function_catalog(mech_stdlib::source_catalog())
                .resource_provider(Box::new(planning.clone()))
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options);
            let source = format!(
                "@src := test://a/frame{{:read(n)}}\n{extra}answer := @src/n + 1.0\nanswer"
            );
            let product = compiler
                .compile_source(&source)
                .unwrap_or_else(|e| panic!("{source}: {e:?}"));
            assert_eq!(planning.planned.load(SeqCst), 1);
            assert_eq!(planning.reads.load(SeqCst), 0);
            let decoded = super::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
            assert_eq!(decoded.requirements(), product.artifact().requirements());
            let requirements = decoded.requirements();
            assert_eq!(requirements.len(), 1);
            assert!(requirements.iter().any(|(_, req)| matches!(req,
                ApplicationRequirement::Resource(r) if r.base_uri == "test://a/frame"
                    && r.path == "n" && r.operation == "read"
                    && r.intent == ResourceIntent::Read && r.delivery == ResourceDelivery::Live
            )));

            // The representative was 1.0. Only the admitted live value can give 42.
            let (mut rt, sensor) = sensor_runtime(None);
            rt.set_graph_optimizations(options);
            rt.load_bytecode_program(product.bytecode(), Volatile)
                .unwrap();
            deliver(&mut rt, &sensor, 41.0).unwrap();
            assert_eq!(value(&rt, "result"), 42.0);
            assert_eq!(sensor.reads.load(SeqCst), 1);

            // Reject the second access before even planning the first one.
            planning.planned.store(0, SeqCst);
            let denied = source.replace(" + 1.0", " + @src/other");
            let error = compiler.compile_source(&denied).err().expect("denied path");
            let message = error.display_message();
            assert!(
                message.contains("@src") && message.contains("other"),
                "{message}"
            );
            assert_eq!(planning.planned.load(SeqCst), 0);
            assert_eq!(planning.reads.load(SeqCst), 0);
        }
    }
}

#[test]
fn finite_use_changes_block_observation_before_provider_access() {
    use std::sync::atomic::AtomicBool;
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let planning = Sensor::default();
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .resource_provider(Box::new(planning.clone()))
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt);
        let product = compiler.compile_source_artifact(TURN).unwrap();
        assert_eq!(planning.planned.load(SeqCst), 0);
        assert_eq!(planning.reads.load(SeqCst), 0);
        let bytes = super::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for route in ["source", "artifact", "bytecode"] {
            let load = |rt: &mut MechRuntime| {
                rt.set_graph_optimizations(opt);
                match route {
                    "source" => rt.load_source_program(TURN, Volatile),
                    "artifact" => rt.load_compiled_program(product.artifact().clone(), Volatile),
                    _ => rt.load_bytecode_program(&bytes, Volatile),
                }
            };
            let (mut denied, sensor) = sensor_runtime(Some(5));
            let error = load(&mut denied).unwrap_err();
            assert!(
                error.kind_message().contains("finite-use capabilities"),
                "{error:?}"
            );
            assert_eq!(sensor.planned.load(SeqCst), 0);
            assert_eq!(sensor.reads.load(SeqCst), 0);

            let (mut rt, sensor) = sensor_runtime(None);
            rt.revoke_capability(CapabilityId(410)).unwrap();
            let finite = Arc::new(AtomicBool::new(false));
            rt.grant_capability(Arc::new(super::MutableResidentCapability {
                capability: BasicCapability::from_keys(
                    CapabilityId(411),
                    rt.runtime_context().unwrap().subject,
                    "test://a/frame/n",
                    ["read"],
                ),
                enabled: Arc::new(AtomicBool::new(true)),
                finite: finite.clone(),
            }))
            .unwrap();
            load(&mut rt).unwrap();
            sample_then_step(&mut rt, &sensor, 2.).unwrap();
            assert_eq!(value(&rt, "total"), 3.5);
            finite.store(true, SeqCst);
            for _ in 0..2 {
                let error = sample_then_step(&mut rt, &sensor, 1.).unwrap_err();
                assert!(
                    error.kind_message().contains("finite-use capabilities"),
                    "{error:?}"
                );
                assert_eq!(sensor.planned.load(SeqCst), 0);
                assert_eq!(sensor.reads.load(SeqCst), 1);
                assert_eq!(value(&rt, "total"), 3.5);
            }
            finite.store(false, SeqCst);
            sample_then_step(&mut rt, &sensor, 1.).unwrap();
            assert_eq!(sensor.reads.load(SeqCst), 2);
            assert_eq!(value(&rt, "total"), 4.5);
        }
    }
}

#[test]
fn lazy_samples_rollback_retry_and_admission() {
    let (mut limited, sensor) = sensor_runtime(Some(5));
    assert!(limited.load_source_program(TURN, Volatile).is_err());
    assert_eq!(sensor.planned.load(SeqCst), 0);
    assert_eq!(sensor.reads.load(SeqCst), 0);

    for opt in [false, true] {
        let (mut runtime, sensor) = sensor_runtime(None);
        runtime.set_graph_optimizations(if opt {
            Optimizations::ALL
        } else {
            Optimizations::NONE
        });
        runtime.load_source_program(TURN, Volatile).unwrap();
        // The declared observation schema supplies the plan without a sample.
        assert_eq!(sensor.planned.load(SeqCst), 0);
        assert_eq!(sensor.reads.load(SeqCst), 0);
        let before = runtime.program_execution_info().clone();
        for (i, (sample, expected, success)) in [
            (0.0f64, 5., false),
            (2., 3.5, true),
            (-0.0, 3.5, false),
            (1., 4.5, true),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(
                sample_then_step(&mut runtime, &sensor, sample).is_ok(),
                success
            );
            assert_eq!(sensor.reads.load(SeqCst), i + 1);
            assert_eq!(value(&runtime, "total"), expected);
        }
        assert_eq!(
            runtime.program_execution_info().resident_rejected_turns,
            before.resident_rejected_turns + 2
        );
        assert_eq!(
            runtime.program_execution_info().resident_accepted_turns,
            before.resident_accepted_turns + 2
        );
    }
}

fn retained(source: &str) -> crate::SourceDocument {
    crate::SourceDocument::parse_resolved(
        "memory:example.mec",
        mech_syntax::document::Revision(29),
        source,
        Default::default(),
    )
    .unwrap()
}

#[test]
fn retained_compilation_and_loading_report_the_same_repeated_name() {
    let source = "count := 1\ncount := 2\n";
    let doc = retained(source);
    let compiler = RuntimeBuilder::new().build_compiler().unwrap();
    let mut runtime = RuntimeBuilder::new().build().unwrap();
    for error in [
        compiler.compile_executable(&doc, false).err().unwrap(),
        runtime.load_document_program(&doc, Volatile).err().unwrap(),
    ] {
        let failure = error
            .kind_as::<crate::CanonicalProgramCompilationError>()
            .expect("source compilation failed");
        let diagnostic = failure.diagnostic.as_ref().expect("retained diagnostic");
        assert_eq!(diagnostic.code, "source-semantics/variable-already-defined");
        assert_eq!(diagnostic.anchor.document, doc.source().document());
        assert_eq!(diagnostic.anchor.revision, doc.source().revision());
        let start = source.rfind("count").unwrap() as u32;
        assert_eq!(diagnostic.anchor.range.start.0, start);
        assert_eq!(diagnostic.anchor.range.end.0, start + 5);
        assert_eq!(diagnostic.to_string(), error.display_message());
    }
    assert!(runtime.program_execution_info().program_revision.is_none());
}

#[test]
fn one_retained_revision_feeds_compiler_interactive_and_production_loaders() {
    let source = "a<m_f64> := 0.5\nb<ft_f64> := 1\ny<cm_f64> := a + b";
    let doc = retained(source);
    assert!(doc.is_strictly_clean());
    let compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .build_compiler()
        .unwrap();
    for optimized in [true, false] {
        for route in 0..5 {
            let mut runtime = RuntimeBuilder::new()
                .function_catalog(mech_stdlib::source_catalog())
                .build()
                .unwrap();
            runtime.set_graph_optimizations(if optimized {
                Optimizations::ALL
            } else {
                Optimizations::NONE
            });
            match route {
                0 => runtime.load_document_program(&doc, Volatile),
                1 => runtime.load_interactive_document_program(&doc, Volatile),
                2 => runtime.load_source_program(source, Volatile),
                3 => runtime.load_interactive_source_program(source, Volatile),
                _ => runtime
                    .load_executable(compiler.compile_executable(&doc, false).unwrap(), Volatile),
            }
            .unwrap();
            assert_eq!(value(&runtime, "result").to_bits(), 0x40541eb851eb851f);
        }
    }
    for invalid in ["<bad> := <no-writes(string)>", "x<u8> := 1\ny<"] {
        let doc = retained(invalid);
        assert!(
            compiler.compile_executable(&doc, false).is_err(),
            "{invalid}"
        );
        let mut runtime = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .build()
            .unwrap();
        assert!(runtime.load_document_program(&doc, Volatile).is_err());
        assert!(runtime.load_source_program(invalid, Volatile).is_err());
        assert!(runtime.program_execution_info().program_revision.is_none());
    }
}

#[test]
fn executable_rechecks_its_activating_hosts_grants() {
    let compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::<Sensor>::default())
        .build_compiler()
        .unwrap();
    let doc = retained(TURN);
    let mut denied = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::<Sensor>::default())
        .input_driver(super::ResidentTestInputDriver)
        .build()
        .unwrap();
    assert!(
        denied
            .load_executable(compiler.compile_executable(&doc, false).unwrap(), Volatile)
            .is_err()
    );
    let (mut allowed, sensor) = sensor_runtime(None);
    allowed
        .load_executable(compiler.compile_executable(&doc, false).unwrap(), Volatile)
        .unwrap();
    sample_then_step(&mut allowed, &sensor, 2.0).unwrap();
    assert_eq!(value(&allowed, "total"), 3.5);
    assert_eq!(sensor.reads.load(SeqCst), 1);
}

#[test]
fn retained_resolver_keeps_kind_and_value_exports_distinct() {
    use crate::{SourceRequest, SourceResolver};
    let resolver = InMemorySourceResolver::new().with_string(
        "./relay.mec",
        include_str!("../../../../../../examples/draft16/relay.mec"),
    );
    let relay = resolver
        .resolve(&SourceRequest::new("./relay.mec"))
        .unwrap()
        .unwrap()
        .admit_canonical_document()
        .unwrap();
    assert!(relay.source_document().unwrap().is_strictly_clean());
    assert!(
        relay
            .exports
            .iter()
            .any(|export| export.name == "<limited>")
    );
    assert!(!relay.exports.iter().any(|export| export.name == "limited"));
    let doc = retained(include_str!(
        "../../../../../../examples/draft16/gps-imu.mec"
    ));
    assert!(doc.is_strictly_clean());
}

#[test]
fn typed_literals_and_mixed_statements_cannot_bypass_checking() {
    for optimized in [true, false] {
        for source in ["x := 1u64 + 0.5<f64>", "x := 1.0 / 0.0\ny := [1 2]"] {
            let mut runtime = RuntimeBuilder::new()
                .function_catalog(mech_stdlib::source_catalog())
                .build()
                .unwrap();
            runtime.set_graph_optimizations(if optimized {
                Optimizations::ALL
            } else {
                Optimizations::NONE
            });
            assert!(
                runtime.load_source_program(source, Volatile).is_err(),
                "{source}"
            );
        }
        let mut runtime = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .build()
            .unwrap();
        runtime.set_graph_optimizations(if optimized {
            Optimizations::ALL
        } else {
            Optimizations::NONE
        });
        runtime
            .load_source_program("x := 1<m_f64>", Volatile)
            .unwrap();
        assert_eq!(value(&runtime, "result"), 1.0);
    }
}

#[test]
fn detached_artifact_preserves_interactive_projection() {
    let doc = retained("x := 2\ny := 3\nx + y");
    let builder = || {
        RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .function_catalog(mech_stdlib::source_catalog())
    };
    let compiler = builder().build_compiler().unwrap();
    let mut runtime = builder().build().unwrap();
    let result = runtime
        .load_executable(compiler.compile_executable(&doc, true).unwrap(), Volatile)
        .unwrap();
    assert_eq!(result.initial_value.to_string(), "5");
    runtime.unload_active_program().unwrap();
}

#[test]
fn typed_state_reload_rechecks_refinement_before_preserving_a_version() {
    use crate::ResidentDurabilityPolicy::Retained;
    use mech_engine::draft16::Optimizations;
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let load = |hi: u32, init: u32, decoded: bool| {
            let source = format!("~v<m_u32:0..={hi}> := {init}\n~> tick {{ v += 30<m> }}\nv");
            let builder = || RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog());
            let mut rt = builder().build().unwrap();
            rt.set_graph_optimizations(options);
            if decoded {
                let product = builder()
                    .build_compiler()
                    .unwrap()
                    .with_graph_optimizations(options)
                    .compile_source_artifact(&source)
                    .unwrap();
                let bytes =
                    mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
                rt.load_bytecode_program(&bytes, Retained).unwrap();
            } else {
                rt.load_source_program(&source, Retained).unwrap();
            }
            rt
        };
        for decoded in [false, true] {
            let mut previous = load(100, 20, decoded);
            previous.step_active_program().unwrap();
            previous.step_active_program().unwrap();
            assert!(matches!(
                previous.root_symbol_value("v").unwrap().value().data(),
                ValueData::U32(80)
            ));
            for (hi, want) in [(100, 80), (50, 20)] {
                let mut replacement = load(hi, 20, !decoded);
                replacement
                    .preserve_compatible_resident_state_from(
                        &previous,
                        &std::collections::BTreeSet::new(),
                    )
                    .unwrap();
                assert!(
                    matches!(replacement.root_symbol_value("v").unwrap().value().data(),ValueData::U32(n) if *n==want)
                );
            }
        }
    }
}

#[test]
fn local_conversions_preserve_scope_ownership_and_shape() {
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .build_compiler()
        .unwrap();
    for body in [
        "distance<m> := 1\ndistance<f64>",
        "<ticket!> ::= <u64>\nowner := ticket(1u64)\nowner<u64>",
        "row := [1.0 2.0]\nrow<[i32]:2,1>",
        "hidden := 1f32\nbad(x<f32>) => <f64> := hidden<f64>.\nbad(2f32)",
        "alias := port<f32>\nport<f64>",
    ] {
        let document = super::canonical_planning_test_document(body);
        assert!(compiler.compile_document(&document).is_err(), "{body}");
    }
    let document = super::canonical_planning_test_document("port := 1f32\nport<f64>");
    let external = std::collections::BTreeSet::from(["port".to_owned()]);
    assert!(
        compiler
            .compile_document_artifact_with_inputs(
                &document,
                &std::collections::BTreeMap::new(),
                &external
            )
            .is_err()
    );
}
