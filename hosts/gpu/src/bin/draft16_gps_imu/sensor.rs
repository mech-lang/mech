//! A deterministic, event-driven resource provider. Only input construction
//! happens ahead of time. Reads and status delivery run inside measured turns.

use mech_core::{
    DimensionExpr, FloatWidth, IntegerWidth, MResult, OperationContractDeclaration, Schema,
    SchemaBody, SchemaDraft, SchemaTableBuilder, Value, ValueCell, ValueData,
    ValueDataDraft as Data, ValueDraft,
    snapshot::{F64Bits, SnapshotValidationContext},
};
use mech_runtime::{
    PreparedRuntimeEffect, ResourceSchemaPreflight, RuntimeAfterCommitEffect, RuntimeEffectCost,
    RuntimeEffectMetadata, RuntimeEffectSource, RuntimeResourceProvider,
    RuntimeResourceReadRequest, RuntimeResourceWriteIntent, RuntimeResourceWritePreflightRequest,
    RuntimeResourceWriteRequest, compute_effect_contract, resource_observation_contract,
};
use std::{cell::RefCell, rc::Rc};

pub const BASE: &str = "sensor://flight/events";
const CAPACITY: usize = 1080;

fn row(element: SchemaBody, cells: Vec<Data>) -> Value {
    let mut builder = SchemaTableBuilder::new();
    let schema = SchemaDraft {
        dimension_parameters: Box::new([]),
        body: SchemaBody::Matrix {
            element: Box::new(element),
            dimensions: Box::new([
                DimensionExpr::Constant(1),
                DimensionExpr::Constant(cells.len() as u64),
            ]),
        },
    };
    let handle = builder.insert(schema.finalize().unwrap()).unwrap();
    let built = builder.finish().unwrap();
    ValueDraft {
        schema: built.resolve(handle).unwrap(),
        shape_values: Box::new([]),
        data: Data::Matrix(cells.into_boxed_slice()),
    }
    .finalize(&SnapshotValidationContext::new(&built.table))
    .unwrap()
}

#[derive(Debug)]
pub struct Frame {
    pub name: &'static str,
    pub event: &'static str,
    pub readings: Vec<u16>,
    pub acceleration: [f64; 3],
    pub elapsed: f64,
    inputs: [Value; 3],
}

impl Frame {
    pub(super) fn new(
        name: &'static str,
        event: &'static str,
        readings: Vec<u16>,
        acceleration: [f64; 3],
        elapsed: f64,
    ) -> Rc<Self> {
        assert!(readings.len() <= CAPACITY);
        let inputs = [
            row(
                SchemaBody::UnsignedInteger(IntegerWidth::W16),
                readings.iter().copied().map(Data::U16).collect(),
            ),
            row(
                SchemaBody::FloatingPoint(FloatWidth::W64),
                acceleration.map(|v| Data::F64(F64Bits::from_f64(v))).into(),
            ),
            ValueCell::from_exact(elapsed).unwrap().snapshot().unwrap(),
        ];
        Rc::new(Self {
            name,
            event,
            readings,
            acceleration,
            elapsed,
            inputs,
        })
    }

    pub fn gps(&self) -> bool {
        self.event != "imu"
    }
    pub fn imu(&self) -> bool {
        self.event != "gps"
    }
    pub fn abort(&self) -> bool {
        self.gps() && self.elapsed == 0.0
    }
}

pub fn short_imu() -> Rc<Frame> {
    let mut frame = Frame::new("short-imu", "imu", vec![], [0.; 3], 0.0);
    Rc::get_mut(&mut frame).unwrap().inputs[1] = row(
        SchemaBody::FloatingPoint(FloatWidth::W64),
        vec![Data::F64(F64Bits::from_f64(0.0)); 2],
    );
    frame
}

pub fn trace() -> Vec<Rc<Frame>> {
    let full = |offset: u16| (0..CAPACITY).map(|i| offset + i as u16).collect();
    let alternating = |parity| {
        (0..CAPACITY)
            .map(|i| if i % 2 == parity { i as u16 } else { 30001 })
            .collect()
    };
    let retry = vec![u16::MAX, 0, 30000, 30001, 5];
    let a = [0.375, -0.2, 9.81];
    let b = [-0.125, 0.25, -0.75];
    vec![
        Frame::new("imu-only", "imu", vec![], a, 0.0),
        Frame::new("gps-empty", "gps", vec![], a, 0.2),
        Frame::new("gps-none", "gps", vec![u16::MAX; CAPACITY], a, 0.3),
        Frame::new("gps-alternating", "gps", alternating(0), a, 0.4),
        Frame::new("both-inverse", "both", alternating(1), b, 0.5),
        Frame::new("gps-full", "gps", full(1000), a, 0.6),
        Frame::new("both-full", "both", full(2000), a, 0.7),
        Frame::new("gps-peak", "gps", full(3000), a, 0.8),
        Frame::new("both-abort", "both", retry.clone(), b, 0.0),
        Frame::new("both-retry", "both", retry, b, 0.9),
        Frame::new("imu-held", "imu", vec![], b, 0.0),
        Frame::new("gps-short", "gps", vec![1, 2, 3], a, 1.0),
    ]
}

fn index(request: &RuntimeResourceReadRequest) -> usize {
    assert_eq!(request.base_uri, BASE);
    match request.path.as_str() {
        "row" => 0,
        "accel" => 1,
        "elapsed" => 2,
        other => panic!("undeclared sensor path {other}"),
    }
}

#[derive(Debug, Default)]
struct Observations {
    frame: Option<Rc<Frame>>,
    reads: [usize; 3],
    lines: Vec<String>,
    readings: Vec<u64>,
}

#[derive(Debug, Clone)]
pub struct Sensor {
    audit: bool,
    supports_send: bool,
    pub(super) activations: &'static [(&'static str, &'static str, &'static str)],
    schema_sample: Rc<Frame>,
    driven_row: Option<Value>,
    observations: Rc<RefCell<Observations>>,
}

impl Sensor {
    pub fn new() -> Self {
        Self {
            schema_sample: Frame::new("plan", "both", vec![0; CAPACITY], [0.; 3], 1.0),
            audit: false,
            supports_send: true,
            activations: &[
                ("gps", "row", "gps"),
                ("imu", "accel", "imu"),
                ("both", "row", "gps"),
                ("both", "accel", "imu"),
            ],
            driven_row: None,
            observations: Rc::default(),
        }
    }

    /// The graph receives observations through ingress. Before the first
    /// packet of a given path, the coordinator can request its held seed.
    pub(super) fn driven(&self, row: Value) -> Self {
        Self {
            schema_sample: Frame::new("idle", "both", vec![], [0.; 3], 0.0),
            audit: self.audit,
            supports_send: self.supports_send,
            activations: self.activations,
            driven_row: Some(row),
            observations: self.observations.clone(),
        }
    }

    pub(super) fn measurements(&self) -> Vec<u64> {
        self.observations.borrow().readings.clone()
    }

    pub(super) fn with_writes(mut self, audit: bool, supports_send: bool) -> Self {
        self.audit = audit;
        self.supports_send = supports_send;
        self
    }

    pub(super) fn end_capture(&self) {
        self.observations.borrow_mut().frame = None;
    }

    pub fn set(&self, frame: &Rc<Frame>) {
        let mut observations = self.observations.borrow_mut();
        observations.frame = Some(frame.clone());
        observations.reads = [0; 3];
        observations.lines.clear();
    }

    pub fn assert_inactive(&self) {
        let observed = self.observations.borrow();
        assert_eq!(observed.reads, [0; 3]);
        assert!(observed.lines.is_empty());
    }

    pub fn verify(&self, frame: &Frame, expect_line: bool) -> (usize, usize) {
        let observed = self.observations.borrow();
        let gps = usize::from(frame.gps());
        assert_eq!(
            observed.reads,
            [gps, usize::from(frame.imu()), gps],
            "{}",
            frame.name
        );
        if frame.gps() && expect_line {
            assert_eq!(observed.lines.as_slice(), ["gps"]);
        } else {
            assert!(observed.lines.is_empty(), "{}", frame.name);
        }
        (
            observed.lines.len(),
            observed.lines.iter().map(String::len).sum(),
        )
    }
}

impl RuntimeResourceProvider for Sensor {
    fn scheme(&self) -> &str {
        "sensor"
    }

    fn base_uris(&self) -> Vec<String> {
        vec![BASE.into()]
    }

    fn activation_observations(&self) -> Vec<mech_core::type_system::temporal::ObservationBinding> {
        if self.driven_row.is_none() {
            return Vec::new();
        }
        self.activations
            .iter()
            .copied()
            .map(|(activation, path, producer)| {
                mech_core::type_system::temporal::ObservationBinding {
                    base_uri: BASE.to_owned(),
                    path: path.to_owned(),
                    activation: ("main".into(), activation.into()),
                    producer: ("main".into(), producer.into()),
                }
            })
            .collect()
    }

    fn versioned_event(&self, req: &RuntimeResourceReadRequest) -> Option<(&str, &str)> {
        if req.base_uri != BASE || self.driven_row.is_none() {
            return None;
        }
        match req.path.as_str() {
            "row" => Some(("main", "gps")),
            "accel" => Some(("main", "imu")),
            _ => None,
        }
    }

    fn semantic_read_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(resource_observation_contract())
    }

    fn observation_requires_input_driver(&self, _: &RuntimeResourceReadRequest) -> bool {
        self.driven_row.is_some()
    }

    fn semantic_write_contract(
        &self,
        intent: RuntimeResourceWriteIntent,
    ) -> Option<&'static OperationContractDeclaration> {
        (self.supports_send && intent == RuntimeResourceWriteIntent::Send)
            .then(compute_effect_contract)
    }

    fn plan_read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        let path = index(&request);
        if path == 0
            && let Some(row) = &self.driven_row
        {
            return Ok(row.clone());
        }
        Ok(self.schema_sample.inputs[path].clone())
    }

    fn read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        let mut observations = self.observations.borrow_mut();
        let path = index(&request);
        if self.driven_row.is_some() && observations.frame.is_none() {
            return Ok(self.schema_sample.inputs[path].clone());
        }
        observations.reads[path] += 1;
        let frame = observations
            .frame
            .as_ref()
            .expect("read before a sensor event");
        assert!(if path == 1 { frame.imu() } else { frame.gps() });
        Ok(frame.inputs[path].clone())
    }

    fn preflight_write(&self, request: RuntimeResourceWritePreflightRequest) -> MResult<()> {
        assert_eq!(request.base_uri, BASE);
        if request.path != "line"
            && request.path != "measurement"
            && !(self.audit && request.path == "audit")
        {
            return Err(mech_core::MechError::new(
                mech_core::GenericError {
                    msg: format!("unsupported sensor path {}", request.path),
                },
                None,
            ));
        }
        assert_eq!(request.intent, RuntimeResourceWriteIntent::Send);
        Ok(())
    }

    fn preflight_write_schema(
        &self,
        request: RuntimeResourceWritePreflightRequest,
        payload: &Schema,
    ) -> MResult<ResourceSchemaPreflight> {
        let measurement = request.path == "measurement";
        self.preflight_write(request)?;
        let valid = if measurement {
            matches!(payload.body(), SchemaBody::FloatingPoint(FloatWidth::W64))
        } else {
            matches!(payload.body(), SchemaBody::String)
        };
        if !valid {
            return Err(mech_core::MechError::new(
                mech_core::GenericError {
                    msg: "incompatible sensor send payload".into(),
                },
                None,
            ));
        }
        Ok(ResourceSchemaPreflight::Validated)
    }

    fn prepare_write(
        &self,
        request: RuntimeResourceWriteRequest,
    ) -> MResult<PreparedRuntimeEffect> {
        assert_eq!(request.base_uri, BASE);
        if request.path == "measurement" {
            assert_eq!(request.intent, RuntimeResourceWriteIntent::Send);
            let ValueData::F64(x) = request.value.data() else {
                panic!("expected numeric observation")
            };
            return Ok(PreparedRuntimeEffect::AfterCommit(Box::new(Measurement(
                self.observations.clone(),
                x.to_f64().to_bits(),
            ))));
        }
        assert_eq!(request.path, "line");
        assert_eq!(request.intent, RuntimeResourceWriteIntent::Send);
        let ValueData::String(text) = request.value.data() else {
            panic!("expected string")
        };
        Ok(PreparedRuntimeEffect::AfterCommit(Box::new(Line {
            observations: self.observations.clone(),
            text: text.to_string(),
        })))
    }
}

#[derive(Debug)]
struct Line {
    observations: Rc<RefCell<Observations>>,
    text: String,
}

impl RuntimeAfterCommitEffect for Line {
    fn metadata(&self) -> RuntimeEffectMetadata {
        RuntimeEffectMetadata::new(
            RuntimeEffectSource::ResourceProvider {
                scheme: "sensor".into(),
            },
            "line",
        )
        .with_resource(BASE)
        .with_cost(RuntimeEffectCost {
            bytes: self.text.len() as u64,
            items: 1,
        })
    }

    fn deliver(&mut self) -> MResult<()> {
        self.observations.borrow_mut().lines.push(self.text.clone());
        Ok(())
    }
}

#[derive(Debug)]
struct Measurement(Rc<RefCell<Observations>>, u64);
impl RuntimeAfterCommitEffect for Measurement {
    fn metadata(&self) -> RuntimeEffectMetadata {
        RuntimeEffectMetadata::new(
            RuntimeEffectSource::ResourceProvider {
                scheme: "sensor".into(),
            },
            "measurement",
        )
        .with_resource(BASE)
        .with_cost(RuntimeEffectCost { bytes: 8, items: 1 })
    }
    fn deliver(&mut self) -> MResult<()> {
        self.0.borrow_mut().readings.push(self.1);
        Ok(())
    }
}
