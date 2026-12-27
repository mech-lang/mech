//! Compile a fixed-shape program with the existing fused FP64 backend.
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
    if a.len() < 4 || !matches!(a[3].as_str(), "strict" | "fast") {
        return Err(
            "usage: fused_qualification SOURCE.mec OUTPUT.o strict|fast [STREAM_INPUT ...]".into(),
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
