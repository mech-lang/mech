use super::*;
use crate::resident::budget::{
    KernelCostEstimate, PreparedKernel, projected_canonical_value_footprint, resident_cost,
};
use mech_core::snapshot::{checked_numeric_sum, numeric_sum_element};

pub(in crate::resident) fn bind(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    validate_full_write(
        request,
        1,
        ShapeRule::Declared,
        ChangeDetectionPolicy::ExactScalar,
    )?;
    let [input] = request.inputs else {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    };
    let matrix = request
        .schemas
        .get(input.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    let scalar = request
        .schemas
        .get(request.output.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    let SchemaBody::Matrix {
        element,
        dimensions,
    } = matrix.body()
    else {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    };
    let f64_element = element.as_ref() == &SchemaBody::FloatingPoint(mech_core::FloatWidth::W64);
    if dimensions.len() != 2
        || scalar.body() != element.as_ref()
        || !numeric_sum_element(element)
        || request.output.shape != ResidentShape::SCALAR
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let params = match input.kind {
        ResidentValueKind::F64 if f64_element => {
            vec![input.shape.rows as u64, input.shape.columns as u64]
        }
        ResidentValueKind::Snapshot if input.shape == ResidentShape::SCALAR => Vec::new(),
        _ => return Err(ResidentKernelBindError::UnsupportedLayout),
    };
    let kernel =
        bound(execute, params.into_boxed_slice())?.with_snapshot_schemas(request.schemas.clone());
    match request.output.kind {
        ResidentValueKind::Snapshot => {
            Ok(kernel.with_snapshot_output(snapshot_output_metadata(request)))
        }
        ResidentValueKind::F64 if f64_element => Ok(kernel),
        _ => Err(ResidentKernelBindError::UnsupportedLayout),
    }
}

enum Input<'a> {
    Snapshot(SequenceView<'a>, &'a SchemaBody),
    Dense(&'a [f64], usize, usize),
}

impl Input<'_> {
    fn count(&self) -> usize {
        match self {
            Self::Snapshot(values, _) => values.len(),
            Self::Dense(values, _, _) => values.len(),
        }
    }

    fn compute_work(&self) -> Result<usize, ResidentKernelError> {
        let per_element = match self {
            Self::Snapshot(_, SchemaBody::Rational64) => RATIONAL_REDUCTION_TERM_COMPUTE_WORK,
            _ => 2,
        };
        self.count()
            .checked_mul(per_element)
            .and_then(|work| work.checked_add(2))
            .ok_or(ResidentKernelError::InvalidShape)
    }

    fn sum(self) -> Result<ValueDataDraft, ResidentKernelError> {
        match self {
            Self::Snapshot(values, _) => {
                checked_numeric_sum(values).ok_or(ResidentKernelError::Arithmetic)
            }
            Self::Dense(values, rows, columns) => {
                // Dense Mech cells store columns contiguously. Visit the same
                // logical order as packed canonical matrices.
                let total = if rows <= 1 || columns <= 1 {
                    values.iter().fold(0.0, |total, value| total + value)
                } else {
                    (0..rows)
                        .flat_map(|row| (0..columns).map(move |column| values[row + column * rows]))
                        .fold(0.0, |total, value| total + value)
                };
                Ok(ValueDataDraft::F64(F64Bits::from_f64(total)))
            }
        }
    }
}

fn execute(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let input = match (inputs.get(0), kernel.parameters()) {
        (Some(ResidentValueRef::Snapshot([Some(input)])), []) => {
            let schemas = kernel
                .snapshot_schemas()
                .ok_or(ResidentKernelError::InvalidInput)?;
            let schema = input
                .validate_against(schemas)
                .map_err(|_| ResidentKernelError::InvalidInput)?;
            let SchemaBody::Matrix { element, .. } = schema.body() else {
                return Err(ResidentKernelError::InvalidInput);
            };
            let matrix = input
                .matrix_view()
                .ok_or(ResidentKernelError::InvalidInput)?;
            let (rows, columns) = snapshot_matrix_dimensions(input, schema.body())?;
            if rows.checked_mul(columns) != Some(matrix.elements().len())
                || !numeric_sum_element(element)
            {
                return Err(ResidentKernelError::InvalidShape);
            }
            Input::Snapshot(matrix.elements(), element)
        }
        (Some(ResidentValueRef::F64(values)), [rows, columns]) => {
            let (rows, columns) = (*rows as usize, *columns as usize);
            if rows.checked_mul(columns) != Some(values.len()) {
                return Err(ResidentKernelError::InvalidShape);
            }
            Input::Dense(values, rows, columns)
        }
        _ => return Err(ResidentKernelError::InvalidInput),
    };
    let work = input.compute_work()?;
    match output {
        ResidentValueMut::Snapshot([_]) => {
            let metadata = kernel
                .snapshot_output()
                .ok_or(ResidentKernelError::InvalidOutput)?;
            let schema = kernel
                .snapshot_schemas()
                .and_then(|schemas| schemas.get(metadata.schema))
                .ok_or(ResidentKernelError::InvalidOutput)?;
            let width = snapshot_fixed_element_encoded_bytes(schema.body())
                .ok_or(ResidentKernelError::InvalidOutput)?;
            let footprint = projected_canonical_value_footprint(
                ValueFootprint {
                    encoded_bytes: width as u64,
                    retained_bytes: core::mem::size_of::<ValueData>() as u64,
                    node_count: 1,
                },
                0,
            )?;
            PreparedKernel::new(
                (),
                resident_cost! {
                    compute_work: work,
                    comparison_work: 1,
                    output_elements: 1,
                    output_bytes: footprint.retained_bytes,
                    temporary_bytes: footprint.retained_bytes,
                    retained_nodes: footprint.node_count,
                    ..KernelCostEstimate::default()
                },
            )
            .admit()?
            .into_plan();
            write_snapshot_data_with_work_budget(kernel, output, input.sum()?, Some(1))
        }
        ResidentValueMut::F64(output @ [_]) => {
            PreparedKernel::new(
                (),
                resident_cost! {
                    compute_work: work,
                    comparison_work: 1,
                    output_elements: 1,
                    output_bytes: core::mem::size_of::<f64>(),
                    ..KernelCostEstimate::default()
                },
            )
            .admit()?
            .into_plan();
            let ValueDataDraft::F64(value) = input.sum()? else {
                return Err(ResidentKernelError::InvalidOutput);
            };
            Ok(replace_f64(output, |_| value.to_f64()))
        }
        _ => Err(ResidentKernelError::InvalidOutput),
    }
}
