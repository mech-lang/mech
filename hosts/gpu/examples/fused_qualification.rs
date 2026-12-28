//! Compile fixed-shape FP64 turns, FP32 register tiles, scalar FP32 rows or complete array programs.
//! The row and product profiles reuse the batched backend’s scalar IR.
//! The fast profile uses the optional arithmetic and scheduling passes of
//! the five-body campaign. Its rounding contract differs from strict FP64.
use mech_core::ReactiveInstanceId;
use mech_engine::{
    CanonicalSourceFrontend, SlotRole,
    resident::{ActivationFacts, ResidentValueBorrow, activate},
};
use mech_gpu::fused_f64::FusedProgram;
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};
use serde_json::json;
fn err(e: impl std::fmt::Debug) -> String {
    format!("{e:?}")
}
fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 4
        || !matches!(
            a[3].as_str(),
            "strict" | "fast" | "product" | "map" | "fold" | "array" | "metal"
        )
    {
        return Err(
            "usage: fused_qualification SOURCE.mec OUTPUT.o strict|fast|product|map|fold [STREAM_INPUT ...] or SOURCE.mec DIR array SHAPES_JSON WORKERS or SOURCE.mec DIR metal SHAPES_JSON"
                .into(),
        );
    }
    let src = std::fs::read_to_string(&a[1]).map_err(err)?;
    let catalog = mech_stdlib::source_catalog();
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(130), Revision(1), src.as_str()).map_err(err)?,
        ParseConfig::default(),
    );
    if !parsed.is_strictly_clean() {
        return Err(err(parsed.diagnostics));
    }
    let syntax = DocumentSyntax::cast(parsed.syntax()).unwrap();
    let art = CanonicalSourceFrontend
        .compile_document_with_catalog(&syntax, catalog.clone())
        .map_err(err)?
        .compile_artifact()
        .map_err(err)?;
    if a[3] == "metal" {
        if a.len() != 5 {
            return Err("metal takes a matrix shape map".into());
        }
        let shapes = serde_json::from_str(&a[4]).map_err(err)?;
        let plan = mech_gpu::ComputeLowerer.metal_array_f32(&art, &shapes)?;
        let dir = std::path::Path::new(&a[2]);
        std::fs::create_dir_all(dir).map_err(err)?;
        let manifest = serde_json::to_string(&plan).map_err(err)?;
        std::fs::write(dir.join("plan.json"), &manifest).map_err(err)?;
        println!("{manifest}");
        return Ok(());
    }
    if a[3] == "array" {
        if a.len() != 6 {
            return Err("array takes a matrix shape map and worker count".into());
        }
        let shapes = serde_json::from_str(&a[4]).map_err(err)?;
        let compiled =
            mech_gpu::ComputeLowerer.aot_array(&art, &shapes, a[5].parse().map_err(err)?)?;
        let dir = std::path::Path::new(&a[2]);
        std::fs::create_dir_all(dir).map_err(err)?;
        std::fs::write(
            dir.join("runner.rs"),
            include_bytes!("../src/array_aot/runner.rs"),
        )
        .map_err(err)?;
        for (name, object) in &compiled.objects {
            std::fs::write(dir.join(format!("{name}.o")), object).map_err(err)?;
        }
        println!(
            "{}",
            json!({"profile":"array","layout":compiled.layout,"objects":compiled.objects.keys().collect::<Vec<_>>()})
        );
        return Ok(());
    }
    if matches!(a[3].as_str(), "map" | "fold") {
        if a.len() != 6 {
            return Err("row lowering needs the varying input and exported symbol".into());
        }
        let (object, inputs) = mech_gpu::ComputeLowerer
            .aot_scalar_row(&art, &a[5], &a[4], a[3] == "fold")
            .map_err(err)?;
        std::fs::write(&a[2], object).map_err(err)?;
        println!(
            "{}",
            json!({"profile":a[3],"element":"f32", "varying":a[4],"symbol":a[5],
            "inputs":inputs.iter().map(|n|(n,1)).collect::<Vec<_>>()})
        );
        return Ok(());
    }
    if a[3] == "product" {
        if a.len() != 4 {
            return Err("product takes no stream arguments".into());
        }
        let fixed = mech_gpu::ComputeLowerer
            .compile_batched(&art, 1)
            .map_err(err)?;
        let tile = fixed.aot_packed_product()?;
        std::fs::write(&a[2], tile.object).map_err(err)?;
        println!(
            "{}",
            json!({"profile":"product","element":"f32",
            "inputs":[tile.left,tile.right],"tile":[tile.rows, tile.depth, tile.columns]})
        );
        return Ok(());
    }
    let mut initial = std::collections::BTreeMap::new();
    if art.slots().iter().any(|s| s.role == SlotRole::State) {
        let inst = activate(
            ReactiveInstanceId::new(500, 0),
            &art,
            &catalog,
            &ActivationFacts::default(),
        )
        .map_err(err)?;
        for slot in art.slots().iter().filter(|s| s.role == SlotRole::State) {
            let Some(ResidentValueBorrow::F64 { values, .. }) = inst.state_borrow(slot.slot) else {
                return Err("expected f64 state".into());
            };
            initial.insert(slot.slot, values.to_vec());
        }
    }
    let mut p = FusedProgram::lower(&art, &initial)?;
    if a[3] == "fast" {
        p.lower_algebraic_powers();
        p.contract_fma();
        p.simplify_square_seeds();
        p.pack_state_tails();
        p.schedule_regions(8);
    }
    let names = a[4..].iter().map(String::as_str).collect::<Vec<_>>();
    let out = "result";
    let meta = json!({
      "profile":a[3], "stream":names, "simd":true,
      "state":p.initial,
      "states":p.states.iter().map(|(_,i,n)|[*i,*n]).collect::<Vec<_>>(),
      "inputs":p.inputs.iter().map(|x|json!([x.name,x.offset,x.rows,x.columns])).collect::<Vec<_>>(),
      "len":p.output_len(out)?,
    });
    let object = if names.is_empty() {
        p.aot_object_with_output(out, true)?
    } else {
        p.aot_stream_object(&names, true)?
    };
    std::fs::write(&a[2], object).map_err(err)?;
    println!("{meta}");
    Ok(())
}
