//! Production checked planning and independent canonical JIT agreement.
use super::*;
use mech_core::ValueDataDraft as Data;
use mech_engine::native_artifact::{NativeIterationAction, NativeMatchAction, NativeScalarOp};
use mech_gpu::native_artifact::{
    NativeCompilationReport, NativeCompileError, NativeCompileLimits, NativeCompilerConfiguration,
    NativeIterationExecutionError, NativeProgramExecutionError, emit_checked_compact_object,
};
use serde_json::{Value as Json, json};

#[path = "checked_block_scan.rs"]
mod checked_block_scan;

fn definitions() -> String {
    let matching = include_str!("../fixtures/native/deflate-matchfinder.mec");
    let tree = include_str!("../fixtures/native/deflate-binary-tree.mec");
    let heuristics = include_str!("../fixtures/native/deflate-block-heuristics.mec");
    // Retain the fixture's byte access, clamp, sampler, counter and dispatcher.
    // Other matchfinder helpers are independent of these entry points.
    [
        "+> sequence\n",
        &matching
            [matching.find("byte-readable(").unwrap()..matching.find("prefix-readable(").unwrap()],
        &tree[tree.find("bt-minimum(").unwrap()..tree.find("bt-saturating-sub(").unwrap()],
        &heuristics[heuristics.find("optimal-choose-minimum(").unwrap()
            ..heuristics.find("optimal-maximum-block-end(").unwrap()],
    ]
    .concat()
}

const MARKS: &str = "
marks(input<[u8]>, at<u64>, requested<u64>) => (out<[u8]>) :=
  used := [0u8 | index <- 0u64..=256u64, index < 256u64]
  out := optimal-sample-used(used, input, at, bt-minimum(requested, 4096u64), 0u64).
";
const ARGUMENTS: &str = "(input<[u8]>, offset<u64>, requested<u64>)\n";

fn source(entry: &str) -> String {
    format!("{}{MARKS}{entry}{ARGUMENTS}", definitions())
}

fn decision(artifact: &ProgramArtifact) -> (NativeCompileError, Json) {
    let mut report = NativeCompilationReport::default();
    let result = emit_checked_compact_object(
        artifact,
        &mech_stdlib::source_catalog(),
        &NativeCompilerConfiguration::capture([]),
        NativeCompileLimits::default(),
        "nested_byte_table",
        Some(&mut report),
    );
    let error = result
        .err()
        .expect("entry work composition is still required");
    let report = report.json(&Json::Null);
    let tables = report["checked_admission_inventory"]["nested_byte_tables"].clone();
    assert!(tables.is_object(), "{error:?}, {report}");
    (error, tables)
}

fn proof(artifact: &ProgramArtifact, form: &str, cap: u64) -> Json {
    let (error, tables) = decision(artifact);
    let regions = tables["regions"].as_array().unwrap();
    assert_eq!(regions.len(), 1, "{error:?}, {tables}");
    let region = &regions[0];
    assert_eq!(region["status"], "certified", "{error:?}, {tables}");
    assert_eq!(region["consumed"], true);
    let proof = &region["proof"];
    assert_eq!(proof["seed"], 0);
    assert_eq!(proof["cap"], cap);
    assert_eq!(proof["work"]["active_writes"], cap);
    assert_eq!(proof["work"]["terminal_visits"], 1);
    assert_eq!(proof["work"]["terminal_writes"], 0);
    assert_eq!(proof["work"]["maximum_write_backing_allocations"], cap);
    assert_eq!(proof["work"]["total_visits"], cap + 1);
    assert_eq!(proof["initializer"]["visits"], 257);
    assert_eq!(proof["initializer"]["yields"], 256);
    assert_eq!(proof["selector_upper_bound"], 256);
    assert_eq!(proof["work"]["maximum_copy_bytes_per_write"], 256);
    assert!(proof["work"]["selected_machine_work"].is_null());
    assert_eq!(tables["whole_entry"]["selected_code"], "not reached");
    println!("sampler planner {form}: {region}");
    region.clone()
}

#[test]
fn checked_nested_byte_table_refuses_live_rank_stall_and_short_table() {
    let original = source("marks");
    for (case, invalid, reason) in [
        (
            "stalled",
            original.replace("at, count, index + 1u64)", "at, count, index)"),
            "guarded checked unit increment",
        ),
        (
            "short",
            original.replace(
                "0u64..=256u64, index < 256u64",
                "0u64..=255u64, index < 255u64",
            ),
            "selector exceeds initialized row length",
        ),
    ] {
        for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&invalid).0) {
            let (error, tables) = decision(&artifact);
            assert!(
                matches!(error, NativeCompileError::InvalidPlan {reason: actual,..} if actual.contains(reason)),
                "{case}/{form}: {error:?}, {tables}"
            );
            assert_eq!(tables["regions"][0]["status"], "refused");
            println!("sampler planner {case}/{form}: {}", tables["regions"][0]);
        }
    }
}

#[test]
fn checked_nested_byte_table_accepts_unfiltered_zero_initialization() {
    let original = source("marks");
    let unfiltered = original.replace("0u64..=256u64, index < 256u64", "0u64..=255u64");
    for (form, artifact) in ["source", "decoded"]
        .into_iter()
        .zip(artifacts(&unfiltered).0)
    {
        let (_, tables) = decision(&artifact);
        let region = &tables["regions"][0];
        assert_eq!(region["status"], "certified", "{form}: {tables}");
        assert_eq!(region["proof"]["initializer"]["visits"], 256);
        assert_eq!(region["proof"]["initializer"]["yields"], 256);
        assert_eq!(region["proof"]["selector_upper_bound"], 256);
        println!(
            "unfiltered sampler initializer {form}: {}",
            region["proof"]["initializer"]
        );
    }
    for (source, reason) in [
        (
            unfiltered.replace("0u64..=255u64", "0u64..=254u64"),
            "selector exceeds initialized row length",
        ),
        (
            unfiltered.replace("[0u8 |", "[1u8 |"),
            "seed must be a fresh zero row",
        ),
    ] {
        for artifact in artifacts(&source).0 {
            let (error, _) = decision(&artifact);
            assert!(
                matches!(error, NativeCompileError::InvalidPlan {reason: actual,..} if actual.contains(reason)),
                "{error:?}"
            );
        }
    }
}

#[test]
fn checked_nested_byte_table_uses_the_exclusive_call_site_bound() {
    let base = source("marks").replace("bt-minimum(requested, 4096u64)", "requested");
    let entry = format!("marks{ARGUMENTS}");
    let fixture = base.strip_suffix(entry.as_str()).unwrap();
    let guarded = format!(
        "{fixture}
guarded-marks(input<[u8]>, offset<u64>, requested<u64>) => (out<u64>) :=
  out := ((requested >= 512u64)? | true => 0u64 | false => optimal-used-count(marks(input, offset, requested), 0u64, 0u64)).
guarded-marks(input<[u8]>, offset<u64>, requested<u64>)
"
    );
    for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&guarded).0) {
        let (_, tables) = decision(&artifact);
        let region = &tables["regions"][0];
        assert_eq!(region["status"], "certified", "{form}: {tables}");
        assert_eq!(region["proof"]["cap"], 511);
        println!("caller-bounded sampler {form}: cap 511");
    }
    let reversed = guarded.replace(
        "| true => 0u64 | false => optimal-used-count(marks(input, offset, requested), 0u64, 0u64)",
        "| true => optimal-used-count(marks(input, offset, requested), 0u64, 0u64) | false => 0u64",
    );
    for artifact in artifacts(&reversed).0 {
        let (error, _) = decision(&artifact);
        assert!(
            matches!(error, NativeCompileError::InvalidPlan {reason,..} if reason.contains("finite invariant call-site cap")),
            "{error:?}"
        );
    }
}

fn matrix(bytes: &[u8]) -> Data {
    Data::Matrix(
        bytes
            .iter()
            .copied()
            .map(Data::U8)
            .collect::<Vec<_>>()
            .into(),
    )
}

fn arguments(
    artifact: &ProgramArtifact,
    memory: &ManagedMemoryBudget,
    bytes: &[u8],
    offset: u64,
    count: u64,
) -> Vec<Value> {
    inputs(
        artifact,
        &[
            ("input", matrix(bytes)),
            ("offset", Data::U64(offset)),
            ("requested", Data::U64(count)),
        ],
        memory,
    )
}

fn call(
    jit: &JitProgramArtifact,
    artifact: &ProgramArtifact,
    output: usize,
    bytes: &[u8],
    offset: u64,
    count: u64,
) -> Result<Data, NativeProgramExecutionError> {
    call_with_limits(jit, artifact, output, bytes, offset, count, limits())
}

fn call_with_limits(
    jit: &JitProgramArtifact,
    artifact: &ProgramArtifact,
    output: usize,
    bytes: &[u8],
    offset: u64,
    count: u64,
    policy: NativeProgramExecutionLimits,
) -> Result<Data, NativeProgramExecutionError> {
    let memory = ManagedMemoryBudget::new(64 * 1024 * 1024);
    let args = arguments(artifact, &memory, bytes, offset, count);
    let aliases = args.clone();
    let mut results = vec![None; artifact.outputs().len()];
    jit.evaluate_into(&args, &mut results, policy, &memory)?;
    assert!(
        args.iter()
            .zip(&aliases)
            .all(|(a, b)| a.shares_frozen_storage(b))
    );
    Ok(results[output]
        .as_ref()
        .unwrap()
        .canonical_data_draft()
        .unwrap())
}

fn expected(bins: &[usize]) -> Data {
    let mut bytes = [0; 256];
    for &bin in bins {
        bytes[bin] = 1;
    }
    matrix(&bytes)
}

#[test]
fn checked_nested_byte_table_executes_sampler_in_source_and_decoded_forms() {
    let (artifacts, output) = artifacts(&source("marks"));
    for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts) {
        let region = proof(&artifact, form, 4096);
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let mut capped = vec![7; 4096];
        capped.push(255);
        let mixed = [0, 255, 255, 7];
        for (case, bytes, start, count, marked) in [
            ("zero", mixed.as_slice(), 0, 0, &[][..]),
            ("duplicates", mixed.as_slice(), 0, 4, &[0, 7, 255][..]),
            ("cap", capped.as_slice(), 0, 4097, &[7][..]),
            ("fallback", mixed.as_slice(), 4, 1, &[0][..]),
        ] {
            assert_eq!(
                call(&jit, &artifact, output, bytes, start, count).unwrap(),
                expected(marked)
            );
            println!(
                "sampler JIT {form}/{case}: {}",
                json!({"count":count,"marked":marked})
            );
        }
        let offset = region["proof"]["offset_add"].as_u64().unwrap() as usize;
        let block = &jit.descriptor().plan().blocks()[offset];
        assert!(matches!(
            block.action(),
            NativeIterationAction::Scalar(NativeMatchAction::Primitive {
                op: NativeScalarOp::U64Add,
                ..
            })
        ));
        let origin = block.origin();
        assert!(matches!(call(&jit,&artifact,output,&mixed,u64::MAX,2),
            Err(NativeProgramExecutionError::Control(NativeIterationExecutionError::Arithmetic {origin: actual})) if actual == origin));
        assert_eq!(
            call(&jit, &artifact, output, &mixed, 0, 4).unwrap(),
            expected(&[0, 7, 255])
        );
        println!(
            "sampler JIT {form}/offset-overflow: {origin:?}, subsequent call returned all expected bins"
        );
    }
}

#[test]
fn checked_nested_byte_table_executes_downstream_counter_dispatch_and_changed_cap() {
    let counter = format!(
        "{}{MARKS}optimal-used-count(marks(input<[u8]>, offset<u64>, requested<u64>), 0u64, 0u64)\n",
        definitions()
    );
    let dispatch = source("optimal-minimum-match");
    let changed = source("marks")
        .replace("optimal-sample-used", "renamed-mark-loop")
        .replace("4096u64", "8u64");
    for (name, source, cap) in [
        ("counter", counter, 4096),
        ("dispatch", dispatch, 4096),
        ("changed-cap", changed, 8),
    ] {
        let (artifacts, output) = artifacts(&source);
        for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts) {
            let region = proof(&artifact, form, cap);
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            match name {
                "counter" => {
                    assert_eq!(
                        region["proof"]["downstream"]["tail_consumers"]
                            .as_array()
                            .unwrap()
                            .len(),
                        1
                    );
                    let (_, tables) = decision(&artifact);
                    let reduction = reduction_proof(&tables, form);
                    assert_eq!(reduction["work"]["all_active_visits_read"], true);
                    assert_eq!(
                        region["proof"]["downstream"]["consuming_read_sites"],
                        json!([reduction["read"]])
                    );
                    let all_values: Vec<_> = (0..=u8::MAX).collect();
                    let cases: [(&str, &[u8], u64); 5] = [
                        ("empty", &[], 0),
                        ("repeated", &[7, 7, 7], 1),
                        ("alternating", &[0, 255, 0, 255], 2),
                        ("all-byte-values", &all_values, 256),
                        ("mixed", &[0, 255, 255, 7], 3),
                    ];
                    for (case, input, count) in cases {
                        let requested = u64::try_from(input.len()).unwrap();
                        let result = call(&jit, &artifact, output, input, 0, requested).unwrap();
                        assert_eq!(result, Data::U64(count), "{form}/{case}");
                        println!("counter JIT {form}/{case} = {count}");
                    }
                }
                "dispatch" => {
                    let same = [7; 512];
                    assert_eq!(
                        call(&jit, &artifact, output, &same, 0, 511).unwrap(),
                        Data::U64(3)
                    );
                    assert_eq!(
                        call(&jit, &artifact, output, &same, 0, 512).unwrap(),
                        Data::U64(9)
                    );
                }
                _ => {
                    let sample = [7, 7, 7, 7, 7, 7, 7, 7, 255];
                    assert_eq!(
                        call(&jit, &artifact, output, &sample, 0, 9).unwrap(),
                        expected(&[7])
                    );
                }
            }
            println!("sampler JIT {form}/{name}: passed");
        }
    }
    let alias_entry = format!(
        "{}
aliases(input<[u8]>, at<u64>, requested<u64>) => (out<([u8],[u8])>) :=
  used := [0u8 | index <- 0u64..=256u64, index < 256u64]
  marked := optimal-sample-used(used, input, at, bt-minimum(requested, 4096u64), 0u64)
  out := (used, marked).
aliases{ARGUMENTS}",
        definitions()
    );
    let (artifacts, output) = artifacts(&alias_entry);
    for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        assert_eq!(
            call(&jit, &artifact, output, &[0, 7, 255], 0, 3).unwrap(),
            Data::Tuple(vec![expected(&[]), expected(&[0, 7, 255])].into())
        );
        println!("sampler JIT {form}/live-table-alias: earlier table unchanged");
    }
}

fn reduction_proof(tables: &Json, form: &str) -> Json {
    let [region] = tables["reductions"].as_array().unwrap().as_slice() else {
        panic!("{form}: {tables}");
    };
    assert_eq!(region["status"], "certified", "{form}: {region}");
    assert_eq!(region["consumed"], true);
    let proof = &region["proof"];
    assert_eq!(proof["cursor_seed"], 0);
    assert_eq!(proof["accumulator_seed"], 0);
    assert_eq!(proof["exclusive_end"], 256);
    assert_eq!(proof["sum_upper_bound"], 65_280);
    let work = &proof["work"];
    assert_eq!(work["active_visits"], 256);
    assert_eq!(work["maximum_reads"], 256);
    assert_eq!(work["increments"], 256);
    assert_eq!(work["terminal_visits"], 1);
    assert_eq!(work["terminal_reads"], 0);
    assert_eq!(work["total_visits"], 257);
    assert!(work["parent_activations"].is_null());
    assert!(work["selected_machine_work"].is_null());
    println!("reduction planner {form}: {region}");
    proof.clone()
}

#[test]
fn checked_nested_byte_table_reduces_unrestricted_u8_and_refuses_stalled_cursor() {
    let valid = format!(
        "{}optimal-used-count(input<[u8]>, 0u64, 0u64)\n",
        definitions()
    );
    let stalled = valid.replace(
        "used, index + 1u64, count + byte",
        "used, index, count + byte",
    );
    for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&stalled).0) {
        let (_, tables) = decision(&artifact);
        let reduction = &tables["reductions"][0];
        assert_eq!(reduction["status"], "refused", "{form}: {tables}");
        assert!(
            reduction["reason"]
                .as_str()
                .unwrap()
                .contains("unit increment")
        );
        println!("stalled reduction planner {form}: {reduction}");
    }
    let (forms, output) = artifacts(&valid);
    for (form, artifact) in ["source", "decoded"].into_iter().zip(forms) {
        let (_, tables) = decision(&artifact);
        let proof = reduction_proof(&tables, form);
        assert_eq!(proof["work"]["all_active_visits_read"], false);
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let mut two = [0; 256];
        two[255] = 2;
        for (row, sum) in [(two.as_slice(), 2), (&[255; 256], 65_280), (&[9], 9)] {
            let memory = ManagedMemoryBudget::new(64 * 1024 * 1024);
            let args = inputs(&artifact, &[("input", matrix(row))], &memory);
            let mut result = vec![None; artifact.outputs().len()];
            jit.evaluate_into(&args, &mut result, limits(), &memory)
                .unwrap();
            assert_eq!(
                result[output]
                    .as_ref()
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                Data::U64(sum)
            );
            println!("reduction JIT {form}/row-length-{}: sum {sum}", row.len());
        }
    }
}

#[test]
fn checked_nested_byte_table_bounds_direct_prefix_reads_by_the_initialized_row() {
    let direct = definitions()
        .replace("index < 256u64", "index < 16u64")
        .replace(
            "count + byte(used, index)",
            "count + byte-readable(used, index)",
        );
    let sampler = MARKS.replace("0u64..=256u64, index < 256u64", "0u64..=255u64");
    let safe = format!(
        "{direct}{sampler}optimal-used-count(marks(input<[u8]>, offset<u64>, requested<u64>), 0u64, 0u64)\n"
    );
    let (forms, output) = artifacts(&safe);
    for (form, artifact) in ["source", "decoded"].into_iter().zip(forms) {
        let (_, tables) = decision(&artifact);
        let region = &tables["reductions"][0];
        assert_eq!(region["status"], "certified", "{form}: {tables}");
        assert_eq!(region["proof"]["exclusive_end"], 16);
        assert_eq!(region["proof"]["known_row_length"], 256);
        assert_eq!(region["proof"]["work"]["all_active_visits_read"], true);
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let result = call(&jit, &artifact, output, &[0, 7, 15, 16, 255], 0, 5).unwrap();
        assert_eq!(result, Data::U64(3));
        println!("direct prefix reduction {form}: {result:?}");
    }
    for source in [
        safe.replace("index < 16u64", "index < 257u64"),
        format!("{direct}optimal-used-count(input<[u8]>, 0u64, 0u64)\n"),
    ] {
        for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&source).0) {
            let (_, tables) = decision(&artifact);
            let region = &tables["reductions"][0];
            assert_eq!(region["status"], "refused", "{form}: {tables}");
            assert_eq!(
                region["reason"],
                "direct U8 reduction requires the visited range inside a proven row"
            );
        }
    }
}

#[test]
fn checked_nested_byte_table_refuses_active_u16_and_terminal_replacements() {
    let original = source("marks");
    let active = original.replace(
        "  ~next := used\n  next[byte(input, at) + 1u64] = 1u8",
        "  ~scratch := [0u16, 0u16]\n  scratch[at + 1u64] = 1u16\n  ~next := used\n  next[byte(input, at + sequence/length(scratch) - 2u64) + 1u64] = 1u8",
    );
    let terminal = original
        .replace("optimal-sample-used(used<[u8]>", "replace-terminal(used<[u8]>) => (out<[u8]>) :=\n  ~next := used\n  next[1u64] = 2u8\n  out := next.\n\noptimal-sample-used(used<[u8]>")
        .replace("| false => next).", "| false => replace-terminal(next)).");
    for (name, source) in [("active-u16", active), ("terminal", terminal)] {
        for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&source).0) {
            let (error, tables) = decision(&artifact);
            let refusal = &tables["regions"][0];
            assert_eq!(
                refusal["status"], "refused",
                "{name}/{form}: {error:?} {tables}"
            );
            assert_eq!(
                refusal["reason"],
                "indexed replacement is outside the certified active write"
            );
            let site = refusal["site"].as_u64().unwrap() as usize;
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let plan = jit.descriptor().plan();
            let NativeIterationAction::LibraryCall {
                template, operands, ..
            } = plan.blocks()[site].action()
            else {
                panic!("{name}/{form}: {}", refusal);
            };
            assert_eq!(
                template.primitive(),
                mech_engine::native_artifact::NativeCollectionPrimitive::MatrixIndexedReplace
            );
            let row = plan.values()[operands[0].get() as usize]
                .definition()
                .body();
            let width = if name == "active-u16" {
                mech_core::IntegerWidth::W16
            } else {
                mech_core::IntegerWidth::W8
            };
            assert!(
                matches!(row, mech_core::SchemaBody::Matrix { element, .. }
                if **element == mech_core::SchemaBody::UnsignedInteger(width)),
                "{name}/{form}: {row:?}"
            );
            println!("sampler planner {name}/{form}: {refusal}");
        }
    }
}

#[test]
fn checked_nested_byte_table_withholds_attribution_after_reader_changes_row() {
    let source = format!(
        "{}{MARKS}
replace-first(row<[u8]>) => (out<[u8]>) :=
  ~updated := row
  updated[1u64] = 2u8
  out := updated.
late-read(row<[u8]>, index<u64>, sum<u64>) => (out<u64>) :=
  out := ((index < 1u64)?
    | true => late-read(replace-first(row), index + 1u64, sum)
    | false => sum + byte(row, 0u64)).
late-read(marks(input<[u8]>, offset<u64>, requested<u64>), 0u64, 0u64)
",
        definitions()
    );
    let (forms, output) = artifacts(&source);
    for (form, artifact) in ["source", "decoded"].into_iter().zip(forms) {
        let (_, tables) = decision(&artifact);
        let regions = tables["regions"].as_array().unwrap();
        let certified: Vec<_> = regions
            .iter()
            .filter(|r| r["status"] == "certified")
            .collect();
        let [sampler] = certified.as_slice() else {
            panic!("{form}: {tables}");
        };
        assert_eq!(sampler["consumed"], true);
        let downstream = &sampler["proof"]["downstream"];
        assert_eq!(downstream["tail_consumers"].as_array().unwrap().len(), 1);
        assert_eq!(downstream["consuming_read_sites"], json!([]));
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        assert_eq!(
            call(&jit, &artifact, output, &[0], 0, 1).unwrap(),
            Data::U64(2)
        );
        println!("changed reader planner {form}: {downstream}");
        println!("changed reader JIT {form}: returned 2 from the replacement row");
    }
}

#[test]
fn checked_nested_byte_table_composes_private_sampler_reduction_and_owned_append() {
    let witness = format!(
        "{}
mark-prefix(input<[u8]>, output<[u8]>) => (out<[u8]>) :=
  used := [0u8 | index <- 0u64..=256u64, index < 256u64]
  sampled := optimal-sample-used(used, input, 0u64, bt-minimum(sequence/length(input), 4096u64), 0u64)
  count := optimal-used-count(sampled, 0u64, 0u64)
  marker := ((count == 0u64)? | true => 0u8 | false => 1u8)
  out := sequence/append(output, marker).
mark-prefix(input<[u8]>, output<[u8]>)
",
        definitions()
    );
    let unowned = witness.replace("sequence/append(output, marker)", "sequence/append(sampled, marker)");
    for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&witness).0) {
        let mut report = NativeCompilationReport::default();
        let object = mech_gpu::native_artifact::emit_checked_compact_library_object(
            &artifact,
            &mech_stdlib::source_catalog(),
            &NativeCompilerConfiguration::capture([]),
            NativeCompileLimits::default(),
            "nested_byte_table",
            Some(&mut report),
        ).expect("the composed proof must reach the public checked adapter");
        let contract = object.contract();
        assert_eq!(contract.append_site_count(), 1, "{form}");
        assert!(contract.fixed_work() > 4096 && contract.native_stack_bytes() > 0, "{form}");
        let report = report.json(&Json::Null);
        let tables = &report["checked_admission_inventory"]["nested_byte_tables"];
        assert!(tables["first_outstanding"].is_null(), "{form}: {tables}");
        assert_eq!(tables["whole_entry"]["selected_code"], "established", "{form}");
        assert_eq!(tables["regions"][0]["consumed"], true, "{form}");
        assert_eq!(tables["reductions"][0]["consumed"], true, "{form}");
    }
    for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&unowned).0) {
        let (error, tables) = decision(&artifact);
        assert!(
            matches!(error, NativeCompileError::InvalidPlan { reason, .. }
                if reason.contains("owned append to a separate borrowed prefix")),
            "{form}: {error:?}, {tables}"
        );
        assert_eq!(tables["regions"][0]["consumed"], true, "{form}");
        assert_eq!(tables["reductions"][0]["consumed"], true, "{form}");
        assert_eq!(tables["whole_entry"]["selected_code"], "not reached", "{form}");
    }
}
