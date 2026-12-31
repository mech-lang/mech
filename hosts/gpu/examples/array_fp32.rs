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
    let shapes = [("P".into(), [1, 3]), ("M".into(), [1, 1])].into();
    for ieee in [false, true] {
        let original =
            qualification::source_artifact(ieee, source, mech_stdlib::source_catalog()).unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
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
            // A checked publication of the original position cannot see
            // an overflowing second carrier when the trip count is zero.
            for (kernel, step, fault) in [
                (&plan.cpu, "static bool k1(", "if(bad) return false;"),
                (
                    &plan.metal,
                    "kernel void k1(",
                    "if(bad)atomic_fetch_or_explicit(fault,",
                ),
            ] {
                let (init, update) = kernel.split_once(step).unwrap();
                let root = init
                    .split_once("const float velocity=")
                    .unwrap()
                    .1
                    .split_once(';')
                    .unwrap()
                    .0;
                assert!(
                    init.contains(&format!("const float {root}=2e0f*r0;")),
                    "{init}"
                );
                assert!(init.contains(&format!("bad |= !sane({root});")), "{init}");
                assert!(init.contains(fault), "{init}");
                // A finite quotient cannot discharge its denominator's check.
                for line in update.lines().filter(|line| line.contains("=quotient(")) {
                    let divisor = line.rsplit_once(',').unwrap().1.strip_suffix(");").unwrap();
                    assert!(update.contains(&format!("!sane({divisor})")), "{line}");
                }
            }
        }
    }
}

#[test]
fn checked_grid_requires_the_actual_rms_denominator() {
    let source = include_str!("../tests/fixtures/fp32-grid.mec");
    for count in [8, 7] {
        let text = source.replace("8.0<f32>", &format!("{count}.0<f32>"));
        let original =
            qualification::source_artifact(false, &text, mech_stdlib::source_catalog()).unwrap();
        let encoded = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap();
        for artifact in [&original, &decoded] {
            let plan = mech_gpu::ComputeLowerer.array_fp32(
                artifact,
                &[("X".into(), [1, 8])].into(),
                &[("steps".into(), 1)].into(),
            );
            if count == 8 {
                assert_eq!(plan.unwrap().schedule, "periodic-grid");
            } else {
                assert_eq!(plan.err().unwrap(), "RMS length mismatch");
            }
        }
    }
}
