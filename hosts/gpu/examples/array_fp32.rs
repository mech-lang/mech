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

#[test]
fn checked_stream_checks_scaled_velocity_before_any_step() {
    let source = include_str!("../tests/fixtures/fp32-stream.mec");
    let original =
        qualification::source_artifact(false, source, mech_stdlib::source_catalog()).unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let shapes = [("P".into(), [1, 3]), ("M".into(), [1, 1])].into();
    for iterations in [0, 1] {
        let controls = [("iterations".into(), iterations), ("count".into(), 1)].into();
        let [plan, restored] = [&original, &decoded].map(|artifact| {
            mech_gpu::ComputeLowerer
                .array_fp32(artifact, &shapes, &controls)
                .unwrap()
        });
        assert_eq!(plan.schedule, "ordered-stream");
        assert_eq!(plan.cpu, restored.cpu);
        assert_eq!(plan.metal, restored.metal);
        // Isolate the initializer. A check in the step alone misses zero turns.
        let cpu = plan.cpu.split_once("static bool k1(").unwrap().0;
        let metal = plan.metal.split_once("kernel void k1(").unwrap().0;
        assert!(
            cpu.contains("!sane(velocity)") && cpu.contains("return false;"),
            "{cpu}"
        );
        assert!(
            metal.contains("!sane(velocity)") && metal.contains("atomic_fetch_or_explicit(fault,"),
            "{metal}"
        );
    }
}
