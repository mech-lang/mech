//! Construct a table from named, aligned scalar vectors.
use super::*;
use crate::resident::budget::{self, PreparedKernel, ResidentBudgetMeter};
use mech_core::snapshot::{SnapshotValidationContext, TableColumnDraft, ValueFootprint};
use mech_core::{ResidentPortLayout, SchemaTable, ValueDraft};

pub(super) fn matches(request: &ResidentKernelBindRequest<'_>) -> bool {
    let Some(SchemaBody::Table {
        columns,
        rows: CardinalitySpec::Exact(_),
    }) = request
        .schemas
        .get(request.output.schema_id)
        .map(|s| s.body())
    else {
        return false;
    };
    !columns.is_empty() && columns.len() == request.inputs.len() && columns.iter().zip(request.inputs).all(|(column, port)| {
        matches!(request.schemas.get(port.schema_id).map(|s|s.body()), Some(SchemaBody::Matrix {element,dimensions})
            if mech_core::table_vector_axis(dimensions).is_some() && **element == column.schema && mech_core::is_table_vector_element(element))
    })
}

struct Plan {
    inputs: Box<[ResidentPortLayout]>,
    output: ResidentPortLayout,
    schemas: Arc<SchemaTable>,
}

pub(super) fn bind(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    let plan = Plan {
        inputs: request.inputs.to_vec().into_boxed_slice(),
        output: request.output.clone(),
        schemas: Arc::new(request.schemas.clone()),
    };
    Ok(BoundResidentKernel::new(execute, Box::new([]))
        .with_snapshot_output(mech_core::ResidentSnapshotOutput {
            schema: plan.output.schema_id,
            schema_key: plan.output.schema_key,
            shape: plan.output.shape_instance.clone(),
            exact_cardinality: None,
            maximum_cardinality: None,
        })
        .with_snapshot_schemas(request.schemas.clone())
        .with_retained_state(Arc::new(plan))
        .with_work_accounting(mech_core::ResidentKernelWorkAccounting::RuntimeMetered))
}

fn execute(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let err = || ResidentKernelError::InvalidShape;
    let plan = kernel
        .retained_state::<Plan>()
        .ok_or(ResidentKernelError::InvalidInput)?;
    let ResidentValueMut::Snapshot([target]) = output else {
        return Err(ResidentKernelError::InvalidOutput);
    };
    let schema = plan
        .schemas
        .get(plan.output.schema_id)
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let SchemaBody::Table { columns, .. } = schema.body() else {
        return Err(ResidentKernelError::InvalidOutput);
    };
    let mut meter = ResidentBudgetMeter::default();
    let mut rows = None;
    let mut nodes = 1u64;
    let mut bytes = schema.clone_allocation_bound_bytes().ok_or_else(err)?;
    for (i, port) in plan.inputs.iter().enumerate() {
        let input = inputs.get(i).ok_or(ResidentKernelError::InvalidInput)?;
        let source = plan
            .schemas
            .get(port.schema_id)
            .ok_or(ResidentKernelError::InvalidInput)?;
        let (n, payload) = match input {
            ResidentValueRef::Snapshot([Some(v)])
                if port.kind == ResidentValueKind::Snapshot
                    && v.schema_key() == port.schema_key
                    && mech_core::shape_change_allowed(source, &port.shape_instance, v.shape()) =>
            {
                let ValueData::Matrix(m) = v.data() else {
                    return Err(ResidentKernelError::InvalidInput);
                };
                let footprint = budget::measure_borrowed_canonical_value_footprint(
                    &mut meter,
                    v,
                    &plan.schemas,
                )?;
                (m.elements().len(), footprint.retained_bytes)
            }
            ResidentValueRef::Snapshot(_) => return Err(ResidentKernelError::InvalidInput),
            dense => {
                let n = port.shape.len().ok_or_else(err)?;
                if n != dense.len() {
                    return Err(err());
                }
                let payload = match dense {
                    ResidentValueRef::String(v) => {
                        meter.charge_compute_work(budget::checked_u64(n)?)?;
                        v.iter()
                            .try_fold(0u64, |sum, s| sum.checked_add(s.len() as u64))
                            .ok_or_else(err)?
                    }
                    _ => 0,
                };
                (n, payload)
            }
        };
        if rows.replace(n).is_some_and(|prior| prior != n) {
            return Err(err());
        }
        let n = budget::checked_u64(n)?;
        nodes = nodes
            .checked_add(n)
            .and_then(|v| v.checked_add(2))
            .ok_or_else(err)?;
        let slots = n
            .checked_mul(
                (core::mem::size_of::<ValueDataDraft>() + core::mem::size_of::<ValueData>()) as u64,
            )
            .ok_or_else(err)?;
        bytes = bytes
            .checked_add(slots)
            .and_then(|v| v.checked_add(payload))
            .and_then(|v| v.checked_add(columns[i].name.len() as u64 + 128))
            .ok_or_else(err)?;
    }
    let n = budget::checked_u64(rows.ok_or_else(err)?)?;
    if let Some(prior) = target.as_ref() {
        let old = budget::published_canonical_footprint(&mut meter, prior, &plan.schemas)?;
        let projected = ValueFootprint {
            encoded_bytes: bytes,
            retained_bytes: bytes,
            node_count: nodes,
        };
        let equality = budget::projected_language_equality_work(
            &plan.schemas,
            prior,
            old,
            plan.output.schema_id,
            schema.dimension_parameters().len(),
            projected,
        )?;
        meter.charge_comparison_work(equality)?;
        meter.charge_compute_work(equality)?;
    }
    let copies = bytes.checked_mul(3).ok_or_else(err)?;
    meter.charge_compute_work(copies)?;
    meter.charge_temporary_bytes(copies)?;
    meter.charge_cloned_bytes(copies)?;
    meter.charge_retained_nodes(nodes)?;
    let mut estimate = meter.estimate();
    estimate.set_output_elements(n.checked_mul(columns.len() as u64).ok_or_else(err)?);
    estimate.set_output_bytes(bytes);
    PreparedKernel::new((), estimate).admit()?.into_plan();
    let shape = mech_core::shape_for_resolved_extents(schema, &[n]).map_err(|_| err())?;
    let columns = columns
        .iter()
        .enumerate()
        .map(|(i, column)| {
            let values = match inputs.get(i).ok_or(ResidentKernelError::InvalidInput)? {
                ResidentValueRef::Snapshot([Some(v)]) => {
                    let ValueDataDraft::Matrix(elements) = v
                        .canonical_data_draft()
                        .map_err(|_| ResidentKernelError::InvalidInput)?
                    else {
                        return Err(ResidentKernelError::InvalidInput);
                    };
                    elements
                }
                ResidentValueRef::Bool(v) => v
                    .iter()
                    .map(|x| match x {
                        0 => Ok(ValueDataDraft::Bool(false)),
                        1 => Ok(ValueDataDraft::Bool(true)),
                        _ => Err(ResidentKernelError::InvalidInput),
                    })
                    .collect::<Result<Box<[_]>, _>>()?,
                ResidentValueRef::String(v) => {
                    v.iter().cloned().map(ValueDataDraft::String).collect()
                }
                ResidentValueRef::Index(v) => {
                    v.iter().copied().map(ValueDataDraft::Index).collect()
                }
                ResidentValueRef::F64(v) => v
                    .iter()
                    .map(|&n| ValueDataDraft::F64(F64Bits::from_f64(n)))
                    .collect(),
                _ => return Err(ResidentKernelError::InvalidInput),
            };
            Ok(TableColumnDraft {
                name: column.name.clone(),
                values,
            })
        })
        .collect::<Result<Box<[_]>, _>>()?;
    let next = ValueDraft {
        schema: plan.output.schema_id,
        shape_values: shape.parameter_values().into(),
        data: ValueDataDraft::Table(columns),
    }
    .finalize(&SnapshotValidationContext::with_shared_schemas(
        &plan.schemas,
    ))
    .map_err(|_| ResidentKernelError::InvalidOutput)?;
    let changed = target
        .as_ref()
        .map(|old| {
            old.snapshot_eq(&plan.schemas, &next, &plan.schemas)
                .map(|same| !same)
        })
        .transpose()
        .map_err(|_| ResidentKernelError::InvalidOutput)?
        .unwrap_or(true);
    *target = Some(next);
    Ok(changed)
}
