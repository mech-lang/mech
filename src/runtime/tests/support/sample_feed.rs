//! Host admission for complete, finite, typed binary64 packets. Validate
//! every required field before queueing any part of a replacement sample.
use super::RuntimeBuilder;
use mech_core::{MResult, MechError, OperationContractDeclaration, Value, ValueCell};
use mech_runtime::{
    BasicCapability, CapabilityId, MechRuntime, RuntimeHostInput, RuntimeHostInputDriver,
    RuntimeHostInputError, RuntimeHostInputSource, RuntimeHostInputUpdate, RuntimeHostInputValue,
    RuntimeIngress, RuntimeResourceProvider, RuntimeResourceReadRequest,
    resource_observation_contract,
};
use std::sync::Arc;

#[derive(Debug, Clone, Copy)]
pub(crate) struct SampleFeed {
    pub(crate) base: &'static str,
    pub(crate) fields: &'static [&'static str],
}

impl SampleFeed {
    pub(crate) fn install(self, builder: RuntimeBuilder) -> RuntimeBuilder {
        builder.input_driver(self).resource_provider(Box::new(self))
    }

    pub(crate) fn grant(self, rt: &mut MechRuntime) {
        let subject = rt.runtime_context().unwrap().subject().to_owned();
        for (i, path) in self.fields.iter().enumerate() {
            rt.grant_capability(Arc::new(BasicCapability::from_keys(
                CapabilityId(500 + i as u128),
                subject.clone(),
                format!("{}/{path}", self.base),
                ["read"],
            )))
            .unwrap();
        }
    }

    pub(crate) fn submit<'a>(
        &self,
        rt: &MechRuntime,
        fields: impl IntoIterator<Item = (&'a str, f64)>,
    ) -> MResult<()> {
        self.submit_versioned(rt, fields, None)
    }
    pub(crate) fn submit_versioned<'a>(
        &self,
        rt: &MechRuntime,
        fields: impl IntoIterator<Item = (&'a str, f64)>,
        version: Option<(&'a str, u64)>,
    ) -> MResult<()> {
        self.submit_versions(rt, fields, version)
    }

    pub(crate) fn submit_versions<'a>(
        &self,
        rt: &MechRuntime,
        fields: impl IntoIterator<Item = (&'a str, f64)>,
        versions: impl IntoIterator<Item = (&'a str, u64)>,
    ) -> MResult<()> {
        let mut updates = Vec::with_capacity(self.fields.len());
        for (path, x) in fields {
            let source = RuntimeHostInputSource::new(self.base, path)?;
            if !self.drives(&source) || !x.is_finite() {
                return Err(MechError::new(
                    RuntimeHostInputError {
                        name: "InvalidSampleField",
                        message: format!("invalid sample at {path}"),
                    },
                    None,
                ));
            }
            updates.push(RuntimeHostInputUpdate {
                source,
                value: RuntimeHostInputValue::F64(x),
            });
        }
        // Generic packet validation also rejects duplicate fields.
        let mut packet = RuntimeHostInput::new(updates)?;
        for (path, version) in versions {
            packet = packet
                .with_sample_version(RuntimeHostInputSource::new(self.base, path)?, version)?;
        }
        for &path in self.fields {
            if !packet.updates.iter().any(|u| u.source.path() == path) {
                return Err(MechError::new(
                    RuntimeHostInputError {
                        name: "MissingSampleField",
                        message: format!("missing sample at {path}"),
                    },
                    None,
                ));
            }
        }
        for update in &packet.updates {
            rt.authorize_resident_input(&update.source)?;
        }
        rt.ingress().submit(packet)
    }
}

impl RuntimeHostInputDriver for SampleFeed {
    fn drives(&self, source: &RuntimeHostInputSource) -> bool {
        source.base_uri() == self.base && self.fields.contains(&source.path())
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

impl RuntimeResourceProvider for SampleFeed {
    fn scheme(&self) -> &str {
        "sensor"
    }
    fn base_uris(&self) -> Vec<String> {
        vec![self.base.into()]
    }
    fn semantic_read_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(resource_observation_contract())
    }
    fn activation_observations(&self) -> Vec<mech_core::type_system::temporal::ObservationBinding> {
        if self.base != "sensor://flight/events"
            || !self.fields.contains(&"row")
            || !self.fields.contains(&"accel")
        {
            return Vec::new();
        }
        [("row", "gps"), ("accel", "imu")]
            .into_iter()
            .map(
                |(path, producer)| mech_core::type_system::temporal::ObservationBinding {
                    base_uri: self.base.to_owned(),
                    path: path.to_owned(),
                    activation: ("main".to_owned(), "both".to_owned()),
                    producer: ("main".to_owned(), producer.to_owned()),
                },
            )
            .collect()
    }

    fn versioned_event(&self, req: &RuntimeResourceReadRequest) -> Option<(&str, &str)> {
        if self.base != "sensor://flight/events" || req.base_uri != self.base {
            return None;
        }
        match req.path.as_str() {
            "row" | "values" => Some(("main", "gps")),
            "accel" => Some(("main", "imu")),
            "clock" => Some(("main", "tick")),
            _ => None,
        }
    }
    fn observation_requires_input_driver(&self, _: &RuntimeResourceReadRequest) -> bool {
        true
    }
    fn plan_read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        assert!(self.fields.contains(&request.path.as_str()));
        if self.base == "sensor://activation/mixed" && request.path == "b" {
            return RuntimeHostInputValue::Bool(false).into_value();
        }
        if matches!(
            self.base,
            "sensor://activation/mixed" | "sensor://activation/integers"
        ) {
            return RuntimeHostInputValue::U64(0).into_value();
        }
        if request.path == "values" {
            return RuntimeHostInputValue::F64Matrix {
                rows: 1,
                columns: 2,
                values: vec![0., 0.],
            }
            .into_value();
        }
        Ok(ValueCell::from_exact(0.0f64).unwrap().snapshot().unwrap())
    }
    fn read(&self, _: RuntimeResourceReadRequest) -> MResult<Value> {
        panic!("driven input must use its authorized packet")
    }
}

/// A capture updates the next explicit step. It cannot trigger the handler.
pub(crate) fn sample_and_step(feed: SampleFeed, rt: &mut MechRuntime, value: f64) -> MResult<()> {
    let [field] = feed.fields else {
        panic!("expected a scalar feed")
    };
    feed.submit(rt, [(*field, value)])?;
    let turns = rt.drain_host_inputs(1)?;
    assert_eq!(turns.len(), 1);
    assert!(turns[0].resident_turn.is_none());
    rt.step_active_program()
}

pub(crate) fn one(feed: SampleFeed, rt: &mut MechRuntime, value: f64) -> MResult<()> {
    let [field] = feed.fields else {
        panic!("expected a scalar feed")
    };
    feed.submit(rt, [(*field, value)])?;
    let turns = rt.drain_host_inputs(1)?;
    assert_eq!(turns.len(), 1);
    assert!(turns[0].resident_turn.is_some());
    Ok(())
}
