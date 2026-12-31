//! Lift the checked scalar primitive over its existing matrix ports. Metadata
//! (scale, bounds, comparison mask) stays scalar. No specialization depends
//! on the dimensions of the first snapshot seen at activation.
use super::*;

type Error = ResidentKernelError;
type Draft = ValueDataDraft;

// Every logical data port has a storage tag and two physical extents.
// A snapshot supplies its logical dimensions when the operation runs.
const PORT_WORDS: usize = 3;

pub(super) fn element<'a>(
    request: &'a ResidentKernelBindRequest<'_>,
    port: &mech_core::ResidentPortLayout,
) -> Option<&'a SchemaBody> {
    request
        .schemas
        .get(port.schema_id)
        .map(|s| comparison_element_body(s.body()))
}

pub(super) fn snapshot_matrix(
    request: &ResidentKernelBindRequest<'_>,
    port: &mech_core::ResidentPortLayout,
) -> bool {
    port.kind == ResidentValueKind::Snapshot
        && matches!(
            request.schemas.get(port.schema_id).map(|s| s.body()),
            Some(SchemaBody::Matrix { .. })
        )
}

pub(super) fn bind(
    request: &ResidentKernelBindRequest<'_>,
    operands: usize,
    executor: mech_core::ResidentKernelExecutor,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    let bad = || ResidentKernelBindError::UnsupportedLayout;
    let mut shaped = false;
    let mut geometry = Vec::with_capacity((operands + 1) * PORT_WORDS);
    for (index, port) in request
        .inputs
        .get(..operands)
        .ok_or_else(bad)?
        .iter()
        .chain([&request.output])
        .enumerate()
    {
        let body = request.schemas.get(port.schema_id).ok_or_else(bad)?.body();
        let matrix = matches!(body, SchemaBody::Matrix { .. });
        if matches!(body, SchemaBody::Matrix { dimensions, .. } if dimensions.len() != 2) {
            return Err(bad());
        }
        if index == operands {
            if shaped != matrix {
                return Err(bad());
            }
        } else {
            shaped |= matrix;
        }
        match port.kind {
            ResidentValueKind::Snapshot if port.shape == ResidentShape::SCALAR => {}
            ResidentValueKind::Bool | ResidentValueKind::F64
                if dense_kind_matches_schema_body(port.kind, comparison_element_body(body))
                    && comparison_logical_layout(request, port)?.1 == port.shape => {}
            _ => return Err(bad()),
        }
        geometry.extend([
            u64::from(port.kind == ResidentValueKind::Snapshot),
            u64::from(port.shape.rows),
            u64::from(port.shape.columns),
        ]);
    }
    if !shaped {
        geometry.clear();
    }
    Ok(super::bound(executor, geometry)?
        .with_work_accounting(ResidentKernelWorkAccounting::RuntimeMetered)
        .with_snapshot_schemas(request.schemas.clone())
        .with_snapshot_output(snapshot_output_metadata(request)))
}

pub(super) fn scalar(inputs: &dyn ResidentKernelInputs, i: usize) -> Result<Draft, Error> {
    match input(inputs, i)? {
        ResidentValueRef::F64([x]) => Ok(Draft::F64(F64Bits::from_f64(*x))),
        ResidentValueRef::Snapshot([Some(x)]) => {
            x.canonical_data_draft().map_err(|_| Error::InvalidInput)
        }
        _ => Err(Error::InvalidInput),
    }
}

fn operand<'a>(
    kernel: &'a BoundResidentKernel,
    inputs: &'a dyn ResidentKernelInputs,
    i: usize,
) -> Result<NumericInput<'a>, Error> {
    let [snapshot, rows, cols] = kernel
        .parameters()
        .chunks_exact(PORT_WORDS)
        .nth(i)
        .ok_or(Error::InvalidInput)?
    else {
        return Err(Error::InvalidInput);
    };
    NumericInput::resolve(
        kernel.snapshot_schemas().ok_or(Error::InvalidOutput)?,
        input(inputs, i)?,
        *snapshot != 0,
        *rows,
        *cols,
    )
}

/// Walk the selected lanes in one-based linear selection order. Emit dense
/// lanes in place, but publish a snapshot only after the last checked lane.
/// Applying a scalar to an empty matrix does not evaluate it.
pub(super) fn matrix(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
    work: usize,
    comparisons: usize,
    mut op: impl FnMut(Draft, Option<Draft>) -> Result<Draft, Error>,
) -> Result<bool, Error> {
    let schemas = kernel.snapshot_schemas().ok_or(Error::InvalidOutput)?;
    let left = operand(kernel, inputs, 0)?;
    let mut ports = kernel.parameters().chunks_exact(PORT_WORDS);
    let output_port = ports.next_back().ok_or(Error::InvalidInput)?;
    if !ports.remainder().is_empty() {
        return Err(Error::InvalidInput);
    }
    let right = match ports.len() {
        1 => None,
        2 => Some(operand(kernel, inputs, 1)?),
        _ => return Err(Error::InvalidInput),
    };
    let (rows, cols) = match &right {
        Some(r) => snapshot_broadcast_dimensions(left.dimensions, r.dimensions)?,
        None => left.dimensions,
    };
    let count = rows.checked_mul(cols).ok_or(Error::InvalidShape)?;
    let a = left.mode(rows, cols)?;
    let b = right.as_ref().map(|r| r.mode(rows, cols)).transpose()?;
    let shape = resolved_snapshot_output_shape(kernel, rows, cols)?;
    let input_len = left
        .len
        .checked_add(right.as_ref().map_or(0, |r| r.len))
        .ok_or(Error::InvalidShape)?;
    let work = count.checked_mul(work).ok_or(Error::InvalidShape)?;
    let pair;
    let one;
    let values: &[&Value] = match (left.value, right.as_ref().and_then(|r| r.value)) {
        (Some(a), Some(b)) => {
            pair = [a, b];
            &pair
        }
        (Some(a), None) | (None, Some(a)) => {
            one = [a];
            &one
        }
        _ => &[],
    };
    if matches!(output, ResidentValueMut::Snapshot(_)) {
        preflight_snapshot_arithmetic(kernel, schemas, values, &output, input_len, count, work)?;
    } else {
        if output_port != [0, rows as u64, cols as u64] || output.len() != count {
            return Err(Error::InvalidShape);
        }
        preflight_snapshot_dense_f64_output(schemas, values, input_len, count, work)?;
    }
    if comparisons != 0 {
        let operations = count.checked_mul(comparisons).ok_or(Error::InvalidShape)?;
        PreparedKernel::new(
            (),
            budget::resident_cost! {
                comparison_work: budget::checked_u64(operations)?,
                ..budget::KernelCostEstimate::default()
            },
        )
        .admit()?
        .into_plan();
    }
    let left = left.borrow()?;
    let right = right.as_ref().map(|r| r.borrow()).transpose()?;
    let mut lane = |i: usize| {
        let row = i % rows;
        let col = i / rows;
        let at = |mode| snapshot_binary_broadcast_index(mode, row, col, cols);
        op(
            left.at(at(a))?,
            right
                .as_ref()
                .zip(b)
                .map(|(r, mode)| r.at(at(mode)))
                .transpose()?,
        )
    };
    match output {
        ResidentValueMut::F64(dst) => {
            let mut changed = false;
            for (i, x) in dst.iter_mut().enumerate() {
                let Draft::F64(val) = lane(i)? else {
                    return Err(Error::InvalidOutput);
                };
                changed |= x.to_bits() != val.to_f64().to_bits();
                *x = val.to_f64();
            }
            Ok(changed)
        }
        ResidentValueMut::Bool(dst) => {
            let mut changed = false;
            for (i, x) in dst.iter_mut().enumerate() {
                let Draft::Bool(val) = lane(i)? else {
                    return Err(Error::InvalidOutput);
                };
                changed |= *x != u8::from(val);
                *x = u8::from(val);
            }
            Ok(changed)
        }
        ResidentValueMut::Snapshot(_) => {
            if rows == 1 || cols == 1 {
                if let Some(value) =
                    packed_snapshot_output::try_construct(kernel, &shape, count, &mut lane)
                {
                    return write_snapshot_value(kernel, output, value?);
                }
            }
            let mut out = vec![Draft::Bool(false); count];
            for i in 0..count {
                out[i % rows * cols + i / rows] = lane(i)?;
            }
            write_snapshot_data_for_shape_with_work_budget(
                kernel,
                output,
                &shape,
                Draft::Matrix(out.into_boxed_slice()),
                Some(0),
            )
        }
        _ => Err(Error::InvalidOutput),
    }
}
