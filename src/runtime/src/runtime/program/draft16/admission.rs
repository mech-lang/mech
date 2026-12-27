//! A view proves which accesses are well typed. Only runtime admission
//! can grant those accesses. Keep the live proof through delivery.
use super::*;
use crate::{
    ResourceSchemaPreflight, RuntimeCapabilityOperation, RuntimeHostInputValue,
    RuntimeResourceReadRequest, RuntimeResourceWriteCommand, RuntimeResourceWriteIntent,
    RuntimeResourceWritePreflightRequest,
};
use mech_core::{
    ApplicationRequirement, ExecutionResourceRequest, ResourceDelivery, ResourceIntent, SchemaBody,
    SchemaDraft, ValueData, compare_application_requirements,
    type_system::turn::{ActionId, Intent, Write, path_covers},
};
use mech_engine::{
    ApplicationRequirementTable,
    draft16::{
        Access, Capability, Delivery, Kind, Module, Number, NumericKind, Operation, Repr, Size,
        provider_schema,
    },
};
use std::collections::BTreeMap;

const ARGS: &str = "cli://cli/args";
const ENV: &str = "cli://cli/env";

fn base(id: &str) -> &str {
    match id {
        "cli/args" | "cli://args" => ARGS,
        "cli/env" | "cli://env" => ENV,
        "cli/stdout" | "cli://stdout" => "cli://cli/stdout",
        "cli/stderr" | "cli://stderr" => "cli://cli/stderr",
        _ => id,
    }
}

fn context_name(id: &str) -> &str {
    match base(id) {
        ARGS => "args",
        ENV => "env",
        "cli://cli/stdout" => "stdout",
        "cli://cli/stderr" => "stderr",
        _ => id,
    }
}

fn capability(id: &str, access: &Access) -> MResult<Capability> {
    let path = &access.path;
    match (access.operation.as_str(), &access.payload) {
        (":read", Some(Kind::String)) => Ok(Capability::read(path, "string")),
        (":read", Some(Kind::Numeric(k)))
            if *k == NumericKind::scalar(k.repr)
                && (k.repr.is_float()
                    || (base(id) == ARGS && path == "count" && k.repr == Repr::U64)) =>
        {
            Ok(Capability::read(path, k.repr.name()))
        }
        (":read", Some(kind @ Kind::Matrix(element, axes)))
            if matches!(&**element, Kind::Numeric(k) if *k == NumericKind::scalar(k.repr)
                && matches!(k.repr, Repr::U16 | Repr::F32 | Repr::F64))
                && (axes.is_empty()
                    || matches!(
                        axes.as_slice(),
                        [Size::Fixed(1), Size::Fixed(_) | Size::Any]
                    )) =>
        {
            Ok(Capability::read(path, &provider_schema(kind)))
        }
        (":write", Some(Kind::String)) => Ok(Capability::write(path, "string")),
        _ => Err(invalid(format!(
            "unsupported provider contract for {id}/{path}"
        ))),
    }
}

fn read_schema_matches(actual: &Kind, declared: &str) -> bool {
    if provider_schema(actual) == declared {
        return true;
    }
    let Kind::Matrix(element, axes) = actual else {
        return false;
    };
    if !matches!(axes.as_slice(), [Size::Fixed(1), Size::Fixed(_)]) {
        return false;
    }
    [vec![], vec![Size::Fixed(1), Size::Any]]
        .into_iter()
        .any(|axes| provider_schema(&Kind::Matrix(element.clone(), axes)) == declared)
}

fn read_request(id: &str, path: &str) -> RuntimeResourceReadRequest {
    RuntimeResourceReadRequest {
        base_uri: base(id).into(),
        path: path.into(),
        context_name: context_name(id).into(),
    }
}

// Preserve the physical schema, including zero-length rows. A column
// or higher-rank tensor is never flattened into a row on this boundary.
fn decode_row(v: &mech_core::Value) -> MResult<Value> {
    use mech_core::snapshot::SequenceView;
    let schemas = v
        .schemas()
        .ok_or_else(|| invalid("missing matrix schemas"))?;
    let schema = schemas
        .entry(v.schema())
        .ok_or_else(|| invalid("missing matrix schema"))?
        .schema();
    let SchemaBody::Matrix {
        element,
        dimensions,
    } = schema.body()
    else {
        return Err(invalid("incompatible matrix schema"));
    };
    let [rows, columns] = dimensions.as_ref() else {
        return Err(invalid("expected two sensor axes"));
    };
    let cells = v
        .matrix_view()
        .ok_or_else(|| invalid("missing matrix storage"))?
        .elements();
    if v.shape().resolve_dimension(rows).ok() != Some(1)
        || v.shape().resolve_dimension(columns).ok() != Some(cells.len() as u64)
    {
        return Err(invalid("expected a numeric sensor row"));
    }
    let (repr, values) = match cells {
        SequenceView::U16(data) => (
            Repr::U16,
            data.iter().copied().map(Number::from_u16).collect(),
        ),
        SequenceView::F32(data) => (
            Repr::F32,
            data.iter()
                .map(|x| Number::from_f32(x.to_f32()))
                .collect::<Result<_, _>>()
                .map_err(failed)?,
        ),
        SequenceView::F64(data) => (
            Repr::F64,
            data.iter()
                .map(|x| Number::from_f64(x.to_f64()))
                .collect::<Result<_, _>>()
                .map_err(failed)?,
        ),
        _ => return Err(invalid("unsupported sensor row representation")),
    };
    if **element != repr.builtin().unwrap().schema_body() {
        return Err(invalid("matrix element disagrees with provider storage"));
    }
    Value::numeric_row(NumericKind::scalar(repr), values).map_err(failed)
}

fn decode_sample(v: &mech_core::Value) -> MResult<Value> {
    let n = match v.data() {
        ValueData::Matrix(_) => return decode_row(v),
        ValueData::String(s) => return Ok(Value::string(s.to_string())),
        ValueData::F32(x) => Number::from_f32(x.to_f32()),
        ValueData::F64(x) => Number::from_f64(x.to_f64()),
        ValueData::U64(x) => Number::literal(&x.to_string(), None)
            .and_then(|n| n.resolve(Some(&NumericKind::scalar(Repr::U64)))),
        _ => return Err(invalid("unsupported Platform provider observation schema")),
    };
    n.map(Value::numeric).map_err(failed)
}

impl Environment<'_> {
    pub(super) fn sample(&self, id: &str, path: &str) -> MResult<Value> {
        self.proof
            .platform_context(self.runtime, base(id), path, ResourceIntent::Read)?;
        decode_sample(&self.runtime.resources.read(read_request(id, path))?)
    }
}

impl MechRuntime {
    /// A view is a provider schema obligation, even when the callback never
    /// exercises it. These are planning hooks, never live reads or writes.
    fn check_platform_view(&self, id: &str, cap: &Capability) -> MResult<()> {
        let uri = base(id);
        let provider = self.resources.resident_provider_binding(uri)?;
        if cap.operation == Operation::Read {
            // CLI wildcards describe a family of string paths. Ask only for
            // the representative schema, never for an argument named "*".
            let path = match (uri, cap.path.as_str()) {
                (ARGS, "*") => "1",
                (ENV, "*") => "HOME",
                (_, path) => path,
            };
            let read = read_request(id, path);
            if provider.semantic_read_contract()? != Some(crate::resource_observation_contract())
                || provider.observation_requires_input_driver(&read)?
            {
                return Err(invalid("expected a non-consuming snapshot provider"));
            }
            let sample = decode_sample(&provider.plan_read(read)?)?;
            // A provider can satisfy a dynamic width with a concrete row.
            // The caller rechecks the actual axes on every sampled value.
            if !read_schema_matches(sample.kind(), &cap.schema) {
                return Err(invalid(format!(
                    "provider schema disagrees with the context view at {id}/{path}"
                )));
            }
        } else {
            let intent = RuntimeResourceWriteIntent::Send;
            if provider.semantic_write_contract(intent)? != Some(crate::compute_effect_contract()) {
                return Err(invalid("expected a deferred at-most-once text provider"));
            }
            let request = RuntimeResourceWritePreflightRequest {
                base_uri: uri.into(),
                path: cap.path.clone(),
                context_name: context_name(id).into(),
                operation: RuntimeCapabilityOperation::Write,
                intent,
            };
            let schema = SchemaDraft {
                dimension_parameters: Box::new([]),
                body: SchemaBody::String,
            }
            .finalize()
            .map_err(|e| invalid(format!("string payload schema: {e:?}")))?;
            if self.resources.preflight_write_schema(request, &schema)?
                != ResourceSchemaPreflight::Validated
            {
                return Err(invalid(format!(
                    "missing provider evidence for {id}/{}<string>",
                    cap.path
                )));
            }
        }
        Ok(())
    }

    pub(super) fn admit_platform(
        &self,
        module: &Module,
    ) -> MResult<(
        Host<Value>,
        ResidentAdmissionProof,
        RuntimeProgramExecutionInfo,
    )> {
        // Bind the full provider interface separately from the grant table.
        // A quiet callback still requires its logger to accept strings.
        let mut views = BTreeMap::<&str, Vec<Capability>>::new();
        let mixed_args = module
            .requirements()
            .iter()
            .any(|a| base(&a.provider) == ARGS && a.access.path == "count")
            || module
                .views()
                .any(|(id, view)| base(id) == ARGS && view.iter().any(|a| a.path == "count"));
        for (id, view) in module.views() {
            let caps = views.entry(id).or_default();
            for access in view {
                let cap = capability(id, access)?;
                if mixed_args && base(id) == ARGS && cap == Capability::read("*", "string") {
                    // Argument positions are strings but count is a u64.
                    // One wildcard cannot prove both schemas. Expand only
                    // to the concrete checked accesses of this binding.
                    for a in module.requirements().iter().filter(|a| a.provider == id) {
                        let exact = capability(id, &a.access)?;
                        if exact.operation != Operation::Read || exact.path.contains('*') {
                            return Err(invalid("mixed CLI arguments require concrete read paths"));
                        }
                        if !caps.contains(&exact) {
                            caps.push(exact);
                        }
                    }
                } else if !caps.contains(&cap) {
                    caps.push(cap);
                }
            }
        }

        let mut table = vec![];
        for action in module.requirements() {
            let id = action.provider.as_str();
            let access = &action.access;
            if action.assignment {
                return Err(invalid(format!(
                    "provider {id} requires an assignment protocol at {}",
                    access.path
                )));
            }
            let required = capability(id, access)?;
            let caps = views
                .get_mut(id)
                .ok_or_else(|| invalid(format!("unknown context {id}")))?;
            if !caps.iter().any(|c| {
                c.operation == required.operation
                    && c.schema == required.schema
                    && path_covers(&c.path, &required.path)
            }) {
                return Err(invalid(format!(
                    "context {id} does not permit {} at {}",
                    access.operation, access.path
                )));
            }
            // Preflight concrete paths reached via a wider declaration too.
            if !caps.contains(&required) {
                caps.push(required);
            }
            table.push(ApplicationRequirement::Resource(ExecutionResourceRequest {
                base_uri: base(id).into(),
                context_name: context_name(id).into(),
                operation: access.operation.trim_start_matches(':').into(),
                intent: if access.operation == ":read" {
                    ResourceIntent::Read
                } else {
                    ResourceIntent::Send
                },
                delivery: ResourceDelivery::Snapshot,
                path: access.path.clone(),
            }));
        }
        table.sort_by(compare_application_requirements);
        table.dedup();
        let table = ApplicationRequirementTable::from_canonical_entries(table)
            .map_err(|e| invalid(format!("{e:?}")))?;
        // Reject missing or finite-use grants before any provider hooks.
        let proof = self.build_requirement_authority(&table)?;
        let mut host = Host::<Value>::default();
        for (id, caps) in views {
            self.resources.resident_provider_binding(base(id))?;
            for cap in &caps {
                self.check_platform_view(id, cap)?;
            }
            host.bind(id, base(id), caps).map_err(invalid)?;
        }
        let mut reads = 0;
        for (_, requirement) in table.iter() {
            let ApplicationRequirement::Resource(request) = requirement else {
                return Err(invalid("expected a Platform resource requirement"));
            };
            let operation = if request.intent == ResourceIntent::Read {
                reads += 1;
                Operation::Read
            } else {
                Operation::Write
            };
            host.grant(&request.base_uri, operation, &request.path, None)
                .map_err(invalid)?;
        }
        let limits = &self.config.limits;
        host.set_budget(
            limits.max_steps_per_turn_as_usize()?,
            limits
                .max_output_bytes
                .and_then(|n| usize::try_from(n).ok())
                .unwrap_or(usize::MAX),
            |v| v.text().map_or(usize::MAX, str::len),
        )
        .map_err(invalid)?;
        Ok((
            host,
            proof,
            RuntimeProgramExecutionInfo {
                route: RuntimeProgramRoute::Draft16Reference,
                requirement_count: table.len(),
                observation_count: reads,
                effect_count: table.len() - reads,
                resident_accepted_turns: 1,
                ..Default::default()
            },
        ))
    }

    /// Inspect a committed action without re-entering the accepted turn.
    pub fn pending_platform_action(&self) -> Option<&Intent<Value>> {
        let ActiveProgramExecution::Platform(s) = &self.active_program else {
            return None;
        };
        s.host.pending().front()
    }
    /// Trusted provider confirmation for an uncertain action. A negative
    /// confirmation permits retry with the same ID and a fresh grant check.
    pub fn confirm_platform_delivery(&mut self, id: ActionId, delivered: bool) -> MResult<()> {
        let ActiveProgramExecution::Platform(s) = &mut self.active_program else {
            return Err(invalid_active_program("no active Platform program"));
        };
        s.host.confirm(id, delivered).map_err(failed)
    }
}

impl Session {
    pub(super) fn dispatch(&mut self, runtime: &mut MechRuntime) -> MResult<()> {
        while !self.host.pending().is_empty() {
            let mut failure = None;
            let status = self
                .host
                .dispatch(|action| {
                    let mut context = match self.proof.platform_context(
                        runtime,
                        &action.resource,
                        &action.path,
                        ResourceIntent::Send,
                    ) {
                        Ok(context) => context,
                        Err(e) => {
                            failure = Some(e);
                            return Delivery::Denied;
                        }
                    };
                    let mut deliver = || -> MResult<()> {
                        if action.kind != Write::Send {
                            return Err(invalid("the provider requires a deferred send"));
                        }
                        let text = action
                            .payload
                            .text()
                            .ok_or_else(|| invalid("expected a string payload"))?;
                        runtime
                            .write_resource_with_context(
                                &mut context,
                                RuntimeResourceWriteCommand {
                                    base_uri: action.resource.clone(),
                                    path: action.path.clone(),
                                    context_name: context_name(&action.resource).into(),
                                    operation: RuntimeCapabilityOperation::Write,
                                    intent: RuntimeResourceWriteIntent::Send,
                                    value: RuntimeHostInputValue::String(text.into())
                                        .into_value()?,
                                },
                            )
                            .map(drop)
                    };
                    match deliver() {
                        Ok(()) => Delivery::Delivered,
                        Err(e) => {
                            failure = Some(e);
                            Delivery::Uncertain
                        }
                    }
                })
                .map_err(failed)?;
            if let Some(err) = failure {
                return Err(err);
            }
            if status != Some(Delivery::Delivered) {
                return Err(failed("committed action is awaiting delivery"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_contract_limits_a_dynamic_row_to_one_axis_of_variation() {
        let row =
            |repr, axes| Kind::Matrix(Box::new(Kind::Numeric(NumericKind::scalar(repr))), axes);
        let read = |axes| {
            capability(
                "sensor://flight/events",
                &Access {
                    operation: ":read".into(),
                    path: "row".into(),
                    payload: Some(row(Repr::U16, axes)),
                },
            )
        };
        let one = Size::Fixed(1);
        let dynamic = read(vec![one.clone(), Size::Any]).unwrap();
        let fixed = read(vec![one.clone(), Size::Fixed(3)]).unwrap();
        for width in [0, 3, 1080] {
            let actual = row(Repr::U16, vec![one.clone(), Size::Fixed(width)]);
            assert!(read_schema_matches(&actual, &dynamic.schema));
            assert_eq!(read_schema_matches(&actual, &fixed.schema), width == 3);
        }
        assert!(read(vec![Size::Any, Size::Any]).is_err());
        assert!(!read_schema_matches(
            &row(Repr::U16, vec![Size::Fixed(3), one.clone()]),
            &dynamic.schema
        ));
        assert!(!read_schema_matches(
            &row(Repr::F64, vec![one, Size::Fixed(3)]),
            &dynamic.schema
        ));
    }
}
