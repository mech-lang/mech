//! Compile-time diagnostics for the exact source candidates considered by the compact emitter.
use super::{Layout, Operation, PreparedNativeProgram};
use crate::native_artifact::program::prepare::{numeric_prefix, readonly_numeric, tail::Region};
use mech_engine::native_artifact::NativeControlLoop;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn complete_proof_refusal(
    prepared: &PreparedNativeProgram,
    tail: &mech_engine::native_artifact::NativeTailLoop,
) -> Option<&'static str> {
    let meta = prepared.metadata();
    readonly_numeric::derive_complete_for_diagnostic(
        prepared.plan(),
        tail,
        &meta.buffer_frames,
        &meta.scalar_aggregates,
        &meta.calls,
        &meta.visits,
    )
    .err()
}

fn prefix_refusal(
    prepared: &PreparedNativeProgram,
    tail: &mech_engine::native_artifact::NativeTailLoop,
) -> Option<&'static str> {
    let meta = prepared.metadata();
    numeric_prefix::derive(
        &prepared.plan().facts(),
        tail,
        &meta.buffer_frames,
        &meta.scalar_aggregates,
        &meta.calls,
        &meta.visits,
    )
    .err()
}

pub(super) fn region(prepared: &PreparedNativeProgram, region: &Region, layout: &Layout) -> Value {
    let tail = &region.tail;
    let result = tail.returned().get();
    let mut row = json!({
        "iteration": region.iteration, "header": tail.header(), "latch": tail.latch(), "exit": tail.exit(),
        "carrier_value": tail.carrier().get(), "result_value": result, "selected": false,
        "result_owner_slots": layout.ty(result).owners.iter().map(|lane| layout.slot(result) + lane).collect::<Vec<_>>(),
        "cold_resume": region.cold_resume().is_some(),
    });
    let Some(proof) = &region.numeric else {
        row["proof_kind"] = "closed tail without numeric proof".into();
        row["rejection"] = "closed-tail metadata has no numeric proof".into();
        row["complete_numeric_refusal"] = json!(complete_proof_refusal(prepared, tail));
        return row;
    };
    row["proof_kind"] = (if proof.tagged.is_some() {
        "tagged"
    } else if proof.phase.is_some() {
        "numeric phase"
    } else {
        "numeric leaf"
    })
    .into();
    row["attempted_bindings"] = json!({
        "arrays":proof.arrays, "scalar_inputs":proof.scalar_inputs, "scalar_captures":proof.scalar_captures,
        "map_banks":proof.map_banks, "result":proof.result, "cold_aliases":proof.cold_aliases,
        "carrier_scalar_field_paths":proof.frame(tail.carrier().get()).map(|frame| &frame.scalar_paths),
    });
    row["tagged_common_prefix"] = json!(
        proof
            .tagged
            .as_deref()
            .and_then(|v| v.prefix.as_ref())
            .is_some()
    );
    if proof
        .tagged
        .as_ref()
        .is_some_and(|tagged| tagged.prefix.is_none())
    {
        row["tagged_prefix_refusal"] = json!(prefix_refusal(prepared, tail));
    }
    // Replay only pure proof discovery. Actual selected placements below
    // come from the emitted phase, including any competing lowering.
    use crate::native_artifact::program::{
        codegen::numeric_phase_maps::fixed_grid, prepare::numeric_maps::dots::RowPrefix,
    };
    let plan = prepared.plan();
    row["map_proofs"] = json!(proof.actions.iter().filter_map(|(site,op)| {
        let Operation::Map { replacement: map } = op else { return None };
        let mut item = json!({"site":site, "bank":map.target, "extents":map.source.extents,
            "cells":map.source.elements, "source_nodes":map.source.region.body.len()});
        if let Some(prefix) = RowPrefix::derive(plan, proof, map) {
            item["prefix"] = json!({"class":"proved","pivot":prefix.pivot,
                "trace_bound":4,"passed":["same pivot and row", "ordered strict prefix",
                "disjoint earlier reads", "unchanged complement", "positive-zero identity", "uniform pointwise DAG"]});
        } else if !map.source.region.nested.is_empty() {
            item["prefix"] = json!({"class":"unproved","obligation":"masked domain, disjoint strict prefix reads and identical epilogues"});
        } else if let Some((target,grid)) = fixed_grid(plan,map) {
            item["window"] = json!({"class":"proved","target":target,"guarded_extents":grid.bindings,
                "passed":["uniform reached selector", "same-cell destination reads", "unchanged complement"],
                "regions":grid.windows.iter().map(|w| json!({
                    "origin":w.start, "extent":w.count, "pitch":w.pitch, "repetitions":w.repetitions,
                    "reads":w.path.reads.len(), "expression_nodes":w.path.values.len(),
                })).collect::<Vec<_>>()});
        } else {
            item["window"] = json!({"class":"unproved","obligation":"uniform selector and same-cell private writes"});
        }
        Some(item)
    }).collect::<Vec<_>>());
    row["checked_children"] = json!(proof.phase.as_ref().map(|p| p.checked_children));
    row["cold_exits"] = json!(proof.exits);
    row["proof_sites"] = json!(proof.sites);
    row["map_reduce_sites"] = json!(proof.actions.iter().filter_map(|(site,a)| match a {
        Operation::Map{replacement} => Some(json!({"site":site,"kind":"map","target":replacement.target,"read_banks":replacement.arrays})),
        Operation::Reduce{..} => Some(json!({"site":site,"kind":"reduce"})),
        Operation::Fallback => Some(json!({"site":site,"kind":"ordinary fallback"})), _ => None
    }).collect::<Vec<_>>());
    row
}

pub(in crate::native_artifact::program::compact) fn complete_phase_diagnostics(
    prepared: &PreparedNativeProgram,
    rows: &mut BTreeMap<u32, Value>,
) {
    for (iteration, control) in prepared.plan().iterations().iter().enumerate() {
        let NativeControlLoop::Tail(tail) = control else {
            continue;
        };
        rows.entry(tail.header()).or_insert_with(|| json!({
            "iteration":iteration, "header":tail.header(), "exit":tail.exit(), "latch":tail.latch(),
            "carrier_value":tail.carrier().get(), "result_value":tail.returned().get(),
            "proof_kind":"source tail outside closed-tail inventory", "selected":false,
            "rejection":"no closed-tail region available to compact phase emission",
            "complete_numeric_refusal":complete_proof_refusal(prepared,tail),
            "tagged_prefix_refusal":prefix_refusal(prepared,tail),
        }));
    }
}

/// Join the attempted proofs to the selected machine function. A missing
/// proof is not evidence that the source computation is illegal.
pub(in crate::native_artifact::program::compact) fn explain_lowering(
    rows: &mut BTreeMap<u32, Value>,
    report: &Value,
) {
    for (&header, row) in rows {
        let phase = report["numeric_phases"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|p| p["header"].as_u64() == Some(u64::from(header)));
        let bytes = row["attempted_bindings"]["map_banks"]
            .as_array()
            .into_iter()
            .flatten()
            .try_fold(0u64, |total, bank| {
                total.checked_add(bank["elements"].as_u64()?.checked_mul(8)?)
            });
        let budget = u64::from(super::shadow_phase::PHASE_FRAME_BUDGET);
        let class = if phase.is_some() {
            "selected"
        } else if let Some(class) = row["placement"]["class"]
            .as_str()
            .filter(|s| *s != "admitted")
        {
            class
        } else {
            "unproved"
        };
        row["decision"] = json!({
            "candidate":"numeric phase",
            "class":class,
            "bank_bytes":bytes,
            "frame_budget":budget,
            "lowering":phase.map_or("checked compact source", |_| "numeric phase"),
            "code_bytes":phase.unwrap_or(report)["code_bytes"],
            "stack_bytes":phase.unwrap_or(report)["stack_bytes"],
            "map_placements":phase.map(|p| &p["direct_private_maps"]),
        });
    }
}
