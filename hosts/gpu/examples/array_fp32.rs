mod qualification;

fn err(e: impl std::fmt::Debug) -> String {
    format!("{e:?}")
}
fn main() -> Result<(), String> {
    let (a, ieee) = qualification::arguments(std::env::args().collect())?;
    if a.len() != 5 {
        return Err("usage: array_fp32 [--float-intermediates checked|ieee] source.mec output-dir shapes-json constants-json".into());
    }
    let src = std::fs::read_to_string(&a[1]).map_err(err)?;
    let art = qualification::source_artifact(ieee, &src, mech_stdlib::source_catalog())?;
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
