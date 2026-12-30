//! Synchronous input driver for the same hardware-independent sensor trace.
//! Acquire only present samples. Each packet is one resident turn, including
//! simultaneous IMU and GPS samples. State and sends belong to the coordinator.

pub use super::sensor::Sensor;
use super::sensor::{BASE, Frame};
use mech_core::{
    DimensionExpr, DimensionLifetime, DimensionParameterDeclaration, DimensionParameterId,
    DimensionParameterOrigin, IntegerWidth, MResult, SchemaBody, SchemaDraft, SchemaTableBuilder,
    Value, snapshot::UnsignedMatrixBuffer,
};
use mech_runtime::{
    BasicCapability, CapabilityId, InMemorySourceResolver, MechRuntime, RuntimeBuilder,
    RuntimeConfig, RuntimeHostInput, RuntimeHostInputDriver, RuntimeHostInputSource,
    RuntimeHostInputUpdate, RuntimeHostInputValue, RuntimeIngress, RuntimeResourceProvider,
    RuntimeResourceReadRequest,
};
use std::{rc::Rc, sync::Arc};

/// The provider caps each packet independently. The planning seed describes
/// a row with a fresh width per turn, including an actual zero-width row.
fn row_plan() -> Value {
    let n = DimensionParameterId::new(0);
    let mut builder = SchemaTableBuilder::new();
    let handle = builder
        .insert(
            SchemaDraft {
                dimension_parameters: Box::new([DimensionParameterDeclaration {
                    id: n,
                    origin: DimensionParameterOrigin::Inferred,
                    lifetime: DimensionLifetime::Turn,
                    lower_bound: DimensionExpr::Constant(0),
                    upper_bound: None,
                }]),
                body: SchemaBody::Matrix {
                    element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W16)),
                    dimensions: Box::new([DimensionExpr::Constant(1), DimensionExpr::Parameter(n)]),
                },
            }
            .finalize()
            .unwrap(),
        )
        .unwrap();
    let built = builder.finish().unwrap();
    let id = built.resolve(handle).unwrap();
    let shape = built
        .table
        .get(id)
        .unwrap()
        .instantiate_shape(Box::new([0]))
        .unwrap();
    Value::from_unsigned_matrix_buffer(
        id,
        shape,
        UnsignedMatrixBuffer::U16(vec![]),
        Arc::new(built.table),
    )
    .unwrap()
}

/// This driver has no background thread. The benchmark submits exactly one
/// packet to the runtime's ingress at each call to `turn`.
#[derive(Debug)]
struct Driver;
impl RuntimeHostInputDriver for Driver {
    fn drives(&self, source: &RuntimeHostInputSource) -> bool {
        source.base_uri() == BASE && matches!(source.path(), "row" | "accel" | "elapsed")
    }
    fn attach(&mut self, _: RuntimeIngress) -> MResult<()> {
        Ok(())
    }
    fn start(&mut self) -> MResult<()> {
        Ok(())
    }
    fn stop(&mut self) -> MResult<()> {
        Ok(())
    }
    fn is_live(&self) -> bool {
        false
    }
}

pub fn builder(sensor: &Sensor) -> RuntimeBuilder {
    RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .input_driver(Driver)
        .resource_provider(Box::new(sensor.driven(row_plan())))
        .source_resolver(InMemorySourceResolver::new().with_string("./relay.mec", super::RELAY))
}

pub fn runtime(sensor: &Sensor, write: bool, config: RuntimeConfig) -> MechRuntime {
    let mut runtime = builder(sensor).config(config).build().unwrap();
    let subject = runtime.runtime_context().unwrap().subject().to_owned();
    for (id, path, operation) in [
        (410, "row", "read"),
        (411, "accel", "read"),
        (412, "elapsed", "read"),
        (413, "line", "write"),
    ] {
        if write || operation != "write" {
            runtime
                .grant_capability(Arc::new(BasicCapability::from_keys(
                    CapabilityId(id),
                    subject.clone(),
                    format!("{BASE}/{path}"),
                    [operation],
                )))
                .unwrap();
        }
    }
    runtime
}

fn packet(runtime: &MechRuntime, sensor: &Sensor, frame: &Frame) -> MResult<RuntimeHostInput> {
    let mut updates = Vec::with_capacity(usize::from(frame.imu()) + 2 * usize::from(frame.gps()));
    let mut observe = |path: &str| -> MResult<()> {
        // Authorize through the runtime before touching a live sample. The
        // coordinator independently validates the grant, shape and kind at
        // ingress. A queued packet cannot retain a mutable sensor reference.
        let source = RuntimeHostInputSource::new(BASE, path)?;
        runtime.authorize_resident_input(&source)?;
        let sample = sensor.read(RuntimeResourceReadRequest {
            base_uri: BASE.into(),
            path: path.into(),
            context_name: "feed".into(),
        })?;
        updates.push(RuntimeHostInputUpdate {
            source,
            value: RuntimeHostInputValue::from_numeric_value(&sample)?,
        });
        Ok(())
    };
    if frame.imu() {
        observe("accel")?;
    }
    if frame.gps() {
        observe("row")?;
        observe("elapsed")?;
    }
    RuntimeHostInput::new(updates)
}

pub fn turn(runtime: &mut MechRuntime, sensor: &Sensor, frame: &Rc<Frame>) -> MResult<()> {
    turn_with_versions(runtime, sensor, frame, &[])
}

pub(super) fn turn_with_versions(
    runtime: &mut MechRuntime,
    sensor: &Sensor,
    frame: &Rc<Frame>,
    versions: &[(&str, u64)],
) -> MResult<()> {
    #[cfg(feature = "gps-imu-profile")]
    let acquisition = {
        use mech_engine::resident::turn_profile::{Phase, enter};
        enter(Phase::Admission)
    };
    sensor.set(frame);
    let updates = packet(runtime, sensor, frame);
    sensor.end_capture();
    let mut packet = updates?;
    for &(path, version) in versions {
        packet = packet.with_sample_version(RuntimeHostInputSource::new(BASE, path)?, version)?;
    }
    runtime.ingress().submit(packet)?;
    #[cfg(feature = "gps-imu-profile")]
    drop(acquisition);
    let outcomes = runtime.drain_host_inputs(1)?;
    assert_eq!(outcomes.len(), 1);
    assert!(
        outcomes[0].resident_turn.is_some(),
        "missing turn for {}",
        frame.name
    );
    Ok(())
}
