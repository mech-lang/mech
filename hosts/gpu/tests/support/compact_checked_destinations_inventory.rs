use super::*;
use serde_json::{Value, json};
#[path = "compact_checked_iteration_inventory.rs"]
mod lexical;

fn stage(report: &NativeCompilationReport) -> Value {
    let data = report.json(&Value::Null);
    data["stages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["stage"] == "native_plan")
        .unwrap()["elapsed_ns"]
        .clone()
}
#[test]
fn typed_definition_permission_is_explicit() {
    let pair = artifacts(&framing(BYPASS)).0;
    let mut original = None;
    for (form, a) in ["source", "bytecode"].into_iter().zip(&pair) {
        let config = config();
        let catalog = mech_stdlib::source_catalog();
        let mut budget = limits(a.inputs().len());
        budget.max_definition_table_bytes = 1;
        let err = emit_checked_compact_object(a, &catalog, &config, budget, "permission", None)
            .err()
            .unwrap();
        let NativeCompileError::DefinitionTableLimit {
            stage,
            required,
            limit,
        } = err
        else {
            panic!("expected typed definition-table refusal, got {err}");
        };
        assert_eq!(limit, 1);
        assert!(required > limit && !stage.is_empty());
        if let Some(first) = original.replace((stage, required, limit)) {
            assert_eq!(first, (stage, required, limit));
        }
        println!(
            "definition-permission form={form} stage={stage} required={required} limit={limit}"
        );
        emit(a, "permission", None).unwrap();
    }
}
#[test]
fn full_encoder_canonical_admission_inventory() {
    crate::with_compiler_stack(encoder_inventory);
}

fn encoder_inventory() {
    let src = format!(
        "{}deflate-compress-into(input<[u8]>, output<[u8]>)\n",
        assembly::COMPONENTS
    );
    assert_eq!(src.len(), 164243);
    let hash = digest(src.as_bytes());
    assert_eq!(
        hash,
        "55cb2e698afb73da536164504b991dd514be855c9f4da9c3aadd046a55e1dba4"
    );
    let pair = artifacts(&src).0;
    let mut budget = limits(2);
    let mut attempts = Vec::new();
    loop {
        let mut observations = Vec::new();
        for (form, a) in ["source", "bytecode"].into_iter().zip(&pair) {
            let mut report = NativeCompilationReport::default();
            let err = emit_checked_compact_object(
                a,
                &mech_stdlib::source_catalog(),
                &config(),
                budget,
                "encoder",
                Some(&mut report),
            )
            .err()
            .expect("complete encoder requires wider checked admission");
            let ns = stage(&report);
            println!(
                "encoder-lowering form={form} allowance={} ns={ns} refusal={err}",
                budget.max_definition_table_bytes
            );
            observations.push((form, err, report.json(&Value::Null), ns));
        }
        let [(af, ae, ar, at), (bf, be, br, bt)] = observations.as_slice() else {
            unreachable!()
        };
        assert_eq!(ae, be, "source and decoded outcomes");
        if let NativeCompileError::DefinitionTableLimit {
            stage,
            required,
            limit,
        } = ae
        {
            assert_eq!(*limit, budget.max_definition_table_bytes);
            assert!(required > limit);
            let next = required
                .checked_next_power_of_two()
                .expect("finite encoder inspection allowance");
            for (form, time) in [(af, at), (bf, bt)] {
                attempts.push(json!({"form":form,"stage":stage,"required":required,"old_allowance":limit,"new_allowance":next,"lowering_ns":time}));
            }
            budget.max_definition_table_bytes = next;
            continue;
        }
        let census = ar
            .get("checked_admission_inventory")
            .expect("checked semantic refusal on the owned validated plan");
        assert_eq!(Some(census), br.get("checked_admission_inventory"));
        assert!(census["reachable_blocks"].as_u64().unwrap() > 0);
        assert_eq!(
            census["reachable_operations"]
                .as_object()
                .unwrap()
                .values()
                .map(|v| v.as_u64().unwrap())
                .sum::<u64>(),
            census["reachable_blocks"].as_u64().unwrap()
        );
        let a = &pair[0];
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(a).unwrap();
        assert_eq!(
            bytes,
            mech_engine::encode_program_artifact_bytecode_v1(&pair[1]).unwrap()
        );
        let baseline = json!({
            "tested_compiler":"debc1184a893f44c269ec00f4258f7f068285ab2",
            "tested_tree":"213e520d94545ec7f45d3220b66200b074d34805",
            "collection_occurrences":125,"local_cursor_proofs":125,
            "resolved_entry_extents":108,"nested_collection_obligations":107,
            "collection_builders":{"Matrix U8":20,"Matrix U16":1,"Matrix U32":71,
                "Matrix U64":29,"MatrixPreserveShape U16":4},
            "reachable_blocks":45_109,"reachable_values":25_172,
            "reachable_loops":484,"nested_loops":456
        });
        let structural_delta = [
            "reachable_blocks",
            "reachable_values",
            "reachable_loops",
            "nested_loops",
        ]
        .into_iter()
        .map(|key| {
            (
                key,
                census[key].as_i64().unwrap() - baseline[key].as_i64().unwrap(),
            )
        })
        .collect::<BTreeMap<_, _>>();
        let mut record = json!({"baseline":baseline,"structural_delta":structural_delta,"source_sha256":hash,"source_length":src.len(),"bytecode_sha256":digest(&bytes),
            "artifact_nodes":a.nodes().len(),"artifact_inputs":a.inputs().len(),"artifact_outputs":a.outputs().len(),
            "artifact_lexical_inventory":lexical::inspect(a),"settings":ar["configuration"],"limits":{
            "max_nodes":budget.max_nodes,"max_inputs":budget.max_inputs,"max_outputs":budget.max_outputs,
            "max_code_bytes":budget.max_code_bytes,"max_stack_bytes":budget.max_stack_bytes,"max_definition_table_bytes":budget.max_definition_table_bytes},
            "budget_retries":attempts,"lowering_ns":{"source":at,"bytecode":bt},"checked_refusal":ae.to_string(),
            "source_decoded_equal":true,"canonical":census});
        record["collection_layer_summary"] = census["collection_proof_layers"].clone();
        if let Ok(sha) = std::env::var("TESTED_COMPILER_SHA") {
            record["tested_compiler"] = json!(sha);
        }
        if let Ok(tree) = std::env::var("TESTED_COMPILER_TREE") {
            record["tested_tree"] = json!(tree);
        }
        if let Some(path) = std::env::var_os("MECH_TEST_COMPACT_INVENTORY") {
            fs::write(path, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
        }
        break;
    }
}
