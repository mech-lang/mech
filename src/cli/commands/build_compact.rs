//! A closed numeric host for the explicit compact ABI. Inputs are supplied
//! when the executable runs. Its build contains layouts and no input cells.
use super::*;
use mech_gpu::native_artifact::emit_compact_numeric_object_with_limits;
use std::{collections::BTreeMap, process::Command};

fn numeric_kind(ty: &Json) -> MResult<&'static str> {
    let kind = &ty["kind"];
    if let Some(element) = kind.get("array_element") {
        if ty["words"] == 6
            && element["kind"]["float"] == true
            && element["kind"]["scalar_bytes"] == 8
        {
            return Ok("Matrix");
        }
    } else if ty["words"] == 1 && kind["scalar_bytes"] == 8 {
        return Ok(if kind["float"] == true {
            "F64"
        } else if kind["signed"] == true {
            "I64"
        } else {
            "U64"
        });
    }
    build_error("compact executables support F64 matrices and F64, U64 or I64 scalars")
}

fn outputs(ty: &Json, offset: u64, leaves: &mut Vec<String>) -> MResult<()> {
    if let Some(fields) = ty["kind"]["product"].as_array() {
        for field in fields {
            let at = field["offset"]
                .as_u64()
                .ok_or_else(|| native_error("invalid product field"))?;
            outputs(&field["type"], offset + at, leaves)?;
        }
    } else {
        leaves.push(format!("(Kind::{}, {offset})", numeric_kind(ty)?));
    }
    Ok(())
}

// Reserve the smallest fitting runtime tier only for the entry that can
// consume it. Charge both adapters (including the shape-miss adapter) and
// the largest alternative arithmetic or replay frame. As for direct results,
// leave at least half the configured stack available to the host.
fn result_tier(metadata: &Json, symbol: &str, limit: u64) -> Option<&'static str> {
    let (request, stack) = if let Some(request) = metadata.get("result_reservation") {
        if metadata["symbol"] != symbol {
            return None;
        }
        let frames = metadata["stack_bytes"].as_u64()?
            .checked_add(request["kernel_stack_bytes"].as_u64()?)?;
        (request, frames)
    } else {
        product_reservation(metadata, symbol)?
    };
    let capacity = request["capacity_bytes"].as_u64()?;
    if stack.checked_add(capacity)? > limit / 2 {
        return None;
    }
    match request["runtime_feature"].as_str()? {
        "compact-native-inline-wide" => Some("compact-native-inline-wide"),
        "compact-native-inline-dense-output" => Some("compact-native-inline-dense-output"),
        _ => None,
    }
}

fn product_reservation<'a>(metadata: &'a Json, symbol: &str) -> Option<(&'a Json, u64)> {
    let plan = &metadata["automatic_matrix_storage"];
    let entry = &plan["borrowed_f64_packet"];
    if entry["symbol"] != symbol {
        return None;
    }
    let request = &plan["result_reservation"];
    let mut stack = entry["stack_bytes"].as_u64()?;
    if let Some(adapter) = plan.get("generic_borrowed_product") {
        stack = stack.checked_add(adapter["stack_bytes"].as_u64()?)?;
    }
    let mut body = plan["arithmetic"]["stack_bytes"].as_u64()?
        .max(plan["dynamic_fallback"]["stack_bytes"].as_u64()?);
    for key in ["packed_intermediate", "streamed_column_product"] {
        if let Some(alternative) = plan.get(key) {
            body = body.max(alternative["arithmetic"]["stack_bytes"].as_u64()?);
        }
    }
    Some((request, stack.checked_add(body)?))
}

fn generate_host(
    artifact: &ProgramArtifact,
    catalog: &mech_core::FunctionCatalog,
    mut declared: BTreeMap<String, [u64; 2]>,
    limits: NativeCompileLimits,
    directory: &Path,
) -> MResult<Option<&'static str>> {
    let mut shapes = BTreeMap::new();
    for input in artifact.inputs() {
        let label = mech_engine::decode_source_input_name(&input.name)
            .ok_or_else(|| native_error("expected a named source input"))?;
        let schema = artifact
            .schemas()
            .get(input.schema)
            .ok_or_else(|| native_error("invalid input schema"))?;
        if let SchemaBody::Matrix { dimensions, .. } = schema.body() {
            let typed = match &dimensions[..] {
                [
                    DimensionExpr::Constant(rows),
                    DimensionExpr::Constant(columns),
                ] => Some([*rows, *columns]),
                _ => None,
            };
            let shape = declared.remove(&label).or(typed).ok_or_else(|| {
                native_error(format!(
                    "declare the dimensions of {label} in its type or build.matrix-shapes"
                ))
            })?;
            if shape.contains(&0)
                || shape[0]
                    .checked_mul(shape[1])
                    .is_none_or(|n| n > isize::MAX as u64 / 8)
            {
                return build_error(format!("invalid matrix dimensions for {label}"));
            }
            shape_for_resolved_extents(schema, &shape).map_err(native_error)?;
            shapes.insert(input.name.to_string(), shape);
        }
    }
    if let Some(label) = declared.keys().next() {
        return build_error(format!("no matrix input named {label}"));
    }
    let (object, mut metadata) =
        emit_compact_numeric_object_with_limits(artifact, catalog, shapes.clone(), limits)
            .map_err(native_error)?;
    let mut inputs = Vec::new();
    for port in metadata["inputs"]
        .as_array()
        .ok_or_else(|| native_error("missing inputs"))?
    {
        let name = port["name"]
            .as_str()
            .ok_or_else(|| native_error("missing input name"))?;
        let label = mech_engine::decode_source_input_name(name)
            .ok_or_else(|| native_error("invalid input name"))?;
        let kind = numeric_kind(&port["type"])?;
        let [rows, columns] = if kind == "Matrix" {
            *shapes
                .get(name)
                .ok_or_else(|| native_error("missing shape"))?
        } else {
            [0, 0]
        };
        let offset = port["input_offset"]
            .as_u64()
            .ok_or_else(|| native_error("missing input offset"))?;
        inputs.push(format!(
            "({label:?}, Kind::{kind}, {offset}, {rows}, {columns})"
        ));
    }
    let mut leaves = Vec::new();
    let mut offset = 0;
    for ty in metadata["output_types"]
        .as_array()
        .ok_or_else(|| native_error("missing outputs"))?
    {
        outputs(ty, offset, &mut leaves)?;
        offset += ty["words"]
            .as_u64()
            .ok_or_else(|| native_error("missing output width"))?;
    }
    if offset == 0 || metadata["output_words"] != offset {
        return build_error("compact numeric programs require a nonempty output");
    }
    // Binding constructs disjoint, initialized backing storage for every
    // input and keeps it alive through result consumption. Only use a loan
    // ABI when the compiler emitted its corresponding entry for this plan.
    let (symbol, word) = if metadata["borrowed_f64_inputs"]["symbol"]
        == "mech_compact_borrowed_f64_inputs_v1"
        && shapes.len() == inputs.len()
    {
        (
            "mech_compact_borrowed_f64_inputs_v1",
            "compact_runtime::BorrowedF64Input<'_>",
        )
    } else if metadata["automatic_matrix_storage"]["borrowed_f64_packet"]["symbol"]
        == "mech_compact_borrowed_f64_packet_v1"
    {
        ("mech_compact_borrowed_f64_packet_v1", "u64")
    } else {
        match metadata["symbol"].as_str() {
            Some(symbol @ ("mech_compact_closed_v1" | "mech_compact_closed_v2")) => (symbol, "u64"),
            _ => return build_error("missing or unsupported compact entry ABI"),
        }
    };
    let mut layout = format!(
        "const INPUT_WORDS: usize = {};\nconst OUTPUT_WORDS: usize = {};\n\
         const INPUTS: &[(&str, Kind, usize, usize, usize)] = &[{}];\n\
         const OUTPUTS: &[(Kind, usize)] = &[{}];\n",
        metadata["input_words"],
        offset,
        inputs.join(", "),
        leaves.join(", ")
    );
    // Only the memory-bearing entry takes a heap. Bind the actual signature
    // so the first input and output pointers occupy the correct ABI slots.
    if symbol == "mech_compact_closed_v1" {
        layout.push_str(
            "unsafe extern \"C\" {\n\
             fn mech_compact_closed_v1(input: *const u64, output: *mut u64) -> NativeStatus; }\n\
             unsafe fn active_entry(_: *mut c_void, input: *const u64, output: *mut u64) -> NativeStatus {\n\
             unsafe { mech_compact_closed_v1(input, output) } }\n",
        );
    } else {
        layout.push_str(&format!(
            "unsafe extern \"C\" {{ #[link_name = {symbol:?}]\n\
             fn active_entry(heap: *mut c_void, input: *const {word}, output: *mut u64) -> NativeStatus; }}\n"
        ));
    }
    layout.push_str(if word == "u64" {
        "use bind_words as bind;\n"
    } else {
        "fn bind(arrays: &[Vec<u64>]) -> [compact_runtime::BorrowedF64Input<'_>; INPUTS.len()] {\n\
         std::array::from_fn(|i| { let (_, _, _, r, c) = INPUTS[i];\n\
         compact_runtime::BorrowedF64Input::from_bits(&arrays[i], r as u64, c as u64) }) }\n"
    });
    // This entry writes a fresh private result in packet order. Require
    // its exact layout and the same binding ABI as the ordinary call.
    // Larger results retain their runtime-managed storage and accounting.
    let direct = [
        &metadata["borrowed_f64_inputs"]["direct_results"],
        &metadata["shadow_entry"]["ordinary_entry"]["direct_results"],
        &metadata["connected_product_terminal"]["ordinary_entry"]["direct_results"],
    ]
    .into_iter()
    .find(|r| r["symbol"] == "mech_compact_f64_group_into_v1");
    if let Some(direct) = direct
        && (direct["input_layout"] == "borrowed_f64_inputs") == (word != "u64")
        && let Some(cells) = direct["cells"].as_u64().filter(|&n| n > 0)
        && let Some(stack) = direct["stack_bytes"].as_u64()
        && let Some(total) = cells.checked_mul(8).and_then(|b| b.checked_add(stack))
        && total <= limits.max_stack_bytes / 2
        && let Some(shapes) = direct["shapes"].as_array()
        && shapes.len() == leaves.len()
        && offset == 6 * leaves.len() as u64
    {
        let mut parts = Vec::new();
        let mut count = 0u64;
        for shape in shapes {
            let dimensions = shape[0].as_u64().zip(shape[1].as_u64());
            let Some((rows, columns)) = dimensions else {
                return build_error("missing result shape");
            };
            count = rows
                .checked_mul(columns)
                .and_then(|n| count.checked_add(n))
                .ok_or_else(|| native_error("direct result extent overflow"))?;
            parts.push(format!("({rows},{columns})"));
        }
        if count != cells {
            return build_error("inconsistent direct result layout");
        }
        layout.push_str(&format!(
            "const RESULT_CELLS: usize = {cells};\nconst RESULT_SHAPES: &[(usize,usize)] = &[{}];\n\
             unsafe extern \"C\" {{ fn mech_compact_f64_group_into_v1(input: *const {word}, data: *mut u64, count: u64) -> NativeStatus; }}\n",
            parts.join(",")
        ));
        fs::write(directory.join("direct-result"), b"")?;
    }
    fs::write(directory.join("layout.rs"), layout)?;
    fs::write(directory.join("entry.o"), object)?;
    let tier = result_tier(&metadata, symbol, limits.max_stack_bytes);
    if let Some(feature) = tier {
        metadata["host_result_tier"] = Json::from(feature);
    }
    fs::write(
        directory.join("entry.metadata.json"),
        serde_json::to_vec_pretty(&metadata).map_err(native_error)?,
    )?;
    fs::write(
        directory.join("main.rs"),
        include_str!("compact_numeric_host.rs"),
    )?;
    let runtime = directory.join("compact_runtime");
    fs::create_dir(&runtime)?;
    for &(file, text) in mech_gpu::native_artifact::compact_numeric_runtime_sources() {
        fs::write(runtime.join(file), text)?;
    }
    Ok(tier)
}

pub(super) fn build(
    mut options: BuildOptions,
    name: &str,
    bytecode_count: usize,
    output: &Path,
    kept: Option<PathBuf>,
    limits: NativeCompileLimits,
) -> MResult<CliOutcome> {
    let config = load_build_config(
        &options,
        (bytecode_count == 1).then(|| Path::new(&options.paths[0])),
    )?;
    let mut dimensions = BTreeMap::new();
    if let Some(config) = config {
        let doc = config.document;
        if doc.runtime != Default::default()
            || doc.serve.is_some()
            || doc.run.is_some()
            || !doc.hosts.is_empty()
            || !doc.capabilities.is_empty()
            || doc.host.is_some()
            || doc.module.is_some()
            || doc.build.as_ref().is_some_and(|b| b.actor.is_some())
        {
            return build_error(
                "the closed compact backend accepts only build.matrix-shapes and compiler.float-intermediates",
            );
        }
        if bytecode_count == 0 {
            options.ieee_intermediates = options
                .ieee_intermediates
                .or(doc.compiler.ieee_intermediates);
        }
        dimensions = doc.build.unwrap_or_default().matrix_shapes;
    }
    // No managed grants or runtime changes flow through this compilation.
    options.no_config = true;
    options.config_path = None;
    let (prepared, _) = prepare_build_input(&options, name, bytecode_count, true)?;
    let temporary = tempfile::Builder::new().prefix("mech-compact-").tempdir()?;
    let directory = temporary.path();
    let tier = match &prepared.origin {
        PreparedBuildOrigin::CanonicalSource {
            _artifact: artifact,
            _sources: sources,
            ..
        } => generate_host(
            artifact,
            sources.function_catalog(),
            dimensions,
            limits,
            directory,
        )?,
        PreparedBuildOrigin::SourceUnpairedBytecode => {
            let artifact =
                decode_program_artifact_bytecode_v1(&prepared.bytecode).map_err(native_error)?;
            generate_host(
                &artifact,
                &mech_stdlib::source_catalog(),
                dimensions,
                limits,
                directory,
            )?
        }
    };
    let mut rustc = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()));
    if let Some(feature) = tier {
        rustc.arg("--cfg").arg(format!("feature={feature:?}"));
    }
    if directory.join("direct-result").is_file() {
        rustc.args(["--cfg", "compact_direct_result"]);
    }
    rustc.current_dir(directory).args([
        "--edition=2024",
        "--crate-name",
        "mech_compact_app",
        "--cfg",
        "feature=\"canonical-native-runtime\"",
        "-C",
        "link-arg=entry.o",
        "main.rs",
        "-o",
        "application",
    ]);
    if options.profile == BuildProfile::Release {
        rustc.arg("-O");
    }
    if !rustc.status()?.success() {
        return build_error("could not link compact numeric executable");
    }
    copy_exact_file(&directory.join("application"), output)?;
    if let Some(destination) = kept {
        copy_project(directory, &destination)?;
    }
    println!(
        "[Output] Compact numeric executable written to {}",
        output.display()
    );
    println!(
        "[Launch] {} INPUT_FILE [entry|whole [CACHE_BYTES]]",
        output.display()
    );
    Ok(CliOutcome::success())
}
