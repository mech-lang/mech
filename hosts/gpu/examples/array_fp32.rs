mod qualification;

use mech_syntax::document::DocumentId;

fn err(e: impl std::fmt::Debug) -> String {
    format!("{e:?}")
}
fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    if a.len() != 5 {
        return Err("usage: array_fp32 source.mec output-dir shapes-json constants-json".into());
    }
    let src = std::fs::read_to_string(&a[1]).map_err(err)?;
    let art = qualification::source_artifact(DocumentId(130), &src, mech_stdlib::source_catalog())?;
    let plan = mech_gpu::ComputeLowerer.array_fp32(
        &art,
        &serde_json::from_str(&a[3]).map_err(err)?,
        &serde_json::from_str(&a[4]).map_err(err)?,
    )?;
    let dir = std::path::Path::new(&a[2]);
    std::fs::create_dir_all(dir).map_err(err)?;
    std::fs::write(
        dir.join("plan.json"),
        serde_json::to_vec_pretty(&plan).map_err(err)?,
    )
    .map_err(err)?;
    std::fs::write(dir.join("kernels.hpp"), plan.cpu).map_err(err)?;
    std::fs::write(dir.join("kernels.metal"), plan.metal).map_err(err)?;
    Ok(())
}
