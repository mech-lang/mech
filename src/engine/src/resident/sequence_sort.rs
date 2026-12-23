//! Resident adapter for ordinary, exact lexicographic sort indices.
use std::sync::Arc;

use super::budget::{self, PreparedKernel, ResidentBudgetMeter};
use crate::intrinsics::sequence_sort as primitive;
use mech_core::{
    BoundResidentKernel, FunctionCatalogBuilder, IntegerWidth, MResult, ResidentKernelBindError,
    ResidentKernelBindRequest, ResidentKernelError, ResidentKernelInputs,
    ResidentKernelWorkAccounting, ResidentPortLayout, ResidentShape, ResidentSnapshotOutput,
    ResidentValueKind, ResidentValueMut, ResidentValueRef, ResolvedOperationContract, SchemaBody,
    SchemaId, SchemaKey, Value, ValueData,
};

pub(crate) fn install(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    #[cfg(any(
        feature = "pure_text",
        feature = "map_ops",
        feature = "sequence_buffers"
    ))]
    return super::native_collection_semantics::register_sort(builder);
    #[cfg(not(any(
        feature = "pure_text",
        feature = "map_ops",
        feature = "sequence_buffers"
    )))]
    {
        for (module, factory) in [
            ("sequence", bind as mech_core::ResidentKernelFactory),
            ("table", bind_table as mech_core::ResidentKernelFactory),
        ] {
            builder.insert_resident_factory(
                [module],
                "sort-indices",
                mech_core::ImplementationMemoryClass::CanonicalFinalize,
                factory,
            )?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct InputPlan {
    schema: SchemaId,
    key: SchemaKey,
    body: SchemaBody,
    kind: ResidentValueKind,
    dense_geometry: Option<(usize, usize)>,
}

fn geometry(
    body: &SchemaBody,
    shape: &mech_core::ShapeInstance,
) -> Result<(usize, usize), ResidentKernelError> {
    let SchemaBody::Matrix { dimensions, .. } = body else {
        return Err(ResidentKernelError::InvalidInput);
    };
    let [rows, columns] = dimensions.as_ref() else {
        return Err(ResidentKernelError::InvalidInput);
    };
    let extent = |dimension| {
        shape
            .resolve_dimension(dimension)
            .ok()
            .and_then(|value| usize::try_from(value).ok())
            .ok_or(ResidentKernelError::InvalidShape)
    };
    Ok((extent(rows)?, extent(columns)?))
}

fn input_plan(
    request: &ResidentKernelBindRequest<'_>,
    layout: &ResidentPortLayout,
    position: usize,
) -> Result<InputPlan, ResidentKernelBindError> {
    let schema = request
        .schemas
        .get(layout.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    let supported = match position {
        0 => {
            primitive::matrix_element(
                schema.body(),
                &SchemaBody::UnsignedInteger(IntegerWidth::W64),
            ) && layout.kind == ResidentValueKind::Snapshot
                && layout.shape == ResidentShape::SCALAR
        }
        2 => {
            primitive::matrix_element(schema.body(), &SchemaBody::String)
                && matches!(
                    layout.kind,
                    ResidentValueKind::Snapshot | ResidentValueKind::String
                )
        }
        _ => {
            schema.body() == &SchemaBody::String
                && matches!(
                    layout.kind,
                    ResidentValueKind::String | ResidentValueKind::Snapshot
                )
                && layout.shape == ResidentShape::SCALAR
        }
    };
    if !supported
        || (layout.kind == ResidentValueKind::Snapshot && layout.shape != ResidentShape::SCALAR)
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let dense_geometry = if position == 2 && layout.kind == ResidentValueKind::String {
        let actual = geometry(schema.body(), &layout.shape_instance)
            .map_err(|_| ResidentKernelBindError::UnsupportedLayout)?;
        if usize::try_from(layout.shape.rows).ok() != Some(actual.0)
            || usize::try_from(layout.shape.columns).ok() != Some(actual.1)
        {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        }
        Some(actual)
    } else {
        None
    };
    Ok(InputPlan {
        schema: layout.schema_id,
        key: layout.schema_key,
        body: schema.body().clone(),
        kind: layout.kind,
        dense_geometry,
    })
}

#[derive(Clone, Debug)]
struct Plan {
    inputs: Box<[InputPlan]>,
}

pub(super) fn bind(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_sort(request, false)
}
pub(super) fn bind_table(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_sort(request, true)
}

fn bind_sort(
    request: &ResidentKernelBindRequest<'_>,
    table: bool,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    if table && request.inputs.len() != 2 {
        return Err(ResidentKernelBindError::UnsupportedContract);
    }
    let ResolvedOperationContract::Declared(actual) = request.contract else {
        return Err(ResidentKernelBindError::UnsupportedContract);
    };
    let arity = request.inputs.len();
    let expected = primitive::contract_for(arity);
    if !matches!(arity, 2 | 4) || actual.inputs.len() != arity || actual.outputs.len() != 1 {
        return Err(ResidentKernelBindError::UnsupportedContract);
    }
    let expected_inputs = expected
        .inputs
        .resolve(arity)
        .map_err(|_| ResidentKernelBindError::UnsupportedContract)?;
    if actual.interaction != expected.interaction
        || actual
            .inputs
            .iter()
            .zip(request.inputs)
            .zip(expected_inputs.iter())
            .any(|((port, layout), policy)| {
                port.schema != layout.schema_id
                    || port.access != policy.access
                    || port.delivery != policy.delivery
            })
    {
        return Err(ResidentKernelBindError::UnsupportedContract);
    }
    let output = &actual.outputs[0];
    let policy = &expected.outputs[0];
    if output.schema != request.output.schema_id
        || output.access != policy.access
        || output.delivery != policy.delivery
        || output.construction != policy.construction
        || output.alias != policy.alias
        || output.change_detection != policy.change_detection
    {
        return Err(ResidentKernelBindError::UnsupportedContract);
    }
    let target = request
        .schemas
        .get(request.output.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    if !primitive::matrix_element(target.body(), &SchemaBody::Index)
        || !matches!(target.body(), SchemaBody::Matrix { dimensions, .. }
            if request.output.shape_instance.resolve_dimension(&dimensions[0]).ok() == Some(1))
        || !(request.output.kind == ResidentValueKind::Snapshot
            && request.output.shape == ResidentShape::SCALAR
            || request.output.kind == ResidentValueKind::Index && request.output.shape.rows == 1)
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    if request.output.kind == ResidentValueKind::Index {
        let (rows, columns) = geometry(target.body(), &request.output.shape_instance)
            .map_err(|_| ResidentKernelBindError::UnsupportedLayout)?;
        if rows != 1 || usize::try_from(request.output.shape.columns).ok() != Some(columns) {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        }
    }
    let inputs = if arity == 2 {
        let get = |layout: &ResidentPortLayout| {
            request
                .schemas
                .get(layout.schema_id)
                .ok_or(ResidentKernelBindError::UnsupportedLayout)
        };
        let schemas = if table {
            primitive::table::schemas
        } else {
            primitive::value_schemas
        };
        if !schemas(
            get(&request.inputs[0])?.body(),
            get(&request.inputs[1])?.body(),
            target.body(),
        ) {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        }
        request
            .inputs
            .iter()
            .enumerate().map(|(position, port)| {
                let body = get(port)?.body();
                let dense_geometry = if port.kind == ResidentValueKind::Snapshot && port.shape == ResidentShape::SCALAR {
                    None
                } else if !table && position == 0 && matches!((body,port.kind),
                    (SchemaBody::Matrix {element,..}, kind) if matches!((element.as_ref(),kind),
                        (SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),ResidentValueKind::F64) |
                        (SchemaBody::Index,ResidentValueKind::Index) | (SchemaBody::String,ResidentValueKind::String))) {
                    let (rows,cols) = geometry(body,&port.shape_instance).map_err(|_| ResidentKernelBindError::UnsupportedLayout)?;
                    if rows != port.shape.rows as usize || cols != port.shape.columns as usize { return Err(ResidentKernelBindError::UnsupportedLayout); }
                    Some((rows,cols))
                } else { return Err(ResidentKernelBindError::UnsupportedLayout); };
                Ok(InputPlan {
                    schema: port.schema_id,
                    key: port.schema_key,
                    body: get(port)?.body().clone(),
                    kind: port.kind,
                    dense_geometry,
                })
            })
            .collect::<Result<Box<[_]>, _>>()?
    } else {
        request
            .inputs
            .iter()
            .enumerate()
            .map(|(i, port)| input_plan(request, port, i))
            .collect::<Result<Box<[_]>, _>>()?
    };
    Ok(BoundResidentKernel::new(execute, Box::new([]))
        .with_retained_state(Arc::new(Plan { inputs }))
        .with_snapshot_output(ResidentSnapshotOutput {
            schema: request.output.schema_id,
            schema_key: request.output.schema_key,
            shape: request.output.shape_instance.clone(),
            exact_cardinality: None,
            maximum_cardinality: None,
        })
        .with_snapshot_schemas(request.schemas.clone())
        .with_work_accounting(ResidentKernelWorkAccounting::RuntimeMetered))
}

fn snapshot<'a>(
    plan: &InputPlan,
    input: ResidentValueRef<'a>,
) -> Result<&'a Value, ResidentKernelError> {
    let ResidentValueRef::Snapshot([Some(value)]) = input else {
        return Err(ResidentKernelError::InvalidInput);
    };
    if plan.kind != ResidentValueKind::Snapshot
        || value.schema() != plan.schema
        || value.schema_key() != plan.key
    {
        return Err(ResidentKernelError::InvalidInput);
    }
    Ok(value)
}

enum Strings<'a> {
    Canonical(&'a [Box<str>]),
    Dense(&'a [String], usize, usize),
}
impl Strings<'_> {
    fn len(&self) -> usize {
        match self {
            Self::Canonical(values) => values.len(),
            Self::Dense(values, ..) => values.len(),
        }
    }
    fn get(&self, ordinal: usize) -> &str {
        match self {
            Self::Canonical(values) => &values[ordinal],
            Self::Dense(values, rows, columns) => {
                &values[(ordinal % columns) * rows + ordinal / columns]
            }
        }
    }
}

fn strings<'a>(
    plan: &InputPlan,
    input: ResidentValueRef<'a>,
) -> Result<Strings<'a>, ResidentKernelError> {
    if let Some((rows, columns)) = plan.dense_geometry {
        let ResidentValueRef::String(values) = input else {
            return Err(ResidentKernelError::InvalidInput);
        };
        if rows.checked_mul(columns) != Some(values.len()) {
            return Err(ResidentKernelError::InvalidShape);
        }
        return Ok(Strings::Dense(values, rows, columns));
    }
    let value = snapshot(plan, input)?;
    let values =
        primitive::canonical_strings(value).map_err(|_| ResidentKernelError::InvalidInput)?;
    let (rows, columns) = geometry(&plan.body, value.shape())?;
    if rows.checked_mul(columns) != Some(values.len()) {
        return Err(ResidentKernelError::InvalidShape);
    }
    Ok(Strings::Canonical(values))
}

fn direction(
    plan: &InputPlan,
    input: ResidentValueRef<'_>,
) -> Result<primitive::Direction, ResidentKernelError> {
    let text = match input {
        ResidentValueRef::String([value]) if plan.kind == ResidentValueKind::String => {
            value.as_str()
        }
        value if plan.kind == ResidentValueKind::Snapshot => match snapshot(plan, value)?.data() {
            ValueData::String(value) => value.as_ref(),
            _ => return Err(ResidentKernelError::InvalidInput),
        },
        _ => return Err(ResidentKernelError::InvalidInput),
    };
    // Parsing compares only the exact three/four-byte spellings. All longer
    // values reject by length; no payload-sized scan or temporary is needed.
    primitive::Direction::parse(text).map_err(|_| ResidentKernelError::InvalidInput)
}

fn execute(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let plan = kernel
        .retained_state::<Plan>()
        .ok_or(ResidentKernelError::InvalidInput)?;
    if plan.inputs.len() == 2 && matches!(plan.inputs[0].body, SchemaBody::Matrix { .. }) {
        let direction = snapshot(
            &plan.inputs[1],
            inputs.get(1).ok_or(ResidentKernelError::InvalidInput)?,
        )?;
        let direction =
            primitive::enum_direction(direction).map_err(|_| ResidentKernelError::InvalidInput)?;
        let port = &plan.inputs[0];
        let source = inputs.get(0).ok_or(ResidentKernelError::InvalidInput)?;
        let values = match (port.kind, source) {
            (ResidentValueKind::F64, ResidentValueRef::F64(v)) => primitive::SortValues::Floats(v),
            (ResidentValueKind::String, ResidentValueRef::String(v)) => {
                primitive::SortValues::Text(v)
            }
            (ResidentValueKind::Index, ResidentValueRef::Index(v)) => {
                primitive::SortValues::Canonical(mech_core::snapshot::SequenceView::Index(v))
            }
            (ResidentValueKind::Snapshot, v) => {
                let value = snapshot(port, v)?;
                let ValueData::Matrix(matrix) = value.data() else {
                    return Err(ResidentKernelError::InvalidInput);
                };
                primitive::SortValues::Canonical(matrix.elements())
            }
            _ => return Err(ResidentKernelError::InvalidInput),
        };
        let n = values.len();
        if port
            .dense_geometry
            .is_some_and(|(r, c)| r.checked_mul(c) != Some(n))
        {
            return Err(ResidentKernelError::InvalidShape);
        }
        let mut meter = ResidentBudgetMeter::default();
        meter.charge_compute_work(budget::checked_u64(n)?)?;
        let width = values
            .width()
            .map_err(|_| ResidentKernelError::InvalidInput)?;
        let work =
            primitive::sorting_work(n, width).map_err(|_| ResidentKernelError::InvalidShape)?;
        return finish_sort(kernel, output, n, work, meter, |positions| {
            values.sort(positions, direction)
        });
    }
    let primary_value = snapshot(
        &plan.inputs[0],
        inputs.get(0).ok_or(ResidentKernelError::InvalidInput)?,
    )?;
    if plan.inputs.len() == 2 {
        let by = snapshot(
            &plan.inputs[1],
            inputs.get(1).ok_or(ResidentKernelError::InvalidInput)?,
        )?;
        let (
            ValueData::Table(_),
            ValueData::Matrix(criteria),
            SchemaBody::Table {
                columns,
                rows: mech_core::CardinalitySpec::Exact(rows),
            },
        ) = (primary_value.data(), by.data(), &plan.inputs[0].body)
        else {
            return Err(ResidentKernelError::InvalidInput);
        };
        let n = primary_value
            .shape()
            .resolve_dimension(rows)
            .map_err(|_| ResidentKernelError::InvalidShape)?;
        let k = budget::checked_u64(criteria.elements().len())?;
        let mut meter = ResidentBudgetMeter::default();
        // Resolving column keys and measuring string widths precedes the sort.
        let name_bytes = columns
            .iter()
            .try_fold(0u64, |total, field| {
                total.checked_add(field.name.len() as u64 + 1)
            })
            .ok_or(ResidentKernelError::InvalidShape)?;
        let setup = n
            .checked_add(name_bytes)
            .and_then(|v| v.checked_add(1))
            .and_then(|v| v.checked_mul(k))
            .ok_or(ResidentKernelError::InvalidShape)?;
        meter.charge_compute_work(setup)?;
        meter.charge_comparison_work(setup)?;
        meter.charge_temporary_bytes(
            k.checked_mul(core::mem::size_of::<(
                mech_core::snapshot::SequenceView,
                primitive::Direction,
            )>() as u64)
                .ok_or(ResidentKernelError::InvalidShape)?,
        )?;
        PreparedKernel::new((), meter.estimate())
            .admit()?
            .into_plan();
        let keys = primitive::table::Columns::new(primary_value, by, &plan.inputs[0].body)
            .map_err(|error| ResidentKernelError::ProviderStatus {
                operation: primitive::TABLE_NAME.into(),
                status: error.display_message().into(),
                code: 1,
            })?;
        let work = keys.work().map_err(|_| ResidentKernelError::InvalidShape)?;
        return finish_sort(kernel, output, keys.len(), work, meter, |positions| {
            keys.sort(positions)
        });
    }
    let primary =
        primitive::canonical_u64s(primary_value).map_err(|_| ResidentKernelError::InvalidInput)?;
    let (rows, columns) = geometry(&plan.inputs[0].body, primary_value.shape())?;
    if rows.checked_mul(columns) != Some(primary.len()) {
        return Err(ResidentKernelError::InvalidShape);
    }
    let secondary = strings(
        &plan.inputs[2],
        inputs.get(2).ok_or(ResidentKernelError::InvalidInput)?,
    )?;
    if primary.len() != secondary.len() {
        return Err(ResidentKernelError::InvalidShape);
    }
    let mut meter = ResidentBudgetMeter::default();
    // Prepay both constant-size direction checks before reading their bytes.
    meter.charge_compute_work(16)?;
    meter.charge_comparison_work(8)?;
    let primary_order = direction(
        &plan.inputs[1],
        inputs.get(1).ok_or(ResidentKernelError::InvalidInput)?,
    )?;
    let secondary_order = direction(
        &plan.inputs[3],
        inputs.get(3).ok_or(ResidentKernelError::InvalidInput)?,
    )?;
    let n = primary.len();
    // This first admission precedes even the String-length metadata pass.
    meter.charge_compute_work(budget::checked_u64(n)?)?;
    let maximum = (0..n).map(|i| secondary.get(i).len()).max().unwrap_or(0);
    let work =
        primitive::sorting_work(n, maximum).map_err(|_| ResidentKernelError::InvalidShape)?;
    finish_sort(kernel, output, n, work, meter, |order| {
        primitive::sort_indices(
            order,
            primary,
            primary_order,
            |i| secondary.get(i),
            secondary_order,
        )
    })
}

fn finish_sort(
    kernel: &BoundResidentKernel,
    output: ResidentValueMut<'_>,
    n: usize,
    work: u64,
    mut meter: ResidentBudgetMeter,
    sort: impl FnOnce(&mut [u64]),
) -> Result<bool, ResidentKernelError> {
    let metadata = kernel
        .snapshot_output()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let schemas = kernel
        .shared_snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let schema = schemas
        .get(metadata.schema)
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let shape_work = schema
        .clone_allocation_bound_bytes()
        .and_then(|bytes| {
            (metadata.shape.parameter_values().len() as u64)
                .checked_mul(32)?
                .checked_add(bytes)
        })
        .and_then(|bytes| bytes.checked_add(512))
        .ok_or(ResidentKernelError::InvalidShape)?;
    meter.charge_compute_work(shape_work)?;
    meter.charge_temporary_bytes(shape_work)?;
    PreparedKernel::new((), meter.estimate())
        .admit()?
        .into_plan();
    let shape = mech_core::shape_for_resolved_extents(schema, &[1, budget::checked_u64(n)?])
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    let footprint =
        primitive::index_footprint(budget::checked_u64(n)?, shape.parameter_values().len())
            .map_err(|_| ResidentKernelError::InvalidShape)?;
    let equality = match &output {
        ResidentValueMut::Snapshot([Some(previous)]) => {
            let prior = budget::published_canonical_footprint(&mut meter, previous, schemas)?;
            budget::projected_language_equality_work(
                schemas,
                previous,
                prior,
                metadata.schema,
                shape.parameter_values().len(),
                footprint,
            )?
        }
        ResidentValueMut::Snapshot([None]) => 0,
        ResidentValueMut::Index(values) if values.len() == n => budget::checked_u64(n)?,
        _ => return Err(ResidentKernelError::InvalidOutput),
    };
    let buffer_bytes = n
        .checked_mul(core::mem::size_of::<u64>())
        .ok_or(ResidentKernelError::InvalidShape)?;
    let measured = meter.estimate();
    let finalization_work = budget::checked_u64(n)?
        .checked_mul(8)
        .and_then(|value| value.checked_add(1))
        .ok_or(ResidentKernelError::InvalidShape)?;
    PreparedKernel::new((), budget::resident_cost! {
        compute_work: measured.compute_work().checked_add(work)
            .and_then(|value| value.checked_add(finalization_work)).and_then(|value| value.checked_add(equality)).ok_or(ResidentKernelError::InvalidShape)?,
        comparison_work: measured.comparison_work().checked_add(work).and_then(|value| value.checked_add(equality)).ok_or(ResidentKernelError::InvalidShape)?,
        output_elements: n, output_bytes: footprint.retained_bytes,
        temporary_bytes: measured.temporary_bytes().checked_add(buffer_bytes as u64).and_then(|value| value.checked_add(footprint.retained_bytes.checked_mul(2)?)).ok_or(ResidentKernelError::InvalidShape)?,
        retained_nodes: footprint.node_count.checked_add(2).ok_or(ResidentKernelError::InvalidShape)?,
        ..budget::KernelCostEstimate::default()
    }).admit()?.into_plan();
    let mut order = Vec::new();
    order
        .try_reserve_exact(n)
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    order.resize(n, 0);
    sort(&mut order);
    match output {
        ResidentValueMut::Snapshot([target]) => {
            let next = Value::from_index_matrix(
                metadata.schema,
                shape,
                order.into_boxed_slice(),
                Arc::clone(schemas),
            )
            .map_err(|_| ResidentKernelError::InvalidOutput)?;
            let changed = target
                .as_ref()
                .map(|old| old.snapshot_eq(schemas, &next, schemas).map(|same| !same))
                .transpose()
                .map_err(|_| ResidentKernelError::InvalidOutput)?
                .unwrap_or(true);
            *target = Some(next);
            Ok(changed)
        }
        ResidentValueMut::Index(target) => {
            let changed = order.as_slice() != target;
            target.copy_from_slice(&order);
            Ok(changed)
        }
        _ => Err(ResidentKernelError::InvalidOutput),
    }
}
