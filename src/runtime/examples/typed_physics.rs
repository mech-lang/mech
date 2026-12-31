//! The Mech programs own the equations and state. This host only supplies
//! ticks and prints selected committed outputs in their declared units.
use mech_core::{MResult, ValueData};
use mech_runtime::{MechRuntime, ResidentDurabilityPolicy, RuntimeBuilder};

fn load(source: &str) -> MResult<MechRuntime> {
    let mut runtime = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .build()?;
    runtime.load_source_program(source, ResidentDurabilityPolicy::Retained)?;
    Ok(runtime)
}

fn read(runtime: &MechRuntime, name: &str) -> MResult<f64> {
    let value = runtime.root_symbol_value(name)?;
    let ValueData::F64(number) = value.value().data() else {
        panic!("expected a binary64 magnitude for {name}");
    };
    Ok(number.to_f64())
}

fn earth(runtime: &MechRuntime, axis: &str) -> MResult<f64> {
    let positions = runtime.root_symbol_value(axis)?;
    let ValueData::Matrix(row) = positions.value().data() else {
        panic!("expected position row {axis}");
    };
    // The fourth body is Earth. Snapshot offsets are zero based.
    let Some(ValueData::F64(coordinate)) = row.elements().value_at(3) else {
        panic!("missing Earth coordinate {axis}");
    };
    Ok(coordinate.to_f64())
}

fn main() -> MResult<()> {
    let mut orbits = load(include_str!("../../../examples/draft16/n-body-arrays.mec"))?;
    let mut pose = load(include_str!("../../../examples/draft16/ekf.mec"))?;
    println!(
        "tick    Earth (AU)                                EKF position (m)       heading (rad)"
    );
    for tick in 0..=3 {
        if tick > 0 {
            orbits.step_active_program()?;
            pose.step_active_program()?;
        }
        println!(
            "{tick:4}    ({:11.8}, {:11.8}, {:11.8})    ({:9.6}, {:9.6})    {:11.8}",
            earth(&orbits, "x")?,
            earth(&orbits, "y")?,
            earth(&orbits, "z")?,
            read(&pose, "x")?,
            read(&pose, "y")?,
            read(&pose, "heading")?,
        );
    }
    Ok(())
}
