//! Compute sample schemas derive from the compiled region.
#![cfg(all(
    feature = "full_source",
    feature = "resident-routing-source",
    feature = "compute"
))]

use mech_runtime::RuntimeBuilder;

#[test]
fn canonical_mixed_sample_read_is_planned_without_a_compute_provider() {
    let source = "@compute := compute://worker/kernel{:write(turn), :read(sample/result)}\n@compute/turn <- 1\nanswer := @compute/sample/result\nanswer\n\ncalculation @compute\n-------------------\n~counter := 0f32\ncounter += 1f32\ncounter\n";
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    let mixed = compiler.compile_mixed_source(source).unwrap();
    assert_eq!(mixed.compute.interface.outputs.len(), 1);
    assert_eq!(mixed.compute.interface.outputs[0].name.as_ref(), "result");
    assert!(mixed.compute.interface.outputs[0].dimensions.is_empty());
}

#[test]
fn mixed_compute_projection_inherits_document_kind_declarations() {
    let source = "<amount> := <f32>\n@compute := compute://worker/kernel{:write(turn), :read(sample/value)}\n@compute/turn <- 1\nanswer := @compute/sample/value\nanswer\n\ncalculation @compute\n-------------------\n~value<amount> := 0f32\nvalue += 1f32\nvalue\n";
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    let mixed = compiler
        .compile_mixed_source(source)
        .expect("the compute and initializer projections inherit the document alias");
    assert_eq!(mixed.compute.interface.outputs.len(), 1);
}

#[test]
fn mixed_coordinator_projection_inherits_compute_kind_declarations() {
    let source = "@compute := compute://worker/kernel{:write(turn), :read(sample/value)}\n@compute/turn <- 1\nanswer<amount> := @compute/sample/value\nanswer\n\ncalculation @compute\n-------------------\n<amount> := <f32>\n~value<amount> := 0f32\nvalue += 1f32\nvalue\n";
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    let mixed = compiler
        .compile_mixed_source(source)
        .expect("the coordinator sees the kind declared in the compute section");
    assert_eq!(mixed.compute.interface.outputs.len(), 1);
}

#[cfg(feature = "compiler")]
fn compile_mixed_dependency(
    producer: &str,
    transitive: bool,
) -> mech_core::MResult<mech_runtime::MixedProgramCompilation> {
    use mech_runtime::{InMemorySourceResolver, ModuleBuildOptions, SourceRequest};

    let root = r#"+> ./dep.mec
@compute := compute://worker/kernel{:write(input/x), :write(turn)}
@compute/input/x <- dep/value * 2f32
@compute/turn <- 1

calculation @compute
-------------------
x<f32> := dep/value
result := x + dep/value
result
"#;
    let mut resolver = InMemorySourceResolver::new();
    resolver.insert_canonical_string("main.mec", root)?;
    if transitive {
        resolver.insert_canonical_string("leaf.mec", producer)?;
        resolver.insert_canonical_string(
            "dep.mec",
            "+> ./leaf.mec\nvalue := leaf/value + 1f32\n<+ value\n",
        )?;
    } else {
        resolver.insert_canonical_string("dep.mec", producer)?;
    }
    RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .source_resolver(resolver)
        .build_compiler()?
        .compile_canonical_mixed_root(
            SourceRequest::new("main.mec"),
            ModuleBuildOptions::new("test", "v0.4", "native", &["compute"], &[]),
        )
}

#[cfg(feature = "compiler")]
#[test]
fn mixed_dependency_keeps_scalar_exports_across_private_quantities() {
    use mech_compute::ComputeValue::ScalarF32;

    for (transitive, path, expected) in [
        (false, "memory:dep.mec", 2.0),
        (true, "memory:leaf.mec", 3.0),
    ] {
        for prefix in ["", "tag<m> := 1\n"] {
            let producer = format!("{prefix}value := 2f32\n<+ value\n");
            let mixed = compile_mixed_dependency(&producer, transitive).unwrap();
            assert_eq!(
                mixed.source_dependencies[path],
                mech_core::hash_str(&producer)
            );
            let port = mixed.compute.interface.input_named("x").unwrap();
            assert_eq!(
                mixed.compute.initializers.get(port.id),
                Some(&ScalarF32(expected))
            );
            assert_eq!(mixed.activation_inputs["x"], ScalarF32(2.0 * expected));
        }
    }
}

#[cfg(feature = "compiler")]
#[test]
fn mixed_dependency_rejects_erasing_an_exported_quantity() {
    // The representation agrees with the compute port, but its dimension does not.
    let error = compile_mixed_dependency("value<m_f32> := 2\n<+ value\n", false).unwrap_err();
    let message = error.display_message();
    assert!(
        message.contains("value") && (message.contains("quantity") || message.contains("unit")),
        "{error:?}"
    );
}

fn document(path: &str, compute: &str) -> String {
    format!(
        "@compute := compute://worker/kernel{{:write(turn), :read({path})}}\n@compute/turn <- 1\nanswer := @compute/{path}\nanswer\n\ncalculation @compute\n-------------------\n~counter := {compute}\ncounter += {compute}\ncounter\n"
    )
}

fn answer_schema(artifact: &mech_engine::ProgramArtifact) -> &mech_core::Schema {
    let output = artifact
        .outputs()
        .iter()
        .find(|output| {
            output
                .interactive_binding
                .as_ref()
                .is_some_and(|binding| binding.lexical_name == "answer")
        })
        .expect("coordinator exposes the sampled answer");
    artifact.schemas().get(output.schema).unwrap()
}

fn assert_answer_schema(artifact: &mech_engine::ProgramArtifact, expected: &mech_core::SchemaBody) {
    assert_eq!(answer_schema(artifact).body(), expected);
}

#[test]
fn canonical_mixed_sample_shapes_survive_bytecode() {
    use mech_runtime::RuntimeHostInputValue;
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    for (body, dimensions) in [
        ("1f32", vec![]),
        ("[1f32 2f32 3f32]", vec![1, 3]),
        ("[1f32 2f32 3f32; 4f32 5f32 6f32]", vec![2, 3]),
    ] {
        let mixed = compiler
            .compile_mixed_source(&document("sample/result", body))
            .unwrap();
        assert_eq!(
            mixed.compute.interface.outputs[0].dimensions.as_ref(),
            dimensions.as_slice()
        );
        // Compute ports have concrete geometry, but the observation schema
        // retains the host value's declared dimension lifetimes and bounds.
        // Do not freeze a planning representative into constant dimensions.
        let sample = if dimensions.is_empty() {
            RuntimeHostInputValue::F64(7.25)
        } else {
            RuntimeHostInputValue::F64Matrix {
                rows: usize::try_from(dimensions[0]).unwrap(),
                columns: usize::try_from(dimensions[1]).unwrap(),
                values: (0..dimensions.iter().product::<u64>())
                    .map(|index| index as f64 + 0.25)
                    .collect(),
            }
        }
        .into_value()
        .unwrap();
        let schemas = sample.schemas().unwrap();
        sample.validate_against(&schemas).unwrap();
        let expected = schemas.get(sample.schema()).unwrap();
        let artifact = mixed.coordinator.artifact();
        let encoded = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
        for candidate in [artifact, &decoded] {
            let actual = answer_schema(candidate);
            assert_eq!(actual, expected);
            assert_eq!(actual.key(), sample.schema_key());
            assert_eq!(
                actual
                    .instantiate_shape(
                        sample
                            .shape()
                            .parameter_values()
                            .to_vec()
                            .into_boxed_slice(),
                    )
                    .unwrap(),
                *sample.shape()
            );
        }
    }
}

#[test]
fn canonical_mixed_telemetry_uses_its_declared_types() {
    use mech_core::{FloatWidth, SchemaBody};
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    for path in [
        "backend",
        "last-fault",
        "turns",
        "dispatch-ms",
        "fault-count",
    ] {
        let mixed = compiler
            .compile_mixed_source(&document(path, "1f32"))
            .unwrap();
        let expected = if matches!(path, "backend" | "last-fault") {
            SchemaBody::String
        } else {
            SchemaBody::FloatingPoint(FloatWidth::W64)
        };
        assert_answer_schema(mixed.coordinator.artifact(), &expected);
    }
}

#[test]
fn canonical_mixed_unknown_compute_reads_reject_at_the_interface() {
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    for (path, message) in [
        (
            "sample/missing",
            "source-semantics/unknown-published-binding: document does not define requested output missing",
        ),
        ("unknown", "unknown compute telemetry path `unknown`"),
    ] {
        let error = compiler
            .compile_mixed_source(&document(path, "1f32"))
            .err()
            .expect("invalid interface path must fail");
        assert!(format!("{error:?}").contains(message), "{error:?}");
    }
}

#[test]
fn canonical_mixed_validates_unread_declared_telemetry_paths() {
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    let source = "@compute := compute://worker/kernel{:write(turn), :read(unknown)}\n@compute/turn <- 1\n42\n\ncalculation @compute\n-------------------\n~counter := 0f32\ncounter += 1f32\ncounter\n";
    let error = compiler
        .compile_mixed_source(source)
        .err()
        .expect("an invalid declared telemetry path must fail without a read expression");
    assert!(
        format!("{error:?}").contains("unknown compute telemetry path `unknown`"),
        "{error:?}"
    );
}

#[derive(Debug)]
struct OrdinaryProvider(std::sync::Arc<std::sync::atomic::AtomicUsize>);
impl mech_runtime::RuntimeResourceProvider for OrdinaryProvider {
    fn scheme(&self) -> &str {
        "test"
    }
    fn base_uris(&self) -> Vec<String> {
        vec!["test://clock/value".to_owned()]
    }
    fn semantic_read_contract(&self) -> Option<&'static mech_core::OperationContractDeclaration> {
        Some(mech_runtime::resource_observation_contract())
    }
    fn plan_read(
        &self,
        request: mech_runtime::RuntimeResourceReadRequest,
    ) -> mech_core::MResult<mech_core::Value> {
        assert_eq!(request.base_uri, "test://clock/value");
        assert_eq!(request.path, "sample");
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        mech_core::ValueCell::from_exact(7.0_f64)?.snapshot()
    }
    fn read(
        &self,
        _: mech_runtime::RuntimeResourceReadRequest,
    ) -> mech_core::MResult<mech_core::Value> {
        panic!("compilation must not perform a live provider read")
    }
}

#[test]
fn canonical_mixed_keeps_ordinary_read_planning_in_its_provider() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let plans = Arc::new(AtomicUsize::new(0));
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .resource_provider(Box::new(OrdinaryProvider(plans.clone())))
        .build_compiler()
        .unwrap();
    let source = document("sample/result", "1f32")
        .replace("answer := @compute/sample/result", "@clock := test://clock/value{:read(sample)}\nclock := @clock/sample\nanswer := @compute/sample/result + clock");
    let mixed = compiler.compile_mixed_source(&source).unwrap();
    assert_eq!(plans.load(Ordering::SeqCst), 1);
    assert_answer_schema(
        mixed.coordinator.artifact(),
        &mech_core::SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
    );
}

fn read_resource_bases(artifact: &mech_engine::ProgramArtifact) -> Vec<String> {
    artifact
        .requirements()
        .iter()
        .filter_map(|(_, requirement)| match requirement {
            mech_core::ApplicationRequirement::Resource(request)
                if request.intent == mech_core::ResourceIntent::Read =>
            {
                Some(request.base_uri.clone())
            }
            _ => None,
        })
        .collect()
}

#[test]
fn canonical_mixed_binds_only_called_function_resource_reads() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    let source = |functions: &str, tail: &str| {
        format!(
            "@compute := compute://worker/kernel{{:write(turn), :read(sample/result)}}\n@clock := test://clock/value{{:read(sample)}}\n{functions}\n\n@compute/turn <- 1\n{tail}\n\ncalculation @compute\n-------------------\n~counter := 0f32\ncounter += 1f32\ncounter\n"
        )
    };

    // A provider grant cannot authorize an undeclared context input.
    let implicit = "peek() = out<f64> :=\n  out := (@compute/sample/result).\n\ntick() = out<f64> :=\n  out := (@clock/sample).";
    for tail in ["42", "answer := peek() + tick()\nanswer"] {
        let captured = source(implicit, tail);
        let plans = Arc::new(AtomicUsize::new(0));
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_native_plan_catalog())
            .resource_provider(Box::new(OrdinaryProvider(plans.clone())))
            .build_compiler()
            .unwrap();
        let error = compiler.compile_mixed_source(&captured).unwrap_err();
        assert!(
            error.display_message().contains("implicit-context-capture"),
            "{error:?}"
        );
        assert_eq!(plans.load(Ordering::SeqCst), 0);
    }
    let declared = "peek(@compute<@{:read(sample/result)}>) = out<f64> :=\n  out := (@compute/sample/result).\n\ntick(@clock<@{:read(sample)}>) = out<f64> :=\n  out := (@clock/sample).";
    let compile = |source: &str| {
        let plans = Arc::new(AtomicUsize::new(0));
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_native_plan_catalog())
            .resource_provider(Box::new(OrdinaryProvider(plans.clone())))
            .build_compiler()
            .unwrap();
        let result = compiler.compile_mixed_source(source);
        (result, plans.load(Ordering::SeqCst))
    };

    let (uncalled, planned) = compile(&source(declared, "42"));
    assert!(read_resource_bases(uncalled.unwrap().coordinator.artifact()).is_empty());
    assert_eq!(planned, 0, "a formal context name is not a provider");

    let sampled = source(
        "peek(reading<f64>) = out<f64> :=\n  out := reading.\n\ntick(reading<f64>) = out<f64> :=\n  out := reading.",
        "answer := peek(@compute/sample/result) + tick(@clock/sample)\nanswer",
    );
    let called = source(declared, "answer := peek(@compute) + tick(@clock)\nanswer");
    let forwarded = source(
        "peek(@clock<@{:read(sample/result)}>) = out<f64> :=\n  out := (@clock/sample/result).\n\ntick(@c<@{:read(sample)}>) = out<f64> :=\n  out := (@c/sample).\n\nrelay(offset<f64>, @sensor<@{:read(sample)}>) = out<f64> :=\n  out := tick(@sensor) + offset.",
        "answer := peek(@compute) + relay(1, @clock)\nanswer",
    );

    // The compute region is f32, but its sampled port has an f64 host schema.
    let typed = source(
        "peek(@p<@{:read(sample/result<f64>)}>) = out<f64> :=\n  out := (@p/sample/result).\n\ntick(@c<@{:read(sample<f64>)}>) = out<f64> :=\n  out := (@c/sample).",
        "answer := peek(@compute) + tick(@clock)\nanswer",
    );
    let repeated = source(
        declared,
        "answer := peek(@compute) + tick(@clock) + tick(@clock)\nanswer",
    );
    let named = forwarded.replace("relay(1, @clock)", "relay(sensor: @clock, offset: 1)");
    let piped = forwarded.replace("relay(1, @clock)", "1 |> relay(_, @clock)");
    let counted = forwarded.replace("relay(1, @clock)", "1 |2> relay(sensor: @clock, offset: _)");
    let invalid = forwarded.replace("relay(1, @clock)", "1 |> relay(1, _)");
    let (result, planned) = compile(&invalid);
    assert!(
        result
            .unwrap_err()
            .display_message()
            .contains("context-argument")
    );
    assert_eq!(planned, 0);
    for program in [
        sampled, called, forwarded, named, piped, counted, typed, repeated,
    ] {
        let (result, planned) = compile(&program);
        let called = result.unwrap_or_else(|err| panic!("{program}\n{err:?}"));
        assert_eq!(planned, 1);
        assert_eq!(
            read_resource_bases(called.coordinator.artifact()),
            vec![
                "compute://worker/kernel".to_owned(),
                "test://clock/value".to_owned(),
            ]
        );
        assert_answer_schema(
            called.coordinator.artifact(),
            &mech_core::SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
        );
    }

    for (param, target, plans) in [
        ("@{:read(sample<string>)}", "@clock/sample", 1),
        ("@{:read(sample/result<f32>)}", "@compute/sample/result", 0),
    ] {
        let (context, path) = target.split_once('/').unwrap();
        let program = source(
            &format!("read(@c<{param}>) = out<f64> :=\n  out := (@c/{path})."),
            &format!("answer := read({context})\nanswer"),
        );
        let (result, planned) = compile(&program);
        let error = result
            .err()
            .expect("parameter payload must match the provider schema");
        assert!(
            error.display_message().contains("context-payload"),
            "{program}\n{error:?}"
        );
        assert_eq!(planned, plans);
    }

    for (functions, call, diagnostic) in [
        (
            "read(@clock<@{:read(other)}>) = out<f64> :=\n  out := (@clock/sample).",
            "read(@clock)",
            "context-view",
        ),
        (
            "read(@c<@{:read(*)}>) = out<f64> :=\n  out := (@c/sample).",
            "read(@clock)",
            "context-view",
        ),
        (
            "read(@c<@{:read(sample)}>) = out<f64> :=\n  out := (@c/sample).",
            "read(@unknown)",
            "unknown context",
        ),
        (
            "read(@c<@{:read(sample)}>) = out<f64> :=\n  out := (@c/sample).",
            "read(1)",
            "context-argument",
        ),
        (
            "read(@c<@{:read(*)}>) = out<f64> :=\n  out := (@c/sample).\n\nrelay(@c<@{:read(sample)}>) = out<f64> :=\n  out := read(@c).",
            "relay(@clock)",
            "context-view",
        ),
        ("", "saved := (@clock)", "context-value"),
        (
            "escape(@c<@{:read(sample)}>) = out<f64> :=\n  out := (@c).",
            "escape(@clock)",
            "context-value",
        ),
    ] {
        // The earlier legal observation cannot lend its view to a different
        // occurrence or trigger planning before all arguments are checked.
        let program = source(functions, &format!("first := @clock/sample\n{call}"));
        let (result, planned) = compile(&program);
        let error = result.unwrap_err();
        assert!(
            error.display_message().contains(diagnostic),
            "{program}\n{error:?}"
        );
        assert_eq!(planned, 0);
    }
}

#[test]
fn canonical_mixed_tuple_sample_paths_publish_their_producer() {
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    for path in ["result.0", "result.1.0", "packed.0", "packed.1.0"] {
        let source = format!(
            "@compute := compute://worker/kernel{{:write(turn), :read(sample/{path})}}\n@compute/turn <- 1\nanswer := @compute/sample/{path}\nanswer\n\ncalculation @compute\n-------------------\n~counter := 0f32\ncounter += 1f32\npacked := (counter, (counter + 1f32, counter + 2f32))\npacked\n"
        );
        let mixed = compiler.compile_mixed_source(&source).unwrap();
        let names = |interface: &mech_compute::ComputeRegionInterface| {
            interface
                .outputs
                .iter()
                .map(|port| port.name.to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&mixed.compute.interface), vec![path]);
        let bytes =
            mech_engine::encode_program_artifact_bytecode_v1(&mixed.compute.artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        let decoded_interface = mech_compute::build_compute_region_interface(
            &decoded,
            decoded.compute_regions().first(),
        )
        .unwrap();
        assert_eq!(names(&decoded_interface), vec![path]);
        let bytes =
            mech_engine::encode_program_artifact_bytecode_v1(mixed.coordinator.artifact()).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        assert_answer_schema(
            &decoded,
            &mech_core::SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
        );
        assert_eq!(
            mixed.retained_outputs,
            std::collections::BTreeSet::from([path.to_owned()])
        );
        assert_answer_schema(
            mixed.coordinator.artifact(),
            &mech_core::SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
        );
    }
}

#[test]
fn canonical_mixed_retained_tuple_port_is_validated_even_without_a_read() {
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    for path in ["result.9", "result.1.9", "result.0.0", "result.01"] {
        let source = format!(
            "@compute := compute://worker/kernel{{:write(turn), :read(sample/{path})}}\n@compute/turn <- 1\n42\n\ncalculation @compute\n-------------------\n~counter := 0f32\ncounter += 1f32\n(counter, (counter + 1f32, counter + 2f32))\n"
        );
        let error = compiler
            .compile_mixed_source(&source)
            .err()
            .expect("an invalid retained port must fail even without a coordinator read");
        assert!(
            format!("{error:?}").contains(&format!("unknown sampled compute output `{path}`")),
            "{error:?}"
        );
    }
}

#[test]
fn mixed_compute_input_default_is_not_a_fact_about_the_live_denominator() {
    let source = r#"+> math
@particles := compute://particles/kernel{:write(input/force-point), :write(turn)}
@particles/input/force-point <- [10f32; 20f32]
@particles/turn <- 1

particle-field @compute
-------------------------------------------------------------------------------
force-point := [0f32; 0f32]
row := math/mod(1f32..=3f32, 4f32)
~matrix := [row; row + 3f32]
matrix = matrix + force-point + 0f32 / (force-point * 10000000000f32)
matrix'
"#;
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    let mixed = compiler.compile_mixed_source(source).unwrap();
    assert_eq!(mixed.compute.interface.inputs.len(), 1);
    let port = &mixed.compute.interface.inputs[0];
    assert_eq!(port.name.as_ref(), "force-point");
    let Some(mech_compute::ComputeValue::TensorF32 {
        values, dimensions, ..
    }) = mixed.compute.initializers.get(port.id)
    else {
        panic!("missing matrix default")
    };
    assert_eq!(dimensions.as_ref(), &[2, 1]);
    assert_eq!(values.as_ref(), &[0.0, 0.0]);

    // A truly closed expression must still fail at the operation.
    let bad = source.replace("force-point * 10000000000f32", "0f32");
    let err = compiler.compile_mixed_source(&bad).unwrap_err();
    assert!(
        format!("{err:?}").contains("source-semantics/zero-divisor"),
        "{err:?}"
    );
}

#[test]
fn mixed_compute_defaults_are_projected_in_dependency_order() {
    let source = r#"@compute := compute://worker/kernel{:write(input/base), :write(input/offset), :write(input/limit), :write(turn)}
@compute/input/base <- 2f32
@compute/input/offset <- 3f32
@compute/input/limit <- 4f32
@compute/turn <- 1

calculation @compute
-------------------
initial := 2f32 + 3f32
base := initial
offset := base
limit := offset * 2f32
~counter := 0f32
counter += base + offset + limit
counter
"#;
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    let mixed = compiler.compile_mixed_source(source).unwrap();
    let live = &mixed.compute;
    assert_eq!(live.interface.inputs.len(), 3);
    assert_eq!(live.interface.outputs.len(), 1);
    assert_eq!(live.initializers.iter().count(), 3);
    for port in &live.interface.inputs {
        let expected = match port.name.as_ref() {
            "base" | "offset" => 5.0,
            "limit" => 10.0,
            name => panic!("unrequested port {name}"),
        };
        assert_eq!(
            live.initializers.get(port.id),
            Some(&mech_compute::ComputeValue::ScalarF32(expected))
        );
    }
}
