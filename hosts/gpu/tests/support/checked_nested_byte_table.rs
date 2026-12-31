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
#[path = "checked_packed_header.rs"]
mod checked_packed_header;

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
    assert!(proof["carrier_frame"].is_array(), "{proof}");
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

fn repeat_scan_definitions() -> String {
    let shared = include_str!("../../../../libraries/mechdeflate/mechdeflate.mec");
    let level6 = include_str!("../../../../libraries/mechdeflate/level6.mec");
    let section = |source: &'static str, first: &str, next: &str| {
        &source[source.find(first).unwrap()..source.find(next).unwrap()]
    };
    [
        "+> bits\n+> sequence\n",
        section(shared, "\nbyte-readable(", "\n// from_le_bytes"),
        section(shared, "\nbt-word32(", "\nbt-narrow16("),
        section(shared, "\nbt-minimum(", "\nbt-saturating-sub("),
        section(shared, "\nhuff-get32(", "\nhuff-get64("),
        section(shared, "\nhuff-set32(", "\nhuff-set64("),
        section(level6, "\nlevel6-mix-key(", "\nlevel6-repeat-sample("),
        section(level6, "\nlevel6-repeat-sample(", "\nlevel6-sparse-anchors-span("),
    ].concat()
}

#[test]
fn checked_history_scan_executes_the_final_window_and_ninth_repeat() {
    let source = format!("{}\n
window(input<[u8]>, offset<u64>, requested<u64>) => (out<bool>) :=
  seen := [0u32 | i <- 0u64..=255u64]
  out := level6-repeat-sample(input, seen, offset, requested, 0u64, 0u64).
window{ARGUMENTS}", repeat_scan_definitions());
    let mut bytes = [0u8; 4096];
    let mut state = 1u32;
    let begin = bytes.len() - 131;
    for byte in &mut bytes[begin..] {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        *byte = (state >> 24) as u8;
    }
    let slot = |key: u32| (key.wrapping_mul(506_832_829) >> 24) as usize;
    let key_for_slot = |wanted| (1..u32::MAX).find(|&key| slot(key) == wanted).unwrap();
    bytes[begin..begin + 4].copy_from_slice(&key_for_slot(0).to_le_bytes());
    let final_read = bytes.len() - 4;
    bytes[final_read..].copy_from_slice(&key_for_slot(255).to_le_bytes());

    let mut history = [0u32; 256];
    let mut repeats = 0;
    let mut anchors = 0;
    for position in begin..begin + 128 {
        assert!(repeats <= 8);
        let key = u32::from_le_bytes(bytes[position..position + 4].try_into().unwrap());
        repeats += usize::from(history[slot(key)] == key);
        anchors += usize::from(key & 15 == 0);
        history[slot(key)] = key;
    }
    assert_eq!(begin + 127, final_read);
    assert_ne!(history[0], 0);
    assert_eq!(history[255], key_for_slot(255));
    assert!(repeats <= 8 && anchors >= 2);
    let (programs, output) = artifacts(&source);
    for (form, artifact) in ["source", "decoded"].into_iter().zip(programs) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        assert_eq!(
            call(&jit, &artifact, output, &bytes, begin as u64, (begin + 128) as u64).unwrap(),
            Data::Bool(true), "{form}/final-window"
        );
        // An attempted tenth read would exceed this input. The ninth repeated
        // zero key terminates the scan with a false result.
        assert_eq!(
            call(&jit, &artifact, output, &[0; 12], 0, 128).unwrap(),
            Data::Bool(false), "{form}/ninth-repeat"
        );
    }
}

#[test]
fn checked_history_scan_requires_window_index_and_updated_owner() {
    let source = format!("{}\n
probe(input<[u8]>, output<[u8]>) => (out<[u8]>) :=
  length := sequence/length(input)
  sparse := ((length >= 4096u64 && length <= 65535u64)?
    | true => level6-sparse-repeats(input, 0u64, length - 131u64)
    | false => false)
  mark := (sparse? | true => 1u8 | false => 0u8)
  out := sequence/append(output, mark).
probe(input<[u8]>, output<[u8]>)
", repeat_scan_definitions());
    for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&source).0) {
        let mut report = NativeCompilationReport::default();
        let result = mech_gpu::native_artifact::emit_checked_compact_library_object(
            &artifact, &mech_stdlib::source_catalog(),
            &NativeCompilerConfiguration::capture([]), NativeCompileLimits::default(),
            "history_scan", Some(&mut report),
        );
        let report = report.json(&Json::Null);
        let tables = &report["checked_admission_inventory"]["nested_byte_tables"];
        let scan = &tables["repeat_scans"][0];
        assert_eq!(scan["consumed"], true, "{form}: {:?}, {tables}", result.as_ref().err());
        assert_eq!(scan["proof"]["maximum_windows"], 17, "{form}");
        assert_eq!(scan["proof"]["active_visits"], 128, "{form}");
        assert_eq!(scan["proof"]["terminal_visits"], 1, "{form}");
        assert_eq!(scan["proof"]["history_slot_maximum"], 255, "{form}");
        assert!(result.is_ok(), "{form}: {:?}, {tables}", result.err());
    }
    for (case, broken, reason) in [
        ("window", source.replace("position + 128u64", "position + 129u64"), "finite four-byte window"),
        ("slot", source.replace("level6-mix-key(key), 24u64", "level6-mix-key(key), 23u64"), "selector exceeds"),
        ("backedge", source.replace("input, next, position + 1u64", "input, seen, position + 1u64"), "carry its updated private row"),
    ] {
        for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&broken).0) {
            let (error, tables) = decision(&artifact);
            assert!(
                matches!(error, NativeCompileError::InvalidPlan { reason: found, .. } if found.contains(reason)),
                "{case}/{form}: {error:?}, {tables}"
            );
            assert_eq!(tables["repeat_scans"][0]["status"], "refused", "{case}/{form}");
        }
    }
}

#[test]
fn checked_literal_tally_bounds_both_block_endpoints() {
    let shared = include_str!("../../../../libraries/mechdeflate/mechdeflate.mec");
    let get8 = &shared[shared.find("\nhuff-get8(").unwrap()..shared.find("\nhuff-get32(").unwrap()];
    let tally = &shared[shared.find("\noptimal-literal-count-step(").unwrap()
        ..shared.find("\noptimal-choose-all-literals(").unwrap()];
    let source = format!("{}{get8}{tally}
probe(input<[u8]>, output<[u8]>) => (out<[u8]>) :=
  begin := 1u64
  limit := begin + bt-minimum(sequence/length(input) - begin, 65535u64)
  end := ((limit - begin >= 8192u64)? | true => begin + (limit - begin) / 2u64 | false => limit)
  frequencies := [0u32 | i <- 0u64..=320u64, i < 320u64]
  counts := optimal-literal-counts(input, begin, end - begin, 0u64, frequencies)
  count := huff-get32(counts, 0u64)
  mark := ((count == 0u32)? | true => 0u8 | false => 1u8)
  out := sequence/append(output, mark).
probe(input<[u8]>, output<[u8]>)
", repeat_scan_definitions());
    for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&source).0) {
        let mut report = NativeCompilationReport::default();
        let result = mech_gpu::native_artifact::emit_checked_compact_library_object(
            &artifact, &mech_stdlib::source_catalog(),
            &NativeCompilerConfiguration::capture([]), NativeCompileLimits::default(),
            "literal_tally", Some(&mut report),
        );
        let report = report.json(&Json::Null);
        let tables = &report["checked_admission_inventory"]["nested_byte_tables"];
        assert_eq!(tables["tallies"][0]["consumed"], true, "{form}: {:?}, {tables}", result.as_ref().err());
        assert_eq!(tables["tallies"][0]["proof"]["span"], 65_535, "{form}");
        assert_eq!(tables["tallies"][0]["proof"]["visits"], 65_536, "{form}");
        assert!(result.is_ok(), "{form}: {:?}, {tables}", result.err());
    }
    let wide = source.replace("65535u64", "4294967296u64");
    for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&wide).0) {
        let (error, tables) = decision(&artifact);
        assert!(
            matches!(error, NativeCompileError::InvalidPlan { reason, .. } if reason.contains("finite span")),
            "{form}: {error:?}, {tables}"
        );
        assert_eq!(tables["tallies"][0]["status"], "refused", "{form}");
    }
}

const ALPHABET: &str = include_str!("../fixtures/native/alphabet_phase_witness.mec");

#[test]
fn checked_alphabet_counts_the_final_body_and_its_two_initializers() {
    let (programs, output) = artifacts(ALPHABET);
    for (form, artifact) in ["source", "decoded"].into_iter().zip(programs) {
        let catalog = mech_stdlib::source_catalog();
        let mut report = NativeCompilationReport::default();
        mech_gpu::native_artifact::emit_checked_compact_library_object(
            &artifact,
            &catalog,
            &NativeCompilerConfiguration::capture([]),
            NativeCompileLimits::default(),
            "alphabet_activation",
            Some(&mut report),
        )
        .unwrap_or_else(|error| panic!("{form}: {error:?}; {}", report.json(&Json::Null)));
        let report = report.json(&Json::Null);
        let tables = &report["checked_admission_inventory"]["nested_byte_tables"];
        let [phase] = tables["phases"].as_array().unwrap().as_slice() else {
            panic!("{form}: {tables}");
        };
        assert_eq!(phase["consumed"], true);
        let proof = &phase["proof"];
        assert_eq!(proof["body_visits"], 3);
        assert_eq!(proof["backedge_visits"], 2);
        assert_eq!(proof["emitted_elements"], 678);
        assert_eq!(proof["filter_evaluations"], 684);
        assert_eq!(proof["collection_terminal_visits"], 6);
        let [entries, words] = proof["rows"].as_array().unwrap().as_slice() else {
            panic!("{form}: {proof}");
        };
        for row in [entries, words] {
            assert_eq!(row["lengths"], json!([288, 32, 19]));
            assert_eq!(row["visits"], json!([290, 34, 21]));
        }
        let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        for (input, count) in [(&[][..], 0), (&[0, 255][..], 3)] {
            let memory = ManagedMemoryBudget::new(64 * 1024 * 1024);
            let args = inputs(&artifact, &[("input", matrix(input)), ("output", matrix(&[42]))], &memory);
            let mut values = vec![None; artifact.outputs().len()];
            jit.evaluate_into(&args, &mut values, limits(), &memory).unwrap();
            assert_eq!(
                values[output].as_ref().unwrap().canonical_data_draft().unwrap(),
                matrix(&[42, count]),
                "{form}/{input:?}",
            );
        }
        println!("checked alphabet {form}: {proof}");
    }
}

#[test]
fn checked_alphabet_rejects_stalled_unbounded_and_inconsistent_phase_rows() {
    let inconsistent = ALPHABET.replace(
        "  words := [0u32 | i <- 0u64..=symbols, i < symbols]",
        "  different := (alphabet? | 0u64 => 288u64 | 1u64 => 31u64 | * => 19u64)\n  words := [0u32 | i <- 0u64..=different, i < different]",
    );
    for (case, source, reason) in [
        ("stalled", ALPHABET.replace("alphabet + 1u64", "alphabet"), "guarded unit advance"),
        ("unbounded", ALPHABET.replace("alphabet < 2u64", "alphabet < sequence/length(input)"),
            "guarded unit advance"),
        ("inconsistent", inconsistent, "matching finite zero-row bounds"),
    ] {
        for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts(&source).0) {
            let (error, tables) = decision(&artifact);
            assert!(
                matches!(error, NativeCompileError::InvalidPlan { reason: actual, .. } if actual.contains(reason)),
                "{form}/{case}: {error:?}; {tables}",
            );
            assert_eq!(tables["phases"][0]["status"], "refused", "{form}/{case}");
        }
    }
}

#[test]
fn packed_huffman_gather_and_sort_preserve_the_highest_symbol_in_each_phase() {
    let definitions = include_str!("../../../../libraries/mechdeflate/mechdeflate.mec");
    let (definitions, _) = definitions
        .rsplit_once("\ndeflate-compress-into(input<[u8]>, output<[u8]>)")
        .unwrap();
    let probe = format!(
        "{definitions}
gather-probe(frequencies<[u32]>, symbols<u64>, frequency-start<u64>) => (out<(u64,u64,u64)>) :=
  scratch := [0u32 | i <- 0u64..=symbols, i < symbols]
  (keys, used) := huff-pack-active-symbols(frequencies, frequency-start, symbols, 0u64, scratch, 0u64)
  sorted := huff-sort-key-gaps(keys, used, 4362938489u64)
  first := ((used > 0u64)? | true => huff-word(huff-get32(sorted, 0u64)) | false => 0u64)
  last := ((used > 0u64)? | true => huff-word(huff-get32(sorted, used - 1u64)) | false => 0u64)
  out := (used, bits/and(first, 1023u64), bits/and(last, 1023u64)).

gather-probe(frequencies<[u32]>, symbols<u64>, start<u64>)
"
    );
    let (programs, output) = embedded_artifacts(&probe);
    for (form, artifact) in ["source", "decoded"].into_iter().zip(programs) {
        let catalog = mech_stdlib::source_catalog();
        let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        for (symbols, start) in [(288_u64, 0_u64), (32, 288), (19, 0)] {
            for used in [0, 1, 2, symbols] {
                let mut frequencies = [0_u32; 320];
                if used == symbols {
                    for ordinal in 0..symbols {
                        frequencies[(start + ordinal) as usize] = (symbols - ordinal) as u32;
                    }
                } else {
                    if used > 0 {
                        frequencies[(start + symbols - 1) as usize] = 7;
                    }
                    if used > 1 {
                        frequencies[start as usize] = 11;
                    }
                }
                let row = Data::Matrix(frequencies.into_iter().map(Data::U32).collect::<Vec<_>>().into());
                let memory = ManagedMemoryBudget::new(64 * 1024 * 1024);
                let args = inputs(&artifact, &[
                    ("frequencies", row), ("symbols", Data::U64(symbols)), ("start", Data::U64(start)),
                ], &memory);
                let mut values = vec![None; artifact.outputs().len()];
                jit.evaluate_into(&args, &mut values, limits(), &memory).unwrap();
                let first = if used > 0 { symbols - 1 } else { 0 };
                let last = if used == 1 { first } else { 0 };
                assert_eq!(
                    values[output].as_ref().unwrap().canonical_data_draft().unwrap(),
                    Data::Tuple(vec![Data::U64(used), Data::U64(first), Data::U64(last)].into()),
                    "{form}/symbols={symbols}/used={used}"
                );
            }
            println!("packed gather and sort {form} for {symbols} symbols");
        }
    }
}

fn huffman_tree_definitions() -> &'static str {
    include_str!("../../../../libraries/mechdeflate/mechdeflate.mec")
        .rsplit_once("\ndeflate-compress-into(input<[u8]>, output<[u8]>)")
        .unwrap().0
}

#[test]
fn packed_huffman_tree_preserves_symbols_and_links_parents() {
    let source = format!(
        "{}
tree-probe(frequencies<[u32]>, symbols<u64>, start<u64>) => (out<([u32],[u32],u64)>) :=
  scratch := [0u32 | i <- 0u64..=symbols, i < symbols]
  (sorted, used) := huff-packed-sort-symbols(symbols, frequencies, start, scratch)
  tree := ((used < 2u64)?
    | true => huff-make-packed-degenerate(sorted, used, scratch)
    | false => huff-build-tree(sorted, used))
  out := (sorted, tree, used).
tree-probe(frequencies<[u32]>, symbols<u64>, start<u64>)
",
        huffman_tree_definitions()
    );
    let (programs, output) = embedded_artifacts(&source);
    for (form, artifact) in ["source", "decoded"].into_iter().zip(programs) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let mut merge_cases = [false; 3];
        for (symbols, start) in [(288usize, 0usize), (32, 288), (19, 0)] {
            for (case, active) in [
                ("empty", vec![]),
                ("single", vec![7]),
                ("two", vec![2, 1]),
                ("mixed", vec![1, 1, 3, 5]),
                ("all-equal", vec![2; symbols]),
            ] {
                let used = active.len();
                let mut frequencies = [0_u32; 320];
                let mut sorted: Vec<_> = active.into_iter().enumerate().map(|(i, frequency)| {
                    let symbol = symbols - 1 - i;
                    frequencies[start + symbol] = frequency;
                    (frequency << 10) | symbol as u32
                }).collect();
                sorted.sort_unstable();
                sorted.resize(symbols, 0);
                let mut expected = sorted.clone();
                match used {
                    0 | 1 => {
                        expected.fill(0);
                        expected[0] = 65536;
                        let symbol = if used == 0 { 1 } else { symbols - 1 };
                        expected[symbol] = 65537;
                    }
                    _ => {
                        let (mut leaf, mut branch) = (0, 0);
                        for built in 0..used - 1 {
                            let take_leaves = if leaf + 2 <= used
                                && (branch == built || sorted[leaf + 1] & !1023 <= expected[branch] & !1023)
                            {
                                2
                            } else if built - branch >= 2
                                && (leaf == used || expected[branch + 1] & !1023 < sorted[leaf] & !1023)
                            {
                                0
                            } else {
                                1
                            };
                            merge_cases[take_leaves] = true;
                            assert!(used - leaf >= take_leaves);
                            let take_branches = 2 - take_leaves;
                            assert!(built - branch >= take_branches);
                            let frequency = sorted[leaf..leaf + take_leaves].iter()
                                .chain(&expected[branch..branch + take_branches])
                                .fold(0_u32, |sum, word| sum.wrapping_add(word & !1023));
                            for previous in branch..branch + take_branches {
                                assert!(previous < built);
                                expected[previous] = (built as u32) << 10 | (sorted[previous] & 1023);
                            }
                            expected[built] = frequency | (sorted[built] & 1023);
                            leaf += take_leaves;
                            branch += take_branches;
                            assert_eq!(leaf + branch, 2 * (built + 1));
                        }
                        let root = used - 2;
                        for (node, &word) in expected[..root].iter().enumerate() {
                            let parent = (word >> 10) as usize;
                            assert!((node + 1..=root).contains(&parent));
                        }
                        assert_eq!(expected[root + 1..], sorted[root + 1..]);
                    }
                }
                let row = |words: &[u32]| Data::Matrix(words.iter().copied().map(Data::U32).collect::<Vec<_>>().into());
                let memory = ManagedMemoryBudget::new(64 * 1024 * 1024);
                let arguments = inputs(&artifact, &[
                    ("frequencies", row(&frequencies)), ("symbols", Data::U64(symbols as u64)),
                    ("start", Data::U64(start as u64)),
                ], &memory);
                let mut values = vec![None; artifact.outputs().len()];
                jit.evaluate_into(&arguments, &mut values, limits(), &memory).unwrap();
                assert_eq!(
                    values[output].as_ref().unwrap().canonical_data_draft().unwrap(),
                    Data::Tuple(vec![row(&sorted), row(&expected), Data::U64(used as u64)].into()),
                    "{form}/{case}/{symbols}",
                );
            }
        }
        assert_eq!(merge_cases, [true; 3], "{form}");
    }
}

fn packed_header_frontier() -> String {
    format!(
        "{}
tree-frontier(input<[u8]>, output<[u8]>) => (out<[u8]>) :=
  ~freqs := [0u32 | ordinal <- 0u64..=320u64, ordinal < 320u64]
  freqs[2u64] = 1u32
  freqs[288u64] = 2u32
  build := optimal-build-parse-codes(freqs, deflate-table-permutation, deflate-table-reversed, sequence/length(input) == 0u64)
  size := sequence/length(build.tallied.codewords)
  out := sequence/append(output, huff-byte(size)).
tree-frontier(input<[u8]>, output<[u8]>)
",
        huffman_tree_definitions()
    )
}

#[test]
fn checked_huffman_tree_requires_the_exact_queue_and_row_transitions() {
    let source = packed_header_frontier();
    for (case, probe) in [
        ("original", source.clone()),
        ("stalled", source.replace("(next, next-leaf, next-branch, built + 1u64)", "(next, next-leaf, next-branch, built)")),
        ("selector", source.replace("huff-set32(a, branch, huff-packed(bits/or(parent", "huff-set32(a, built, huff-packed(bits/or(parent")),
        ("wrong-row", source.replace("huff-build-tree-loop(next, next-leaf", "huff-build-tree-loop(a, next-leaf")),
        ("extra-write", source.replace("  sym-e := bits/and(huff-word(huff-get32(second, built)), 1023u64)", "  ~extra := second\n  extra[1u64] = 1u32\n  sym-e := bits/and(huff-word(huff-get32(second, built)), 1023u64)").replace("huff-set32(second, built, huff-packed(bits/or(frequency, sym-e)))", "huff-set32(extra, built, huff-packed(bits/or(frequency, sym-e)))")),
        ("width-selector", source.replace("huff-set32(entries, sym, entry).", "huff-set32(entries, sym + 1u64, entry).")),
        ("sort-key", source.replace("huff-insert-gapped-key(words, gap, at, huff-get32(words, at))", "huff-insert-gapped-key(words, gap, at, huff-get32(words, 0u64))")),
    ] {
        if case != "original" {
            assert_ne!(probe, source, "{case}");
        }
        for (form, artifact) in ["source", "decoded"].into_iter().zip(embedded_artifacts(&probe).0) {
            let (_, tables) = decision(&artifact);
            let [tree] = tables["huffman_trees"].as_array().unwrap().as_slice() else {
                panic!("{form}/{case}: {tables}");
            };
            if matches!(case, "original" | "width-selector") {
                assert_eq!(tree["consumed"], true, "{form}: {tree}");
                let proof = &tree["proof"];
                assert_eq!(proof["visits"], json!([288, 32, 19]));
                assert_eq!(proof["maximum_active_merges"], json!([287, 31, 18]));
                assert_eq!(proof["copy_bytes_by_phase"], json!([1152, 128, 76]));
                assert_eq!(proof["maximum_reads_per_merge"], 5);
                assert_eq!(proof["maximum_writes_per_merge"], 3);
                assert_eq!(proof["terminal_visits"], 1);
                assert_eq!(proof["terminal_reads"], 0);
                assert_eq!(proof["terminal_writes"], 0);
                assert_eq!(proof["root"], "used - 2");
                let [lengths] = tables["huffman_lengths"].as_array().unwrap().as_slice() else {
                    panic!("{form}: {tables}");
                };
                assert_eq!(lengths["consumed"], true);
                assert_eq!(lengths["clamp_consumed"], true);
                assert_eq!(lengths["proof"]["depth_limits"], json!([14, 15, 7]));
                assert_eq!(lengths["proof"]["visits"], json!([287, 31, 18]));
                assert_eq!(lengths["proof"]["maximum_slots"], json!([288, 32, 19]));
                assert_eq!(lengths["proof"]["clamp"]["maximum_visits"], 14);
                let widths = tables["huffman_widths"].as_array().unwrap();
                if case == "original" {
                    let [width] = widths.as_slice() else { panic!("{form}: {widths:?}") };
                    assert_eq!(width["consumed"], true);
                    assert_eq!(width["symbols_consumed"], true);
                    assert_eq!(width["proof"]["visits"], json!([15, 16, 8]));
                    assert_eq!(width["proof"]["maximum_total_symbol_updates"], json!([288, 32, 19]));
                    let [starts] = tables["huffman_starts"].as_array().unwrap().as_slice() else {
                        panic!("{form}: {tables}");
                    };
                    let [canonical] = tables["huffman_canonical"].as_array().unwrap().as_slice() else {
                        panic!("{form}: {tables}");
                    };
                    assert_eq!(starts["consumed"], true);
                    assert_eq!(starts["proof"]["visits"], json!([14, 15, 7]));
                    assert_eq!(starts["proof"]["selector_bounds"], json!([3, 16]));
                    assert_eq!(canonical["consumed"], true);
                    assert_eq!(canonical["proof"]["visits"], json!([289, 33, 20]));
                    assert_eq!(canonical["proof"]["maximum_width"], 15);
                    let trims = tables["huffman_trims"].as_array().unwrap();
                    assert_eq!(trims.len(), 2);
                    assert!(trims.iter().all(|trim| trim["consumed"] == true));
                    assert_eq!(trims[0]["proof"]["result_bounds"], json!([257, 288]));
                    assert_eq!(trims[1]["proof"]["result_bounds"], json!([289, 320]));
                } else {
                    assert!(widths.is_empty(), "{form}/{case}: {widths:?}");
                }
            } else {
                assert_eq!(tree["status"], "refused", "{form}/{case}: {tree}");
            }
        }
    }
}
