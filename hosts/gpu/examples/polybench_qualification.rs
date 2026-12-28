//! Canonical numeric source qualification and checked-call timing driver.
//! The default keeps the PolyBench cache walk. `verified-warm` checks every
//! sample against an untimed call. `resident-check` publishes one untimed turn.
//! `resident-warm` times fresh turns and `compute-check` only tests lowering.
use mech_core::ReactiveInstanceId;
use mech_core::{
    FloatWidth, IntegerWidth, ManagedMemoryBudget, MemoryBudgetLimits, SchemaBody, Value,
    ValueDataDraft as Data,
    snapshot::{F32Bits, F64Bits, SnapshotValidationContext, ValueDraft},
};
use mech_engine::{
    CanonicalSourceFrontend, ProgramArtifact,
    resident::{ActivationFacts, CapturedValueInput, ResidentWorkLimits, activate},
};
use mech_gpu::native_artifact::{
    JitProgramArtifact, NativeExecutionLimits, NativeProgramExecutionLimits,
};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};
use serde_json::{Value as Json, json};
use std::{hint::black_box, time::Instant};

const MEMORY_CAP: u64 = 2 * 1024 * 1024 * 1024;
const WORK_CAP: u64 = 1_000_000_000_000_000;

fn err(e: impl std::fmt::Debug) -> String {
    format!("{e:?}")
}
fn numbers(data: &Data, out: &mut Vec<Json>) -> Result<(), String> {
    match data {
        Data::F32(v) => out.push(if v.to_f32().is_finite() {
            json!(f64::from(v.to_f32()))
        } else {
            json!(format!("{}", v.to_f32()))
        }),
        Data::F64(v) => out.push(if v.to_f64().is_finite() {
            json!(v.to_f64())
        } else {
            json!(format!("{}", v.to_f64()))
        }),
        Data::U64(v) => out.push(json!(v)),
        Data::I64(v) => out.push(json!(v)),
        Data::Matrix(v) | Data::Tuple(v) => {
            for x in v.iter() {
                numbers(x, out)?;
            }
        }
        _ => return Err(format!("unsupported output: {data:?}")),
    }
    Ok(())
}
// Large benchmark inputs arrive as little-endian rows. Avoid holding a JSON
// tree and a ValueDataDraft per scalar in addition to the packed snapshot.
fn read_cells<const N: usize, T>(
    file: std::fs::File,
    count: usize,
    convert: impl Fn([u8; N]) -> T,
) -> Result<Box<[T]>, String> {
    use std::io::Read;
    let bytes = count.checked_mul(N).ok_or("matrix byte count overflow")?;
    if file.metadata().map_err(err)?.len() != bytes as u64 {
        return Err("packed input length does not match the declared shape".into());
    }
    let mut reader = std::io::BufReader::with_capacity(256 * 1024, file);
    let mut out = Vec::new();
    out.try_reserve_exact(count).map_err(err)?;
    for _ in 0..count {
        let mut bytes = [0; N];
        reader.read_exact(&mut bytes).map_err(err)?;
        out.push(convert(bytes));
    }
    Ok(out.into_boxed_slice())
}

fn packed_input(
    artifact: &ProgramArtifact,
    id: mech_core::SchemaId,
    spec: &Json,
    path: &str,
) -> Result<Value, String> {
    let schema = artifact.schemas().get(id).ok_or("missing input schema")?;
    let dims: Vec<u64> = serde_json::from_value(spec["shape"].clone()).map_err(err)?;
    let shape = mech_core::shape_for_resolved_extents(schema, &dims).map_err(err)?;
    let count = dims
        .iter()
        .try_fold(1u64, |n, axis| n.checked_mul(*axis))
        .and_then(|n| usize::try_from(n).ok())
        .ok_or("matrix size overflow")?;
    let file = std::fs::File::open(path).map_err(err)?;
    let schemas = std::sync::Arc::new(artifact.schemas().clone());
    let SchemaBody::Matrix { element, .. } = schema.body() else {
        return Err("packed inputs must be matrices".into());
    };
    // Charge the destination width. The file's cell width is checked by
    // read_cells, including the widening conversion from u32 to f64.
    let cell_size = match element.as_ref() {
        SchemaBody::FloatingPoint(FloatWidth::W32)
        | SchemaBody::UnsignedInteger(IntegerWidth::W32) => 4,
        SchemaBody::FloatingPoint(FloatWidth::W64) => 8,
        _ => return Err("packed input requires u32, f32 or f64 elements".into()),
    };
    if count > MEMORY_CAP as usize / cell_size {
        return Err("packed matrix exceeds the driver memory budget".into());
    }
    match (element.as_ref(), spec["packed_le"].as_str()) {
        (SchemaBody::UnsignedInteger(IntegerWidth::W32), Some("u32")) => Value::from_u32_matrix(
            id,
            shape,
            read_cells(file, count, u32::from_le_bytes)?,
            schemas,
        ),
        (SchemaBody::FloatingPoint(FloatWidth::W32), Some("f32")) => Value::from_f32_matrix(
            id,
            shape,
            read_cells(file, count, |x| F32Bits::from_bits(u32::from_le_bytes(x)))?,
            schemas,
        ),
        (SchemaBody::FloatingPoint(FloatWidth::W64), Some("f64")) => Value::from_f64_matrix(
            id,
            shape,
            read_cells(file, count, |x| F64Bits::from_bits(u64::from_le_bytes(x)))?,
            schemas,
        ),
        (SchemaBody::FloatingPoint(FloatWidth::W64), Some("u32")) => Value::from_f64_matrix(
            id,
            shape,
            read_cells(file, count, |x| {
                F64Bits::from_f64(f64::from(u32::from_le_bytes(x)))
            })?,
            schemas,
        ),
        _ => return Err("packed input encoding does not match the matrix type".into()),
    }
    .map_err(err)
}

fn inputs(
    artifact: &ProgramArtifact,
    config: &Json,
    memory: &ManagedMemoryBudget,
) -> Result<Vec<Value>, String> {
    artifact
        .inputs()
        .iter()
        .map(|input| {
            let name = mech_engine::decode_source_input_name(&input.name)
                .ok_or_else(|| format!("invalid source input {}", input.name))?;
            let spec = config
                .get(&name)
                .ok_or_else(|| format!("missing input {name}"))?;
            let schema = artifact.schemas().get(input.schema).unwrap();
            let value = if let Some(path) = spec.get("file").and_then(Json::as_str) {
                packed_input(artifact, input.schema, spec, path)?
            } else {
                let (data, shape_values) = if let Some(values) = spec.get("values") {
                    let f32_cells = matches!(schema.body(), SchemaBody::Matrix { element, .. }
                    if matches!(element.as_ref(), SchemaBody::FloatingPoint(FloatWidth::W32)));
                    let data = Data::Matrix(
                        values
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|v| {
                                let x = v.as_f64().unwrap();
                                if f32_cells {
                                    Data::F32(F32Bits::from_f32(x as f32))
                                } else {
                                    Data::F64(F64Bits::from_f64(x))
                                }
                            })
                            .collect(),
                    );
                    let dims: Vec<u64> = spec["shape"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_u64().unwrap())
                        .collect();
                    let shape = mech_core::shape_for_resolved_extents(schema, &dims)
                        .map_err(err)?
                        .parameter_values()
                        .to_vec()
                        .into_boxed_slice();
                    (data, shape)
                } else if spec.get("u64").is_some() {
                    (
                        Data::U64(spec["u64"].as_u64().unwrap()),
                        Box::new([]) as Box<[u64]>,
                    )
                } else {
                    (
                        Data::F64(F64Bits::from_f64(spec.as_f64().unwrap())),
                        Box::new([]) as Box<[u64]>,
                    )
                };
                ValueDraft {
                    schema: input.schema,
                    shape_values,
                    data,
                }
                .finalize(&SnapshotValidationContext::new(artifact.schemas()))
                .map_err(err)?
            };
            let mut reservation = memory
                .reserve_capacity(value.memory_budget_admission_bytes(memory).map_err(err)?)
                .map_err(err)?;
            value.into_memory_budget(&mut reservation).map_err(err)
        })
        .collect()
}
/// Qualify a single document using the same choice of type environment
/// as the runtime. A linked contract must pass its own checker, even when
/// its underlying storage would be accepted by the plain frontend.
fn source_artifact(
    source: &str,
    catalog: std::sync::Arc<mech_core::FunctionCatalog>,
) -> Result<ProgramArtifact, String> {
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0x504f4c59), Revision(1), source).map_err(err)?,
        ParseConfig::default(),
    );
    if !parsed.is_strictly_clean() {
        return Err(format!("parse: {:?}", parsed.diagnostics));
    }
    let syntax = DocumentSyntax::cast(parsed.syntax()).unwrap();
    let frontend = CanonicalSourceFrontend;
    let product = if frontend.needs_type_environment(&syntax) {
        let module = frontend.check_module(&syntax, "main", &[], Some(catalog.clone()))?;
        let mut program = mech_engine::draft16::Program::default();
        program.link(module)?;
        frontend.compile_checked_calls(&syntax, &program, "main", catalog)
    } else {
        frontend.compile_document_with_catalog(&syntax, catalog)
    }
    .map_err(|e| format!("frontend: {e:?}"))?;
    product.compile_artifact().map_err(|e| format!("artifact: {e:?}"))
}

fn run(args: &[String]) -> Result<Json, String> {
    if !(3..=5).contains(&args.len()) {
        return Err(
            "usage: polybench_qualification SOURCE.mec INPUTS.json [SAMPLES] [verified-warm|resident-reference|resident-check|resident-warm|compute-check|emit-object=PATH|compact-layout|emit-compact=PATH|emit-compact-decoded=PATH|emit-compact-work=PATH|emit-compact-work-decoded=PATH]"
                .into(),
        );
    }
    if args.get(4).is_some_and(|mode| {
        !matches!(
            mode.as_str(),
            "verified-warm"
                | "resident-reference"
                | "resident-check"
                | "resident-warm"
                | "compute-check"
                | "compact-layout"
        ) && !mode.starts_with("emit-object=")
            && !mode.starts_with("emit-compact=")
            && !mode.starts_with("emit-compact-decoded=")
            && !mode.starts_with("emit-compact-work=")
            && !mode.starts_with("emit-compact-work-decoded=")
    }) {
        return Err("unknown PolyBench qualification mode".into());
    }
    let source = std::fs::read_to_string(&args[1]).map_err(err)?;
    let config: Json =
        serde_json::from_slice(&std::fs::read(&args[2]).map_err(err)?).map_err(err)?;
    let samples: usize = args
        .get(3)
        .map(|x| x.parse())
        .transpose()
        .map_err(err)?
        .unwrap_or(0);
    let catalog_start = Instant::now();
    let catalog = mech_stdlib::source_catalog();
    let catalog_seconds = catalog_start.elapsed().as_secs_f64();
    let start = Instant::now();
    let artifact = source_artifact(&source, catalog.clone())?;
    let frontend_seconds = start.elapsed().as_secs_f64();
    if args.get(4).map(String::as_str) == Some("compute-check") {
        if samples != 0 {
            return Err("compute-check is untimed".into());
        }
        // Admission is a prerequisite for dispatch. Never report a GPU
        // measurement merely because a source lowers successfully.
        mech_gpu::ComputeLowerer
            .compile(&artifact)
            .map_err(|e| format!("compute: {e:?}"))?;
        return Ok(json!({"status":"ok","mode":"compute-check","admitted":true}));
    }
    if args.get(4).map(String::as_str) == Some("compact-layout") {
        let inventory =
            mech_gpu::native_artifact::compact_native_layout_for_diagnostic(&artifact, &catalog)
                .map_err(err)?;
        return Ok(json!({"status":"ok","mode":"compact-layout","inventory":inventory}));
    }
    let compact = args.get(4).and_then(|mode| {
        mode.strip_prefix("emit-compact=")
            .map(|path| (path, false, false))
            .or_else(|| mode.strip_prefix("emit-compact-decoded=").map(|path| (path, true, false)))
            .or_else(|| mode.strip_prefix("emit-compact-work=").map(|path| (path, false, true)))
            .or_else(|| mode.strip_prefix("emit-compact-work-decoded=").map(|path| (path, true, true)))
    });
    if let Some((path, decoded, work)) = compact {
        if path.is_empty() {
            return Err("compact Object output path is empty".into());
        }
        let restored;
        let artifact = if decoded {
            let image = mech_engine::encode_program_artifact_bytecode_v1(&artifact).map_err(err)?;
            restored = mech_engine::decode_program_artifact_bytecode_v1(&image).map_err(err)?;
            &restored
        } else {
            &artifact
        };
        // The standalone host borrows the supplied fixture storage directly.
        // Validate the input's exact source schema and extents before linking.
        let memory = ManagedMemoryBudget::new(2 * 1024 * 1024 * 1024);
        let _validated = inputs(artifact, &config, &memory)?;
        let (bytes, mut metadata) = if work {
            let environment = std::env::vars_os().filter(|(name,_)| name != "MECH_COMPACT_SOURCE_WORK");
            let config = mech_gpu::native_artifact::NativeCompilerConfiguration::capture(
                environment.chain([("MECH_COMPACT_SOURCE_WORK".into(), "1".into())]),
            );
            mech_gpu::native_artifact::emit_compact_closed_object_with_configuration_for_diagnostic(
                artifact, &catalog, &config, true, None,
            )
        } else {
            let shapes = artifact.inputs().iter().filter_map(|input| {
                let label = mech_engine::decode_source_input_name(&input.name)?;
                let [rows, columns] = config.get(&label)?.get("shape")?.as_array()?.as_slice() else {
                    return None;
                };
                Some((input.name.to_string(), [rows.as_u64()?, columns.as_u64()?]))
            });
            let native = mech_gpu::native_artifact::NativeCompilerConfiguration::from_legacy_environment()
                .with_matrix_input_shapes(shapes);
            mech_gpu::native_artifact::emit_compact_closed_object_with_configuration_for_diagnostic(
                artifact, &catalog, &native, false, None,
            )
        }.map_err(err)?;
        use sha2::{Digest, Sha256};
        let fingerprint = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        metadata["object_sha256"] = fingerprint.into();
        let path = std::path::Path::new(path);
        std::fs::write(path, bytes).map_err(err)?;
        let metadata_path = path.with_extension("metadata.json");
        std::fs::write(&metadata_path, serde_json::to_vec_pretty(&metadata).map_err(err)?)
            .map_err(err)?;
        return Ok(json!({"status":"ok","mode":if work {"emit-compact-work"} else {"emit-compact"},"path":path,"metadata":metadata_path}));
    }
    if let Some(path) = args
        .get(4)
        .and_then(|mode| mode.strip_prefix("emit-object="))
    {
        if path.is_empty() {
            return Err("Object output path is empty".into());
        }
        let object =
            mech_gpu::native_artifact::emit_program_object(&artifact, &catalog).map_err(err)?;
        let path = std::path::Path::new(path);
        std::fs::write(path, object.bytes()).map_err(err)?;
        std::fs::write(
            path.with_extension("metadata.json"),
            serde_json::to_vec_pretty(&object.metadata()).map_err(err)?,
        )
        .map_err(err)?;
        return Ok(
            json!({"status":"ok","mode":"emit-object","path":path,"metadata":path.with_extension("metadata.json")}),
        );
    }
    let memory = ManagedMemoryBudget::new(MEMORY_CAP);
    let args_values = inputs(&artifact, &config, &memory)?;
    let mode = args.get(4).map(String::as_str);
    if matches!(
        mode,
        Some("resident-reference" | "resident-check" | "resident-warm")
    ) {
        if mode == Some("resident-check") && samples != 0 {
            return Err("resident-check is untimed".into());
        }
        let turn = || {
            // Start a fresh instance for each sample. Otherwise unchanged
            // inputs could make the resident evaluator skip the computation.
            let activate_instance = || {
                activate(
                    ReactiveInstanceId::new(0x504f4c59, 0),
                    &artifact,
                    &catalog,
                    &ActivationFacts::default(),
                )
            };
            let mut instance = if mode == Some("resident-reference") {
                activate_instance()
            } else {
                ResidentWorkLimits {
                    compute: WORK_CAP,
                    comparison: WORK_CAP,
                }
                .with(activate_instance)
            }
            .map_err(err)?;
            let captured = instance
                .plan
                .inputs
                .iter()
                .map(|input| CapturedValueInput {
                    slot: input.slot,
                    value: &args_values[artifact
                        .inputs()
                        .iter()
                        .position(|v| v.slot == input.artifact_slot)
                        .unwrap()],
                })
                .collect::<Vec<_>>();
            let start = Instant::now();
            instance
                .prepare_turn_values(&captured)
                .map_err(err)?
                .publish()
                .map_err(err)?;
            let elapsed = start.elapsed().as_secs_f64();
            let output = instance
                .copied_output(artifact.outputs().len() - 1)
                .map_err(err)?;
            Ok::<_, String>((output, elapsed))
        };
        let (result, _) = turn()?;
        let data = result.canonical_data_draft().map_err(err)?;
        let mut values = Vec::new();
        numbers(&data, &mut values)?;
        if mode == Some("resident-reference") {
            return Ok(
                json!({"status":"ok","mode":"resident-reference-only","frontend_seconds":frontend_seconds,"values":values}),
            );
        }
        let shape = matrix_shape(&artifact, &result)?;
        let mut response = json!({
            "status": "ok", "mode": mode, "work_cap": WORK_CAP,
            "catalog_seconds": catalog_seconds, "frontend_seconds": frontend_seconds,
            "values": values, "element": element_name(&artifact, &result)?, "shape": shape,
        });
        if mode == Some("resident-warm") {
            let mut times = Vec::new();
            for i in 0..samples {
                let (actual, elapsed) = turn()?;
                if matrix_shape(&artifact, &actual)? != shape
                    || actual.canonical_data_draft().map_err(err)? != data
                {
                    return Err(format!("resident sample {i} disagrees with warm-up output"));
                }
                times.push(elapsed);
            }
            response["samples_seconds"] = json!(times);
        }
        return Ok(response);
    }
    let start = Instant::now();
    let jit = JitProgramArtifact::compile(&artifact, &catalog).map_err(|e| {
        let diagnostic = std::path::Path::new(&args[2]).with_extension("artifact-nodes.txt");
        let _ = std::fs::write(diagnostic, format!("{:#?}", artifact.nodes()));
        format!("native: {e:?}")
    })?;
    let native_seconds = start.elapsed().as_secs_f64();
    let verified_warm = mode == Some("verified-warm");
    let cap = WORK_CAP;
    let limits = NativeProgramExecutionLimits {
        execution: NativeExecutionLimits {
            max_work: cap,
            max_transport_bytes: 2 * 1024 * 1024 * 1024,
            max_native_stack_bytes: 64 * 1024 * 1024,
        },
        library: MemoryBudgetLimits {
            max_output_elements: Some(100_000_000),
            max_output_bytes: Some(2 * 1024 * 1024 * 1024),
            max_temporary_bytes: Some(2 * 1024 * 1024 * 1024),
            max_cloned_bytes: Some(cap),
            max_retained_nodes: Some(100_000_000),
            max_comparison_work: Some(cap),
            max_compute_work: Some(cap),
            max_scalar_instructions: Some(cap),
            max_transfer_bytes: Some(cap),
            max_storage_buffer_bytes: Some(2 * 1024 * 1024 * 1024),
            max_storage_bindings: Some(100_000),
        },
    };
    let mut output = vec![None; artifact.outputs().len()];
    let report = jit
        .evaluate_into(&args_values, &mut output, limits, &memory)
        .map_err(|e| format!("execution: {e:?}"))?;
    let result = output.last().and_then(Option::as_ref).ok_or("no output")?;
    let data = result.canonical_data_draft().map_err(err)?;
    let mut values = Vec::new();
    numbers(&data, &mut values)?;
    // Preserve the original cache-walk protocol unless the caller explicitly
    // requests warm samples. Keep a detached reference, never a live output loan.
    let reference = if verified_warm {
        Some((
            matrix_shape(&artifact, result)?,
            element_name(&artifact, result)?,
            data,
        ))
    } else {
        drop(data);
        None
    };
    let mut times = Vec::new();
    for i in 0..samples {
        output.fill(None);
        if reference.is_none() {
            let cache = black_box(vec![0f64; 32770 * 1024 / 8]);
            let mut sum = 0.0;
            for value in black_box(cache.as_slice()) {
                sum += *value;
            }
            black_box(sum);
        }
        let start = Instant::now();
        black_box(
            jit.evaluate_into(
                black_box(&args_values),
                black_box(&mut output),
                limits,
                &memory,
            )
            .map_err(err)?,
        );
        times.push(start.elapsed().as_secs_f64());
        if let Some((shape, _, expected)) = &reference {
            let actual = output.last().and_then(Option::as_ref).ok_or("no output")?;
            if matrix_shape(&artifact, actual)? != *shape
                || actual.canonical_data_draft().map_err(err)? != *expected
            {
                return Err(format!("sample {i} disagrees with warm-up output"));
            }
        }
    }
    let mut response = json!({"status":"ok","catalog_seconds":catalog_seconds,"frontend_seconds":frontend_seconds,"native_seconds":native_seconds,"values":values,"samples_seconds":times,"report":format!("{report:?}"),"inputs":artifact.inputs().iter().map(|i|&i.name).collect::<Vec<_>>() });
    if let Some((shape, element, _)) = reference {
        response["mode"] = json!("verified-warm");
        response["shape"] = json!(shape);
        response["element"] = json!(element);
        response["work_cap"] = json!(WORK_CAP);
        response["work"] = json!(report.work);
        response["transport_bytes"] = json!(report.transport_bytes);
    }
    Ok(response)
}

fn element_name(artifact: &ProgramArtifact, value: &Value) -> Result<&'static str, String> {
    let schema = artifact
        .schemas()
        .get(value.schema())
        .ok_or("unknown output schema")?;
    let body = match schema.body() {
        SchemaBody::Matrix { element, .. } => element.as_ref(),
        scalar => scalar,
    };
    Ok(match body {
        SchemaBody::FloatingPoint(FloatWidth::W32) => "f32",
        SchemaBody::FloatingPoint(FloatWidth::W64) => "f64",
        SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64) => "u64",
        SchemaBody::SignedInteger(mech_core::IntegerWidth::W64) => "i64",
        _ => "other",
    })
}

fn matrix_shape(artifact: &ProgramArtifact, value: &Value) -> Result<Option<Vec<u64>>, String> {
    let schema = artifact
        .schemas()
        .get(value.schema())
        .ok_or("unknown output schema")?;
    let SchemaBody::Matrix { dimensions, .. } = schema.body() else {
        return Ok(None);
    };
    let axes = dimensions
        .iter()
        .map(|d| value.shape().resolve_dimension(d).map_err(err))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(axes))
}

fn main() {
    let result = match std::panic::catch_unwind(|| run(&std::env::args().collect::<Vec<_>>())) {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => json!({"status":"error","error":e}),
        Err(_) => json!({"status":"error","error":"compiler panic"}),
    };
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn qualify(kind: &str, samples: usize, mode: Option<&str>) -> Result<Json, String> {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("identity.mec");
        let inputs = dir.path().join("input.json");
        std::fs::write(&source, format!("a := A<[{kind}]>\na\n")).unwrap();
        // sin(2) in the N-body generator. Rounding this twice can change the
        // sign or magnitude of a separation before any arithmetic is executed.
        std::fs::write(
            &inputs,
            r#"{"A":{"shape":[1,2],"values":[0.9092974268256817,1.1578212823495775]}}"#,
        )
        .unwrap();
        let mut args = vec![
            "polybench_qualification".to_string(),
            source.to_str().unwrap().to_string(),
            inputs.to_str().unwrap().to_string(),
            samples.to_string(),
        ];
        if let Some(mode) = mode {
            args.push(mode.to_string());
        }
        run(&args)
    }

    #[test]
    fn structural_fields_do_not_authorize_implicit_nominal_construction() {
        let source = "<factors> := <{gain<f64>}>\nread(x<factors>) => <f64> := x.gain.\nvalue := read({gain: 2.0})\n";
        let catalog = mech_stdlib::source_catalog();
        source_artifact(source, catalog.clone()).unwrap();
        let nominal = source.replacen(":=", "::=", 1);
        let error = source_artifact(&nominal, catalog).err().expect("nominal check");
        assert!(error.contains("explicit constructor"), "{error}");
    }

    #[test]
    fn symbolic_extents_are_checked_before_artifact_generation() {
        let catalog = mech_stdlib::source_catalog();
        let valid = "scale(x<[f64]:1,*n>) => <[f64]:1,n> := x * 2.\nrow := scale([1 2 3])\n";
        source_artifact(valid, catalog.clone()).unwrap();
        let bad = "pair(x<[f64]:1,*n>, y<[f64]:1,n>) => <f64> := 0.\ntotal := pair([1 2 3], [1 2])\n";
        let error = source_artifact(bad, catalog).err().expect("shape check");
        assert!(error.contains("shape mismatch"), "{error}");
    }

    #[test]
    fn warm_identity_preserves_input_bits_and_geometry() {
        let result = qualify("f64", 2, Some("verified-warm")).unwrap();
        assert_eq!(result["mode"], "verified-warm");
        assert_eq!(result["shape"], json!([1, 2]));
        assert_eq!(result["element"], "f64");
        assert_eq!(
            result["values"],
            json!([0.9092974268256817, 1.1578212823495775])
        );
        assert_eq!(result["samples_seconds"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn resident_check_is_untimed_and_respects_input_width() {
        let result = qualify("f32", 0, Some("resident-check")).unwrap();
        assert_eq!(result["shape"], json!([1, 2]));
        assert_eq!(result["element"], "f32");
        assert_eq!(
            result["values"][0],
            f64::from(0.9092974268256817_f64 as f32)
        );
        assert!(result.get("samples_seconds").is_none());
        assert!(qualify("f32", 1, Some("resident-check")).is_err());
    }

    #[test]
    fn packed_u32_checks_file_width_and_charges_the_destination_type() {
        let dir = tempfile::tempdir().unwrap();
        let cells = dir.path().join("cells");
        let path = cells.to_str().unwrap();
        let values = [0u32, 0x0102_0304, 16_777_217, u32::MAX];
        let bytes: Vec<_> = values.into_iter().flat_map(u32::to_le_bytes).collect();
        for (kind, width) in [("u32", 4), ("f64", 8)] {
            let source = format!("a := A<[{kind}]>\na\n");
            let parsed = parse_canonical_document(
                TextSnapshot::new(DocumentId(1), Revision(1), source.as_str()).unwrap(),
                ParseConfig::default(),
            );
            let artifact = CanonicalSourceFrontend
                .compile_document_with_catalog(
                    &DocumentSyntax::cast(parsed.syntax()).unwrap(),
                    mech_stdlib::source_catalog(),
                )
                .unwrap()
                .compile_artifact()
                .unwrap();
            let read = |encoding: &str, shape: [u64; 2]| {
                let spec = json!({"packed_le": encoding, "shape": shape});
                packed_input(&artifact, artifact.inputs()[0].schema, &spec, path)
            };
            std::fs::write(&cells, &bytes).unwrap();
            let result = read("u32", [2, 2]).unwrap();
            assert_eq!(matrix_shape(&artifact, &result).unwrap(), Some(vec![2, 2]));
            let expected = values.map(|n| match kind {
                "u32" => Data::U32(n),
                _ => Data::F64(F64Bits::from_f64(f64::from(n))),
            });
            assert_eq!(
                result.canonical_data_draft().unwrap(),
                Data::Matrix(expected.into())
            );
            assert!(read("f32", [2, 2]).unwrap_err().contains("encoding"));
            // A short file exercises both sides of the cap without allocating it.
            assert!(
                read("u32", [1, MEMORY_CAP / width])
                    .unwrap_err()
                    .contains("packed input length")
            );
            assert!(
                read("u32", [1, MEMORY_CAP / width + 1])
                    .unwrap_err()
                    .contains("memory budget")
            );
            // Both destinations require exactly four input bytes per cell.
            for length in [bytes.len() - 1, bytes.len() + 1] {
                std::fs::write(&cells, vec![0u8; length]).unwrap();
                assert!(
                    read("u32", [2, 2])
                        .unwrap_err()
                        .contains("packed input length")
                );
            }
        }
    }

    #[test]
    fn packed_f32_blocks_select_and_reassemble_rectangular_rows_exactly() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("blocks.mec");
        let cells = dir.path().join("cells");
        let inputs = dir.path().join("inputs.json");
        std::fs::write(&source, "a := A<[f32]>\n[a[i,:]' | i <- 1u64..=2u64]'\n").unwrap();
        let data = [0.5_f32, -0.0, 3.0, 4.5, -2.0, 6.0];
        std::fs::write(
            &cells,
            data.into_iter()
                .flat_map(f32::to_le_bytes)
                .collect::<Vec<_>>(),
        )
        .unwrap();
        std::fs::write(
            &inputs,
            json!({"A": {"file": cells, "packed_le": "f32", "shape":[2,3]}}).to_string(),
        )
        .unwrap();
        let call = |mode: &str| {
            run(&[
                "driver".into(),
                source.display().to_string(),
                inputs.display().to_string(),
                "2".into(),
                mode.into(),
            ])
        };
        for mode in ["verified-warm", "resident-warm"] {
            let result = call(mode).unwrap();
            assert_eq!(result["element"], "f32");
            assert_eq!(result["shape"], json!([2, 3]));
            assert_eq!(result["values"], json!(data));
            assert!(result["values"][1].as_f64().unwrap().is_sign_negative());
            assert_eq!(result["samples_seconds"].as_array().unwrap().len(), 2);
        }
        std::fs::write(cells, [0u8; 23]).unwrap();
        assert!(
            call("verified-warm")
                .unwrap_err()
                .contains("packed input length")
        );
    }

    #[test]
    fn fixed_width_rows_from_a_snapshot_match_in_both_engines() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("rows.mec");
        let inputs = dir.path().join("input.json");
        std::fs::write(&source, "p := P<[f64]:_,3>\n[p[i,:] | i <- 1u64..=2u64]\n").unwrap();
        std::fs::write(&inputs, r#"{"P":{"shape":[2,3],"values":[1,2,3,4,5,6]}}"#).unwrap();
        for mode in ["verified-warm", "resident-check"] {
            let output = run(&[
                "driver".into(),
                source.display().to_string(),
                inputs.display().to_string(),
                "0".into(),
                mode.into(),
            ])
            .unwrap();
            assert_eq!(output["shape"], json!([1, 6]));
            assert_eq!(output["values"], json!([1.0, 2.0, 3.0, 4.0, 5.0, 6.0]));
        }
    }

    #[test]
    fn checked_matrix_calls_preserve_single_precision() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("matrix.mec");
        let inputs = dir.path().join("input.json");
        std::fs::write(&source,
            "+> math\n+> stats\na := A<[f32]>\nx := a ** a'\nw := math/exp(x - x)\n(w / stats/sum/column(w)) ** a\n"
        ).unwrap();
        std::fs::write(&inputs, r#"{"A":{"shape":[2,3],"values":[1,2,3,4,5,6]}}"#).unwrap();
        let result = run(&[
            "driver".into(),
            source.display().to_string(),
            inputs.display().to_string(),
            "1".into(),
            "verified-warm".into(),
        ])
        .unwrap();
        assert_eq!(result["element"], "f32");
        assert_eq!(result["shape"], json!([2, 3]));
        assert_eq!(result["values"], json!([2.5, 3.5, 4.5, 2.5, 3.5, 4.5]));
        assert!(
            qualify("f64", 0, Some("compute-check"))
                .unwrap_err()
                .contains("SchemaUnsupported")
        );
        assert!(qualify("f32", 1, Some("compute-check")).is_err());
    }

    #[test]
    fn a_later_map_cannot_hide_a_nonfinite_matrix_product() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("checked.mec");
        let inputs = dir.path().join("input.json");
        std::fs::write(
            &source,
            "+> math\na := A<[f32]>\nb := B<[f32]>\nmath/exp(a ** b)\n",
        )
        .unwrap();
        for mode in ["verified-warm", "resident-check"] {
            let call = |x: f64| {
                let values = json!({
                    "A": {"shape":[1,2], "values":[x,0]},
                    "B": {"shape":[2,1], "values":[-2,0]},
                });
                std::fs::write(&inputs, values.to_string()).unwrap();
                run(&[
                    "driver".into(),
                    source.display().to_string(),
                    inputs.display().to_string(),
                    "0".into(),
                    mode.into(),
                ])
            };
            let value = call(3.).unwrap()["values"][0].as_f64().unwrap();
            assert!((value - (-6.0f64).exp()).abs() < 1e-8);
            // exp(-infinity) is zero. The earlier fault must still be reported.
            let error = call(3e38).unwrap_err();
            assert!(error.contains("Arithmetic") && error.contains("NodeId(1)"), "{error}");
        }
    }

    #[test]
    fn existing_modes_stay_opt_in_to_their_original_protocols() {
        let ordinary = qualify("f64", 1, None).unwrap();
        assert!(ordinary.get("mode").is_none());
        assert_eq!(ordinary["samples_seconds"].as_array().unwrap().len(), 1);
        let resident = qualify("f64", 0, Some("resident-reference")).unwrap();
        assert_eq!(resident["mode"], "resident-reference-only");
        assert_eq!(resident["values"], ordinary["values"]);
    }
}
