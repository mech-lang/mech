//! Resolve positional slice endpoints against the geometry of the current matrix.
use super::*;
use mech_core::selector::{canonical_selector_range, signed_positional_ordinal};

#[derive(Debug)]
struct SelectorRangePlan {
    inputs: Vec<SchemaId>,
    base_kind: ResidentValueKind,
    dense_shape: ResidentShape,
    inclusive: bool,
    incremented: bool,
}

pub(in crate::resident) fn bind_selector_range_inclusive(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_selector_range(request, true, false)
}

pub(in crate::resident) fn bind_selector_range_exclusive(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_selector_range(request, false, false)
}

pub(in crate::resident) fn bind_selector_range_increment_inclusive(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_selector_range(request, true, true)
}

pub(in crate::resident) fn bind_selector_range_increment_exclusive(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_selector_range(request, false, true)
}

fn bind_selector_range(
    request: &ResidentKernelBindRequest<'_>,
    inclusive: bool,
    incremented: bool,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    let count = if incremented { 5 } else { 4 };
    validate_full_write(
        request,
        count,
        ShapeRule::Declared,
        ChangeDetectionPolicy::KernelReported,
    )?;
    if request.inputs.len() != count {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let layout_body = |layout: &mech_core::ResidentPortLayout| {
        request
            .schemas
            .get(layout.schema_id)
            .map(|s| s.body())
            .ok_or(ResidentKernelBindError::UnsupportedLayout)
    };
    let base = &request.inputs[0];
    if !matches!(layout_body(base)?, SchemaBody::Matrix { dimensions, .. } if dimensions.len() == 2)
        || !matches!(
            layout_body(&request.inputs[1])?,
            SchemaBody::UnsignedInteger(IntegerWidth::W64)
        )
        || request.inputs[1..]
            .iter()
            .any(|input| input.shape != ResidentShape::SCALAR)
        || request.inputs[2..]
            .iter()
            .any(|input| !layout_body(input).is_ok_and(mech_core::is_positional_selector_schema))
        || request.output.kind != ResidentValueKind::Snapshot
        || request.output.shape != ResidentShape::SCALAR
        || !matches!(layout_body(&request.output)?, SchemaBody::Matrix { element, dimensions } if dimensions.len()==2 && element.as_ref()==&SchemaBody::UnsignedInteger(IntegerWidth::W64))
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let plan = SelectorRangePlan {
        inputs: request.inputs.iter().map(|i| i.schema_id).collect(),
        base_kind: base.kind,
        dense_shape: base.shape,
        inclusive,
        incremented,
    };
    Ok(BoundResidentKernel::new(selector_range, Box::new([]))
        .with_retained_state(Arc::new(plan))
        .with_snapshot_schemas(request.schemas.clone())
        .with_snapshot_output(snapshot_output_metadata(request)))
}

fn scalar_value(
    input: ResidentValueRef<'_>,
    schema: SchemaId,
    schemas: &mech_core::SchemaTable,
) -> Result<ValueData, ResidentKernelError> {
    match input {
        ResidentValueRef::Snapshot([Some(v)])
            if v.schema() == schema && v.validate_against(schemas).is_ok() =>
        {
            Ok(v.data().clone())
        }
        ResidentValueRef::Index([v]) => Ok(ValueData::Index(*v)),
        ResidentValueRef::F64([v]) => Ok(ValueData::F64(F64Bits::from_f64(*v))),
        _ => Err(ResidentKernelError::InvalidInput),
    }
}

fn positive(value: &ValueData) -> bool {
    match snapshot_range_number(value) {
        Some(SnapshotRangeNumber::Unsigned(n)) => n > 0,
        Some(SnapshotRangeNumber::Signed(n)) => n > 0,
        Some(SnapshotRangeNumber::Float(n)) => n > 0.0,
        None => false,
    }
}

fn selector_range(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let plan: &SelectorRangePlan = kernel
        .retained_state()
        .ok_or(ResidentKernelError::InvalidInput)?;
    if inputs.len() != plan.inputs.len() {
        return Err(ResidentKernelError::InvalidInput);
    }
    let schemas = kernel
        .snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let base = input(inputs, 0)?;
    if base.kind() != plan.base_kind {
        return Err(ResidentKernelError::InvalidInput);
    }
    let (rows, columns) = match base {
        ResidentValueRef::Snapshot([Some(base)]) => {
            if base.schema() != plan.inputs[0] {
                return Err(ResidentKernelError::InvalidInput);
            }
            let schema = base
                .validate_against(schemas)
                .map_err(|_| ResidentKernelError::InvalidInput)?;
            snapshot_matrix_dimensions(base, schema.body())?
        }
        ResidentValueRef::Snapshot(_) => return Err(ResidentKernelError::InvalidInput),
        dense => {
            let (rows, cols) = (
                plan.dense_shape.rows as usize,
                plan.dense_shape.columns as usize,
            );
            if rows.checked_mul(cols) != Some(dense.len()) {
                return Err(ResidentKernelError::InvalidShape);
            }
            (rows, cols)
        }
    };
    let upper = match scalar_value(input(inputs, 1)?, plan.inputs[1], schemas)? {
        ValueData::U64(0) => rows
            .checked_mul(columns)
            .ok_or(ResidentKernelError::InvalidShape)?,
        ValueData::U64(1) => rows,
        ValueData::U64(2) => columns,
        _ => return Err(ResidentKernelError::InvalidInput),
    };
    let bounds = (2..inputs.len())
        .map(|i| scalar_value(input(inputs, i)?, plan.inputs[i], schemas))
        .collect::<Result<Vec<_>, _>>()?;
    let first = &bounds[0];
    let last = &bounds[bounds.len() - 1];
    let relative = if positive(first) && positive(last) {
        None
    } else {
        let ordinal =
            |value| signed_positional_ordinal(value).map_err(|_| ResidentKernelError::InvalidInput);
        let step = if plan.incremented {
            Some(ordinal(&bounds[1])?)
        } else {
            None
        };
        Some(
            canonical_selector_range(upper, ordinal(first)?, step, ordinal(last)?, plan.inclusive)
                .map_err(|_| ResidentKernelError::InvalidInput)?,
        )
    };
    let count = if let Some(range) = relative {
        range.len()
    } else {
        mech_core::canonical_value_range_size(&bounds, plan.inclusive, plan.incremented)
            .map_err(|_| ResidentKernelError::InvalidInput)?
    };
    let shape = resolved_snapshot_output_shape(kernel, 1, count)?;
    preflight_snapshot_arithmetic(kernel, schemas, &[], &output, bounds.len(), count, count)?;
    let mut positions = Vec::new();
    positions
        .try_reserve_exact(count)
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    if let Some(range) = relative {
        positions.extend(range.one_based_positions().map(ValueDataDraft::U64));
    } else {
        mech_core::visit_canonical_value_range(
            &bounds,
            plan.inclusive,
            plan.incremented,
            count,
            |value| {
                let index = mech_core::canonical_positional_index(&value, upper)?;
                positions.push(ValueDataDraft::U64(index as u64 + 1));
                Ok::<_, mech_core::CanonicalSelectorError>(())
            },
        )
        .map_err(|_| ResidentKernelError::InvalidInput)?;
    }
    write_snapshot_data_for_shape_with_work_budget(
        kernel,
        output,
        &shape,
        ValueDataDraft::Matrix(positions.into_boxed_slice()),
        None,
    )
}
