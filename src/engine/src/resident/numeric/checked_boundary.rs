//! Compiler-emitted, portable numeric checks. These are ordinary pure
//! resident factories. A failing candidate never reaches the caller's slot.
use super::*;
use crate::resident::budget::{self, PreparedKernel, ResidentBudgetMeter};
use mech_core::{Value, snapshot::UnsignedMatrixBuffer};

fn bind(
    request: &ResidentKernelBindRequest<'_>,
    arity: usize,
    executor: mech_core::ResidentKernelExecutor,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    validate_full_write(
        request,
        arity,
        ShapeRule::SameAsInput { input: 0 },
        ChangeDetectionPolicy::KernelReported,
    )?;
    let first = &request.inputs[0];
    if first.schema_id != request.output.schema_id
        || first.kind != request.output.kind
        || first.shape != request.output.shape
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let kernel = bound(executor, Vec::<u64>::new())?;
    Ok(if first.kind == ResidentValueKind::Snapshot {
        kernel
            .with_snapshot_schemas(request.schemas.clone())
            .with_snapshot_output(snapshot_output_metadata(request))
    } else {
        kernel
    })
}

pub(super) fn bind_finite(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    let schema = request
        .schemas
        .get(request.output.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    if !matches!(
        comparison_element_body(schema.body()),
        SchemaBody::FloatingPoint(_)
    ) || !matches!(
        request.output.kind,
        ResidentValueKind::F64 | ResidentValueKind::Snapshot
    ) {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    bind(request, 1, finite)
}

fn finite(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let scalar = |v: &ValueData| match v {
        ValueData::F32(n) => n.to_f32().is_finite(),
        ValueData::F64(n) => n.to_f64().is_finite(),
        _ => false,
    };
    let source = input(inputs, 0)?;
    let n = match source {
        ResidentValueRef::F64(xs) => xs.len(),
        ResidentValueRef::Snapshot([Some(v)]) => match v.data() {
            ValueData::Matrix(m) => m.elements().len(),
            _ => 1,
        },
        _ => return Err(ResidentKernelError::InvalidInput),
    };
    PreparedKernel::new(
        (),
        budget::resident_cost! {
            compute_work: n, ..budget::KernelCostEstimate::default()
        },
    )
    .admit()?
    .into_plan();
    let valid = match source {
        ResidentValueRef::F64(xs) => xs.iter().all(|x| x.is_finite()),
        ResidentValueRef::Snapshot([Some(v)]) => match v.data() {
            ValueData::Matrix(m) => {
                let cells = m.elements();
                (0..n).all(|i| cells.value_at(i).as_ref().is_some_and(scalar))
            }
            x => scalar(x),
        },
        _ => false,
    };
    if !valid {
        return Err(ResidentKernelError::Arithmetic);
    }
    hold_state(kernel, inputs, output)
}

pub(super) fn bind_scale(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    let Some([_, numerator, denominator]) = request.inputs.get(..) else {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    };
    if request.output.kind != ResidentValueKind::Snapshot
        || !matches!(request.schemas.get(request.output.schema_id).map(|s|s.body()),
            Some(SchemaBody::Matrix {element,..}) if **element == SchemaBody::UnsignedInteger(IntegerWidth::W16))
        || [numerator, denominator].iter().any(|p| {
            p.kind != ResidentValueKind::Snapshot
                || !matches!(
                    request.schemas.get(p.schema_id).map(|s| s.body()),
                    Some(SchemaBody::UnsignedInteger(IntegerWidth::W64))
                )
        })
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    bind(request, 3, rescale)
}

fn rescale(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let read = |i| match input(inputs, i)? {
        ResidentValueRef::Snapshot([Some(v)]) => Ok(v),
        _ => Err(ResidentKernelError::InvalidInput),
    };
    let (ValueData::U64(n), ValueData::U64(d)) = (read(1)?.data(), read(2)?.data()) else {
        return Err(ResidentKernelError::InvalidInput);
    };
    if *n == 0 || *d == 0 {
        return Err(ResidentKernelError::Arithmetic);
    }
    let source = read(0)?;
    let ValueData::Matrix(row) = source.data() else {
        return Err(ResidentKernelError::InvalidInput);
    };
    let ResidentValueMut::Snapshot([target]) = output else {
        return Err(ResidentKernelError::InvalidOutput);
    };
    let schemas = kernel
        .shared_snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let metadata = kernel
        .snapshot_output()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let cells = row.elements();
    let count = cells.len();
    let mut meter = ResidentBudgetMeter::default();
    let src = budget::measure_canonical_value_footprint(&mut meter, source, schemas)?;
    let prior = target
        .as_ref()
        .map(|v| budget::published_canonical_footprint(&mut meter, v, schemas))
        .transpose()?
        .unwrap_or_else(ValueFootprint::zero);
    let live = budget::checked_cost_sum(&[src.retained_bytes, prior.retained_bytes])?;
    let measured = meter.estimate();
    PreparedKernel::new((),budget::resident_cost!{
        compute_work: budget::checked_cost_sum(&[measured.compute_work(),live,src.retained_bytes])?,
        comparison_work: budget::checked_cost_sum(&[measured.comparison_work(),live])?,
        output_elements: count, output_bytes: src.retained_bytes,
        temporary_bytes: live, retained_nodes: budget::checked_cost_sum(&[src.node_count,src.node_count,prior.node_count])?,
        ..budget::KernelCostEstimate::default()
    }).admit()?.into_plan();
    let mut magnitudes = Vec::new();
    magnitudes
        .try_reserve_exact(count)
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    for i in 0..count {
        let Some(ValueData::U16(x)) = cells.value_at(i) else {
            return Err(ResidentKernelError::InvalidInput);
        };
        // A u16 times a u64 fits in 80 bits. Never round or truncate.
        let scaled = u128::from(x) * u128::from(*n);
        let divisor = u128::from(*d);
        if scaled % divisor != 0 {
            return Err(ResidentKernelError::Arithmetic);
        }
        magnitudes
            .push(u16::try_from(scaled / divisor).map_err(|_| ResidentKernelError::Arithmetic)?);
    }
    let next = Value::from_unsigned_matrix_buffer(
        metadata.schema,
        source.shape().clone(),
        UnsignedMatrixBuffer::U16(magnitudes),
        Arc::clone(schemas),
    )
    .map_err(|_| ResidentKernelError::InvalidOutput)?;
    let changed = target
        .as_ref()
        .map(|v| v.snapshot_eq(schemas, &next, schemas))
        .transpose()
        .map_err(|_| ResidentKernelError::InvalidOutput)?
        != Some(true);
    *target = Some(next);
    Ok(changed)
}
