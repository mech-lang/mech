use std::sync::Arc;

use mech_core::snapshot::{F64Bits, SequenceView, SnapshotValidationContext};
use mech_core::{
    AccessMode, AliasPolicy, BoundResidentKernel, ChangeDetectionPolicy, DeliveryMode,
    ExternalInteraction, FunctionCatalogBuilder, ImplementationMemoryClass, MResult,
    OutputConstruction, ResidentKernelBindError, ResidentKernelBindRequest, ResidentKernelError,
    ResidentKernelInputs, ResidentSnapshotOutput, ResidentValueKind, ResidentValueMut,
    ResidentValueRef, ResolvedOperationContract, ResolvedType, SchemaBody, ShapeRule,
    ValueDataDraft, ValueDraft, execute_conversion_draft, plan_explicit_cast,
};

#[derive(Default)]
struct DisplayByteCounter(usize);

impl core::fmt::Write for DisplayByteCounter {
    fn write_str(&mut self, value: &str) -> core::fmt::Result {
        self.0 = self.0.checked_add(value.len()).ok_or(core::fmt::Error)?;
        Ok(())
    }
}

fn displayed_bytes(value: impl core::fmt::Display) -> Result<usize, ResidentKernelError> {
    use core::fmt::Write;

    let mut counter = DisplayByteCounter::default();
    write!(&mut counter, "{value}").map_err(|_| ResidentKernelError::InvalidShape)?;
    Ok(counter.0)
}

fn projected_display_sequence<T: core::fmt::Display>(
    values: &[T],
) -> Result<usize, ResidentKernelError> {
    values.iter().try_fold(0usize, |bytes, value| {
        bytes
            .checked_add(displayed_bytes(value)?)
            .ok_or(ResidentKernelError::InvalidShape)
    })
}

pub(super) fn projected_snapshot_string_payload(
    value: &mech_core::Value,
) -> Result<usize, ResidentKernelError> {
    super::budget::projected_snapshot_string_payload(value)
}

fn projected_string_payload(input: ResidentValueRef<'_>) -> Result<usize, ResidentKernelError> {
    match input {
        ResidentValueRef::Bool(values) => values.iter().try_fold(0usize, |bytes, value| {
            let next = match *value {
                0 => 5,
                1 => 4,
                _ => return Err(ResidentKernelError::InvalidInput),
            };
            bytes
                .checked_add(next)
                .ok_or(ResidentKernelError::InvalidShape)
        }),
        ResidentValueRef::Index(values) => projected_display_sequence(values),
        ResidentValueRef::F64(values) => projected_display_sequence(values),
        ResidentValueRef::String(values) => values.iter().try_fold(0usize, |bytes, value| {
            bytes
                .checked_add(value.len())
                .ok_or(ResidentKernelError::InvalidShape)
        }),
        ResidentValueRef::Snapshot([Some(value)]) => projected_snapshot_string_payload(value),
        ResidentValueRef::Snapshot(_) => Err(ResidentKernelError::InvalidInput),
    }
}

fn target_is_string(schema: &SchemaBody) -> bool {
    match schema {
        SchemaBody::String => true,
        SchemaBody::Matrix { element, .. } => element.as_ref() == &SchemaBody::String,
        _ => false,
    }
}

pub(super) fn scalar_text_source(schema: &SchemaBody) -> bool {
    matches!(schema, SchemaBody::UnsignedInteger(_) | SchemaBody::SignedInteger(_)
        | SchemaBody::FloatingPoint(_) | SchemaBody::Index | SchemaBody::Bool)
}

fn logical_input_len(input: ResidentValueRef<'_>) -> Result<usize, ResidentKernelError> {
    match input {
        ResidentValueRef::Snapshot([Some(value)]) => Ok(match value.data() {
            mech_core::ValueData::Matrix(matrix) => matrix.elements().len(),
            _ => 1,
        }),
        ResidentValueRef::Snapshot(_) => Err(ResidentKernelError::InvalidInput),
        input => Ok(input.len()),
    }
}

fn resolve_live_matrix_conversion_shape(
    kernel: &BoundResidentKernel,
    input: ResidentValueRef<'_>,
    plan: &ResidentConversionPlan,
) -> Result<(mech_core::ShapeInstance, usize), ResidentKernelError> {
    let ResidentValueRef::Snapshot([Some(value)]) = input else {
        return Err(ResidentKernelError::InvalidInput);
    };
    let schemas = kernel
        .snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidInput)?;
    let source_schema = value
        .validate_against(schemas)
        .map_err(|_| ResidentKernelError::InvalidInput)?;
    if source_schema.body() != &plan.source {
        return Err(ResidentKernelError::InvalidInput);
    }
    let SchemaBody::Matrix { dimensions, .. } = source_schema.body() else {
        return Err(ResidentKernelError::InvalidInput);
    };
    let [rows, columns] = dimensions.as_ref() else {
        return Err(ResidentKernelError::InvalidShape);
    };
    let rows = value
        .shape()
        .resolve_dimension(rows)
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    let columns = value
        .shape()
        .resolve_dimension(columns)
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    let count = usize::try_from(
        rows.checked_mul(columns)
            .ok_or(ResidentKernelError::InvalidShape)?,
    )
    .map_err(|_| ResidentKernelError::InvalidShape)?;
    let mech_core::ValueData::Matrix(matrix) = value.data() else {
        return Err(ResidentKernelError::InvalidInput);
    };
    if matrix.elements().len() != count {
        return Err(ResidentKernelError::InvalidShape);
    }
    let metadata = kernel
        .snapshot_output()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let target_schema = schemas
        .get(metadata.schema)
        .ok_or(ResidentKernelError::InvalidOutput)?;
    if target_schema.body() != &plan.target {
        return Err(ResidentKernelError::InvalidOutput);
    }
    let shape = match target_schema.body() {
        SchemaBody::Matrix { .. } => {
            mech_core::shape_for_resolved_extents(target_schema, &[rows, columns])
        }
        SchemaBody::Option(payload) => {
            let SchemaBody::Matrix { element, .. } = payload.as_ref() else {
                return Err(ResidentKernelError::InvalidOutput);
            };
            let actual = SchemaBody::Option(Box::new(SchemaBody::Matrix {
                element: element.clone(),
                dimensions: vec![
                    mech_core::DimensionExpr::Constant(rows),
                    mech_core::DimensionExpr::Constant(columns),
                ]
                .into_boxed_slice(),
            }));
            mech_core::shape_for_schema_components(
                target_schema,
                &[(target_schema.body(), actual)],
                None,
            )
        }
        _ => return Err(ResidentKernelError::InvalidOutput),
    }
    .map_err(|_| ResidentKernelError::InvalidShape)?;
    Ok((shape, count))
}

fn preflight_snapshot_conversion(
    kernel: &BoundResidentKernel,
    input: ResidentValueRef<'_>,
    output: &ResidentValueMut<'_>,
    output_elements: usize,
    target_schema: &SchemaBody,
) -> Result<(), ResidentKernelError> {
    let ResidentValueRef::Snapshot([Some(value)]) = input else {
        return Err(ResidentKernelError::InvalidInput);
    };
    let ResidentValueMut::Snapshot(values) = output else {
        return Err(ResidentKernelError::InvalidOutput);
    };
    let schemas = kernel
        .snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidInput)?;
    let cost = snapshot_conversion_cost(
        value,
        values.first().and_then(Option::as_ref),
        schemas,
        output_elements,
        target_schema,
        super::budget::ResidentBudgetMeter::default(),
    )?;
    super::budget::PreparedKernel::new((), cost).admit()?.into_plan();
    Ok(())
}

/// Measure the same scalar-to-String preflight against the immutable source
/// layout and the widest U64 spelling. This is a cost proof, not execution.
#[cfg(feature = "native-artifact")]
pub(super) fn u64_text_cost(
    value: &mech_core::Value,
    schemas: &mech_core::SchemaTable,
) -> Result<super::budget::KernelCostEstimate, ResidentKernelError> {
    snapshot_conversion_cost(
        value,
        None,
        schemas,
        1,
        &SchemaBody::String,
        super::budget::ResidentBudgetMeter::for_closed_analysis(u64::MAX, u64::MAX),
    )
}

fn snapshot_conversion_cost(
    value: &mech_core::Value,
    current: Option<&mech_core::Value>,
    schemas: &mech_core::SchemaTable,
    output_elements: usize,
    target_schema: &SchemaBody,
    mut meter: super::budget::ResidentBudgetMeter,
) -> Result<super::budget::KernelCostEstimate, ResidentKernelError> {
    let mut input_footprint = match value.data() {
        mech_core::ValueData::Matrix(matrix)
            if !matches!(
                matrix.elements(),
                SequenceView::Values(_) | SequenceView::String(_)
            ) =>
        {
            value
                .retained_footprint(schemas)
                .map_err(|_| ResidentKernelError::InvalidInput)?
        }
        _ => super::budget::measure_canonical_value_footprint(&mut meter, value, schemas)?,
    };
    if let mech_core::ValueData::Matrix(matrix) = value.data()
        && let SequenceView::OptionalU64(words) = matrix.elements()
    {
        // The generic route can expand packed cells into ordinary Option
        // drafts. Fund the separate payload boxes before expansion.
        let lanes = super::budget::checked_u64(words.len())?;
        meter.charge_compute_work(lanes)?;
        let present = super::budget::checked_u64(words.iter().flatten().count())?;
        let boxed = super::budget::checked_cost_sum(&[lanes, present])?;
        let packed = super::budget::checked_cost_product(&[
            lanes,
            core::mem::size_of::<Option<u64>>() as u64,
        ])?;
        let expanded = super::budget::checked_cost_product(&[
            boxed,
            core::mem::size_of::<mech_core::ValueData>() as u64,
        ])?;
        input_footprint.retained_bytes = input_footprint
            .retained_bytes
            .checked_sub(packed)
            .and_then(|bytes| bytes.checked_add(expanded))
            .ok_or(ResidentKernelError::InvalidShape)?;
        input_footprint.node_count =
            super::budget::checked_cost_sum(&[input_footprint.node_count, boxed])?;
    }
    let current_footprint = current
        .map(|value| super::budget::measure_canonical_value_footprint(&mut meter, value, schemas))
        .transpose()?;
    let output_elements_u64 = super::budget::checked_u64(output_elements)?;
    let target_element = match target_schema {
        SchemaBody::Matrix { element, .. } => element.as_ref(),
        body => body,
    };
    let fixed_width = match target_element {
        SchemaBody::Bool
        | SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W8)
        | SchemaBody::SignedInteger(mech_core::IntegerWidth::W8) => Some(1),
        SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W16)
        | SchemaBody::SignedInteger(mech_core::IntegerWidth::W16) => Some(2),
        SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W32)
        | SchemaBody::SignedInteger(mech_core::IntegerWidth::W32)
        | SchemaBody::FloatingPoint(mech_core::FloatWidth::W32) => Some(4),
        SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64)
        | SchemaBody::SignedInteger(mech_core::IntegerWidth::W64)
        | SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
        | SchemaBody::Index
        | SchemaBody::Id => Some(8),
        SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W128)
        | SchemaBody::SignedInteger(mech_core::IntegerWidth::W128)
        | SchemaBody::Complex(mech_core::FloatWidth::W64)
        | SchemaBody::Rational64 => Some(16),
        SchemaBody::Complex(mech_core::FloatWidth::W32) => Some(8),
        _ => None,
    };
    let output_payload = if target_element == &SchemaBody::String {
        super::budget::checked_u64(projected_snapshot_string_payload(value)?)?
    } else if let Some(width) = fixed_width {
        output_elements_u64
            .checked_mul(width)
            .ok_or(ResidentKernelError::InvalidShape)?
    } else {
        input_footprint.retained_bytes
    };
    let draft_bytes = super::budget::checked_u64(
        output_elements
            .checked_mul(core::mem::size_of::<ValueDataDraft>())
            .and_then(|bytes| bytes.checked_mul(2))
            .ok_or(ResidentKernelError::InvalidShape)?,
    )?;
    let current_bytes = current_footprint.map_or(0, |footprint| footprint.retained_bytes);
    let current_nodes = current_footprint.map_or(0, |footprint| footprint.node_count);
    // Canonical fixed-width matrices retain one Value wrapper, one Matrix
    // body, and one packed sequence regardless of their population. String
    // sequences additionally retain one owned node per element.
    let candidate_nodes = if fixed_width.is_some() {
        3
    } else if target_element == &SchemaBody::String {
        output_elements_u64
            .checked_add(3)
            .ok_or(ResidentKernelError::InvalidShape)?
    } else {
        input_footprint.node_count
    };
    // Fixed-width canonical primitives compare and finalize once per logical
    // element. Their retained byte width is storage, not additional
    // comparison work. Variable-width payloads still charge every retained
    // byte because equality must inspect that population.
    let variable_width_payload = fixed_width.is_none();
    let publication_work = if current_footprint.is_some() {
        output_elements_u64
            .checked_add(if variable_width_payload {
                current_bytes
            } else {
                0
            })
            .and_then(|work| {
                work.checked_add(if variable_width_payload {
                    output_payload
                } else {
                    0
                })
            })
            .ok_or(ResidentKernelError::InvalidShape)?
    } else {
        0
    };
    let measured = meter.estimate();
    Ok(super::budget::resident_cost! {
        comparison_work: measured.comparison_work()
            .checked_add(publication_work)
            .ok_or(ResidentKernelError::InvalidShape)?,
        compute_work: measured.compute_work()
            .checked_add(output_elements_u64)
            .and_then(|work| work.checked_add(publication_work))
            .ok_or(ResidentKernelError::InvalidShape)?,
        output_elements,
        output_bytes: output_payload,
        temporary_bytes: input_footprint.retained_bytes
            .checked_add(draft_bytes)
            .and_then(|bytes| bytes.checked_add(output_payload))
            .and_then(|bytes| bytes.checked_add(current_bytes))
            .ok_or(ResidentKernelError::InvalidShape)?,
        cloned_bytes: input_footprint.retained_bytes,
        retained_nodes: input_footprint.node_count
            .checked_add(current_nodes)
            .and_then(|nodes| nodes.checked_add(candidate_nodes))
            .ok_or(ResidentKernelError::InvalidShape)?,
        ..super::budget::KernelCostEstimate::default()
    })
}

fn preflight_string_conversion(
    kernel: &BoundResidentKernel,
    input: ResidentValueRef<'_>,
    output: &ResidentValueMut<'_>,
    target_schema: &SchemaBody,
) -> Result<(), ResidentKernelError> {
    if !target_is_string(target_schema) {
        return Ok(());
    }
    let ResidentValueMut::String(current) = output else {
        return Err(ResidentKernelError::InvalidOutput);
    };
    let output_len = logical_input_len(input)?;
    if output_len != current.len() {
        return Err(ResidentKernelError::InvalidShape);
    }
    let output_len_u64 = super::budget::checked_u64(output_len)?;
    let mut meter = super::budget::ResidentBudgetMeter::default();
    let draft_container_bytes = super::budget::checked_u64(
        output_len
            .checked_mul(core::mem::size_of::<ValueDataDraft>())
            .ok_or(ResidentKernelError::InvalidShape)?,
    )?;
    let (source_temporary_bytes, source_cloned_bytes, source_nodes) = match input {
        ResidentValueRef::Snapshot([Some(value)]) => {
            let schemas = kernel
                .snapshot_schemas()
                .ok_or(ResidentKernelError::InvalidInput)?;
            let footprint =
                super::budget::measure_canonical_value_footprint(&mut meter, value, schemas)?;
            (
                footprint
                    .retained_bytes
                    .checked_add(draft_container_bytes)
                    .ok_or(ResidentKernelError::InvalidShape)?,
                footprint.retained_bytes,
                footprint
                    .node_count
                    .checked_add(output_len_u64)
                    .ok_or(ResidentKernelError::InvalidShape)?,
            )
        }
        ResidentValueRef::Snapshot(_) => return Err(ResidentKernelError::InvalidInput),
        ResidentValueRef::String(values) => {
            let payload = values.iter().try_fold(0u64, |bytes, value| {
                bytes
                    .checked_add(super::budget::checked_u64(value.len())?)
                    .ok_or(ResidentKernelError::InvalidShape)
            })?;
            (
                payload
                    .checked_add(draft_container_bytes)
                    .ok_or(ResidentKernelError::InvalidShape)?,
                payload,
                super::budget::checked_u64(
                    output_len
                        .checked_add(1)
                        .ok_or(ResidentKernelError::InvalidShape)?,
                )?,
            )
        }
        input => (
            draft_container_bytes,
            0,
            super::budget::checked_u64(input.len())?,
        ),
    };
    let output_payload = super::budget::checked_u64(projected_string_payload(input)?)?;
    let current_payload = current.iter().try_fold(0u64, |bytes, value| {
        bytes
            .checked_add(super::budget::checked_u64(value.len())?)
            .ok_or(ResidentKernelError::InvalidShape)
    })?;
    // Comparing every current and converted String cannot inspect more than
    // both complete payloads. Use that deterministic fail-closed bound before
    // conversion formatting allocates its first String.
    let publication_work = current_payload
        .checked_add(output_payload)
        .ok_or(ResidentKernelError::InvalidShape)?;
    let output_containers = super::budget::checked_u64(
        current
            .len()
            .checked_mul(core::mem::size_of::<String>())
            .ok_or(ResidentKernelError::InvalidShape)?,
    )?;
    let output_bytes = output_containers
        .checked_add(output_payload)
        .ok_or(ResidentKernelError::InvalidShape)?;
    let output_nodes = super::budget::checked_u64(
        output_len
            .checked_add(1)
            .ok_or(ResidentKernelError::InvalidShape)?,
    )?;
    let measured = meter.estimate();
    super::budget::PreparedMutationPlan::new(
        (),
        super::budget::PublishedOutputFootprint {
            elements: output_len_u64,
            retained_bytes: output_bytes,
            retained_nodes: output_nodes,
        },
        super::budget::MutationRetainedNodeFootprint {
            current_persistent: output_nodes
                .checked_add(source_nodes)
                .ok_or(ResidentKernelError::InvalidShape)?,
            normalized_plan: 0,
            temporary_draft: source_nodes
                .checked_add(
                    output_nodes
                        .checked_mul(2)
                        .ok_or(ResidentKernelError::InvalidShape)?,
                )
                .ok_or(ResidentKernelError::InvalidShape)?,
        },
        super::budget::resident_cost! {
            comparison_work: measured
                .comparison_work()
                .checked_add(publication_work)
                .ok_or(ResidentKernelError::InvalidShape)?,
            compute_work: measured
                .compute_work()
                .checked_add(publication_work)
                .and_then(|work| work.checked_add(output_len_u64))
                .ok_or(ResidentKernelError::InvalidShape)?,
            temporary_bytes: source_temporary_bytes
                .checked_add(draft_container_bytes)
                .and_then(|bytes| bytes.checked_add(output_payload))
                .and_then(|bytes| bytes.checked_add(output_containers))
                .and_then(|bytes| bytes.checked_add(output_payload))
                .ok_or(ResidentKernelError::InvalidShape)?,
            cloned_bytes: source_cloned_bytes
                .checked_add(output_payload)
                .ok_or(ResidentKernelError::InvalidShape)?,
            ..super::budget::KernelCostEstimate::default()
        },
    )?
    .admit()?
    .into_plan();
    Ok(())
}

pub(crate) fn install(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    super::set_conversion::install(builder)?;
    #[cfg(any(
        feature = "pure_text",
        feature = "map_ops",
        feature = "sequence_buffers"
    ))]
    super::native_collection_semantics::register_conversion(builder)?;
    #[cfg(not(any(
        feature = "pure_text",
        feature = "map_ops",
        feature = "sequence_buffers"
    )))]
    builder.insert_resident_factory(
        ["convert"],
        "kind",
        ImplementationMemoryClass::CanonicalFinalize,
        bind_kind_conversion,
    )?;
    builder.insert_resident_factory(
        ["option"],
        "some",
        ImplementationMemoryClass::CanonicalFinalize,
        bind_present_option,
    )
}

#[derive(Clone, Debug)]
struct ResidentConversionPlan {
    source: SchemaBody,
    source_layout: mech_core::ResidentShape,
    target: SchemaBody,
    target_layout: mech_core::ResidentShape,
    conversion: mech_core::ConversionPlan,
    wrap_present: bool,
    dynamic_payload: Option<(mech_core::SchemaId, Box<[u64]>)>,
    resolve_live_matrix_shape: bool,
    row_set_shape: Option<mech_core::ShapeInstance>,
}

// This decision inspects the actual selected immutable conversion plan, after
// its core planner has succeeded. Names, public tags and caller-supplied
// parameters cannot request this private semantic certificate.
fn native_scalar_cast(
    plan: &ResidentConversionPlan,
) -> Option<super::native_semantics::NativeScalarOp> {
    use super::native_semantics::NativeScalarOp as Op;
    use mech_core::{BuiltinScalarKind as K, ConversionMode, ConversionStep, ScalarConversion};
    if plan.wrap_present || plan.dynamic_payload.is_some() || plan.resolve_live_matrix_shape {
        return None;
    }
    let ConversionStep::Scalar(ScalarConversion::Builtin {
        source,
        target,
        mode: ConversionMode::Explicit,
    }) = &plan.conversion.step
    else {
        return None;
    };
    Some(match (source, target) {
        (K::U8, K::U16) => Op::U8ToU16,
        (K::U8, K::U32) => Op::U8ToU32,
        (K::U8, K::U64) => Op::U8ToU64,
        (K::U16, K::U8) => Op::U16ToU8,
        (K::U16, K::U32) => Op::U16ToU32,
        (K::U16, K::U64) => Op::U16ToU64,
        (K::U32, K::U8) => Op::U32ToU8,
        (K::U32, K::U16) => Op::U32ToU16,
        (K::U32, K::U64) => Op::U32ToU64,
        (K::U64, K::U8) => Op::U64ToU8,
        (K::U64, K::U16) => Op::U64ToU16,
        (K::U64, K::U32) => Op::U64ToU32,
        (K::U64, K::I64) => Op::U64ToI64,
        (K::I64, K::U64) => Op::I64ToU64,
        (K::U64, K::F64) => Op::U64ToF64,
        (K::I64, K::F64) => Op::I64ToF64,
        (K::F64, K::U64) => Op::F64ToU64,
        (K::F64, K::I64) => Op::F64ToI64,
        (K::Bool, K::F64) => Op::BoolToF64,
        _ => return None,
    })
}

pub(super) fn bind_kind_conversion(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_conversion(request, false)
}

fn bind_present_option(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_conversion(request, true)
}

fn bind_conversion(
    request: &ResidentKernelBindRequest<'_>,
    wrap_present: bool,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    let ResolvedOperationContract::Declared(contract) = request.contract else {
        return Err(ResidentKernelBindError::UnsupportedContract);
    };
    let [input] = request.inputs else {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    };
    let [input_contract] = contract.inputs.as_ref() else {
        return Err(ResidentKernelBindError::UnsupportedContract);
    };
    let [output_contract] = contract.outputs.as_ref() else {
        return Err(ResidentKernelBindError::UnsupportedContract);
    };
    if contract.interaction != ExternalInteraction::Pure
        || input_contract.schema != input.schema_id
        || input_contract.access != AccessMode::Read
        || input_contract.delivery != DeliveryMode::Signal
        || output_contract.schema != request.output.schema_id
        || output_contract.access != AccessMode::Write
        || output_contract.delivery != DeliveryMode::Signal
        || output_contract.construction
            != (OutputConstruction::FullWrite {
                shape: if wrap_present {
                    ShapeRule::Declared
                } else {
                    ShapeRule::SameAsInput { input: 0 }
                },
            })
        || output_contract.alias != AliasPolicy::NoAlias
        || output_contract.change_detection != ChangeDetectionPolicy::KernelReported
    {
        return Err(ResidentKernelBindError::UnsupportedContract);
    }
    let source_schema = request
        .schemas
        .get(input.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    let target_schema = request
        .schemas
        .get(request.output.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    let target_is_matrix = match target_schema.body() {
        SchemaBody::Matrix { dimensions, .. } => dimensions.len() == 2,
        SchemaBody::Option(payload) if wrap_present => {
            matches!(payload.as_ref(), SchemaBody::Matrix { dimensions, .. } if dimensions.len() == 2)
        }
        _ => false,
    };
    // A fixed dense argument can bind a free axis in a dense call frame
    // or a selected snapshot. The frame must already have the exact
    // geometry. A snapshot instead records it in its output metadata.
    let dense_frame = request.output.kind == input.kind && request.output.shape == input.shape;
    let snapshot_result = request.output.kind == ResidentValueKind::Snapshot
        && request.output.shape == mech_core::ResidentShape::SCALAR;
    let dense_shape = if !wrap_present
        && input.kind != ResidentValueKind::Snapshot
        && (dense_frame || snapshot_result)
        && source_schema.dimension_parameters().is_empty()
        && matches!(source_schema.body(), SchemaBody::Matrix { dimensions, .. } if dimensions.len() == 2)
        && layout_matches_schema(input.kind, source_schema.body())
        && target_is_matrix
        && !target_schema.dimension_parameters().is_empty()
    {
        let axes = [u64::from(input.shape.rows), u64::from(input.shape.columns)];
        let shape = mech_core::shape_for_resolved_extents(target_schema, &axes)
            .map_err(|_| ResidentKernelBindError::UnsupportedLayout)?;
        let closed = target_schema
            .closed_body(&shape)
            .map_err(|_| ResidentKernelBindError::UnsupportedLayout)?;
        if &closed != source_schema.body()
            || (dense_frame && shape != request.output.shape_instance)
        {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        }
        Some(shape)
    } else {
        None
    };
    let resolve_live_matrix_shape = input.kind == ResidentValueKind::Snapshot
        && request.output.kind == ResidentValueKind::Snapshot
        && input.shape == mech_core::ResidentShape::SCALAR
        && request.output.shape == mech_core::ResidentShape::SCALAR
        && matches!(source_schema.body(), SchemaBody::Matrix { dimensions, .. } if dimensions.len() == 2)
        && target_is_matrix;
    let parse_snapshot_string = !wrap_present
        && input.kind == ResidentValueKind::Snapshot
        && input.shape == mech_core::ResidentShape::SCALAR
        && source_schema.body() == &SchemaBody::String
        && matches!(target_schema.body(), SchemaBody::Option(inner)
            if mech_core::TextNumberKind::from_schema(inner).is_some())
        && request.output.kind == ResidentValueKind::Snapshot
        && request.output.shape == mech_core::ResidentShape::SCALAR;
    let format_snapshot_scalar = !wrap_present
        && input.kind == ResidentValueKind::Snapshot
        && request.output.kind == ResidentValueKind::Snapshot
        && input.shape == mech_core::ResidentShape::SCALAR
        && request.output.shape == mech_core::ResidentShape::SCALAR
        && scalar_text_source(source_schema.body())
        && target_schema.body() == &SchemaBody::String;
    if dense_shape.is_none()
        && !resolve_live_matrix_shape
        && !parse_snapshot_string
        && !format_snapshot_scalar
        && (!layout_matches_schema(input.kind, source_schema.body())
            || !layout_matches_schema(request.output.kind, target_schema.body()))
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let source = ResolvedType::from_schema(source_schema, &input.shape_instance)
        .map_err(|_| ResidentKernelBindError::UnsupportedLayout)?;
    let mut target = ResolvedType::from_schema(target_schema, &request.output.shape_instance)
        .map_err(|_| ResidentKernelBindError::UnsupportedLayout)?;
    if wrap_present {
        let mech_core::KindExpr::Option(payload) = target.kind() else {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        };
        target = ResolvedType::new(
            *payload.clone(),
            target.dimension_parameters().to_vec().into_boxed_slice(),
        )
        .map_err(|_| ResidentKernelBindError::UnsupportedLayout)?;
    }
    // Constructing a Dynamic option boxes the original typed snapshot. It does
    // not cast to or from Dynamic, which is outside Type System v1 conversions.
    let dynamic_payload = (wrap_present && matches!(target_schema.body(), SchemaBody::Option(payload) if payload.as_ref() == &SchemaBody::Dynamic)
        && source_schema.body() != &SchemaBody::Dynamic)
        .then(|| (input.schema_id, input.shape_instance.parameter_values().to_vec().into_boxed_slice()));
    // The source carries a fixed row width, even when the set is empty.
    // Bind that width to the target's free dimension before asking the
    // conversion planner for an identity. The declared lower bound (zero)
    // is only an activation placeholder, not the width of the incoming keys.
    let row_set_shape = if !wrap_present && crate::artifact::widens_row_set(source_schema, target_schema) {
        Some(mech_core::shape_for_schema_components(
            target_schema,
            &[(target_schema.body(), source_schema.body().clone())],
            None,
        ).map_err(|_| ResidentKernelBindError::UnsupportedLayout)?)
    } else {
        None
    };
    // The declared lower bounds of a snapshot are not its runtime shape.
    // An already converted payload only needs boxing. Before data access,
    // resolve_live_matrix_conversion_shape checks every actual axis against
    // the receiving option, including fixed constraints.
    let shaped_payload = wrap_present
        && resolve_live_matrix_shape
        && !source_schema.dimension_parameters().is_empty()
        && matches!((source_schema.body(), target_schema.body()),
            (SchemaBody::Matrix { element: a, .. }, SchemaBody::Option(payload))
                if matches!(payload.as_ref(), SchemaBody::Matrix { element: b, .. } if a == b));
    let conversion_target = if dense_shape.is_some()
        || dynamic_payload.is_some()
        || row_set_shape.is_some()
        || shaped_payload
    {
        &source
    } else {
        &target
    };
    let conversion = plan_explicit_cast(&source, conversion_target)
        .or_else(|error| {
            // A selected matrix can reify a computed extent as a fresh free
            // axis. Its source and destination axes then have different symbolic
            // expressions but the same checked current geometry and element kind.
            if wrap_present || !resolve_live_matrix_shape {
                return Err(error);
            }
            let Ok(source_body) = source_schema.closed_body(&input.shape_instance) else {
                return Err(error);
            };
            // Control-local layouts are seeded independently. Reified free
            // axes may start at zero while a computed source axis starts at
            // a positive constant. Bind against the source's current extents;
            // execution still validates each live shape before publication.
            let SchemaBody::Matrix { dimensions, .. } = source_schema.body() else {
                return Err(error);
            };
            let extents = dimensions
                .iter()
                .map(|axis| input.shape_instance.resolve_dimension(axis))
                .collect::<Result<Vec<_>, _>>();
            let Ok(extents) = extents else {
                return Err(error);
            };
            let Ok(target_shape) = mech_core::shape_for_resolved_extents(target_schema, &extents)
            else {
                return Err(error);
            };
            let Ok(target_body) = target_schema.closed_body(&target_shape) else {
                return Err(error);
            };
            if source_body != target_body {
                return Err(error);
            }
            let Ok(closed) = ResolvedType::from_schema_body(&source_body, &[]) else {
                return Err(error);
            };
            plan_explicit_cast(&closed, &closed)
        })
        .map_err(|_| ResidentKernelBindError::UnsupportedLayout)?;
    // Shape-changing collection conversion has its own admitted factory and
    // Declared-shape contract. Never run its sort under matrix-copy admission.
    fn changes_collection(step: &mech_core::ConversionStep) -> bool {
        match step {
            mech_core::ConversionStep::MatrixToSet(_) | mech_core::ConversionStep::MatrixToMap { .. } => true,
            mech_core::ConversionStep::MatrixElements(inner)
            | mech_core::ConversionStep::OptionPayload(inner)
            | mech_core::ConversionStep::OptionPresent(inner) => changes_collection(&inner.step),
            _ => false,
        }
    }
    if changes_collection(&conversion.step) {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let plan = ResidentConversionPlan {
        source: source_schema.body().clone(),
        source_layout: input.shape,
        target: target_schema.body().clone(),
        target_layout: request.output.shape,
        conversion,
        wrap_present,
        dynamic_payload,
        resolve_live_matrix_shape,
        row_set_shape,
    };
    let native_cast = native_scalar_cast(&plan);
    let kernel = BoundResidentKernel::new(execute_kind_conversion, Box::new([]))
        .with_retained_state(Arc::new(plan))
        .with_snapshot_output(ResidentSnapshotOutput {
            schema: request.output.schema_id,
            schema_key: request.output.schema_key,
            shape: dense_shape.unwrap_or_else(|| request.output.shape_instance.clone()),
            exact_cardinality: None,
            maximum_cardinality: None,
        })
        .with_snapshot_schemas(request.schemas.clone());
    // Attach last: subsequent semantic builder mutations must clear the proof.
    Ok(match native_cast {
        Some(op) => super::native_semantics::certify(request, kernel, op),
        None => kernel,
    })
}

fn layout_matches_schema(kind: ResidentValueKind, schema: &SchemaBody) -> bool {
    let scalar = match schema {
        SchemaBody::Matrix { element, .. } => element.as_ref(),
        schema => schema,
    };
    match scalar {
        SchemaBody::Bool => kind == ResidentValueKind::Bool,
        SchemaBody::Index => kind == ResidentValueKind::Index,
        SchemaBody::FloatingPoint(mech_core::FloatWidth::W64) => kind == ResidentValueKind::F64,
        SchemaBody::String => kind == ResidentValueKind::String,
        _ => kind == ResidentValueKind::Snapshot,
    }
}

fn resident_input_draft(
    input: ResidentValueRef<'_>,
    schema: &SchemaBody,
) -> Result<ValueDataDraft, ResidentKernelError> {
    if let ResidentValueRef::Snapshot([Some(value)]) = input {
        return value
            .canonical_data_draft()
            .map_err(|_| ResidentKernelError::InvalidInput);
    }
    let values: Vec<ValueDataDraft> = match input {
        ResidentValueRef::Bool(values) => values
            .iter()
            .map(|value| ValueDataDraft::Bool(*value != 0))
            .collect(),
        ResidentValueRef::Index(values) => {
            values.iter().copied().map(ValueDataDraft::Index).collect()
        }
        ResidentValueRef::F64(values) => values
            .iter()
            .copied()
            .map(|value| ValueDataDraft::F64(F64Bits::from_f64(value)))
            .collect(),
        ResidentValueRef::String(values) => {
            values.iter().cloned().map(ValueDataDraft::String).collect()
        }
        ResidentValueRef::Snapshot(_) => return Err(ResidentKernelError::InvalidInput),
    };
    match schema {
        SchemaBody::Matrix { .. } => Ok(ValueDataDraft::Matrix(values.into_boxed_slice())),
        _ => {
            let [value] = values
                .try_into()
                .map_err(|_| ResidentKernelError::InvalidShape)?;
            Ok(value)
        }
    }
}

fn converted_elements(
    draft: ValueDataDraft,
    schema: &SchemaBody,
) -> Result<Vec<ValueDataDraft>, ResidentKernelError> {
    match (schema, draft) {
        (SchemaBody::Matrix { .. }, ValueDataDraft::Matrix(elements)) => Ok(elements.into_vec()),
        (SchemaBody::Matrix { .. }, _) => Err(ResidentKernelError::InvalidShape),
        (_, value) => Ok(vec![value]),
    }
}

fn boxed_conversion_cost(
    kernel: &BoundResidentKernel,
    input: ResidentValueRef<'_>,
    output: &ResidentValueMut<'_>,
) -> Result<super::budget::KernelCostEstimate, ResidentKernelError> {
    use super::budget::{
        KernelCostEstimate, ResidentBudgetMeter, checked_cost_product, checked_cost_sum,
        checked_u64,
    };
    let schemas = kernel
        .snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidInput)?;
    let mut meter = ResidentBudgetMeter::default();
    let planned = kernel.retained_state::<ResidentConversionPlan>();
    let expected = planned
        .map_or(Some(1), |plan| plan.source_layout.len())
        .ok_or(ResidentKernelError::InvalidShape)?;
    if input.len() != expected {
        return Err(ResidentKernelError::InvalidInput);
    }
    let length = checked_u64(input.len())?;
    let (bytes, nodes, work) = match input {
        ResidentValueRef::Snapshot([Some(value)]) => {
            let cost = super::budget::charge_canonical_value_footprint(&mut meter, value, schemas)?;
            (
                cost.retained_bytes,
                cost.node_count,
                cost.encoded_bytes.max(cost.node_count),
            )
        }
        ResidentValueRef::F64(_) | ResidentValueRef::Index(_) => {
            (checked_cost_product(&[8, length])?, length, length)
        }
        ResidentValueRef::Bool(values) if values.iter().all(|value| *value <= 1) => {
            (length, length, length)
        }
        ResidentValueRef::String(values) => {
            let payload = values.iter().try_fold(0_u64, |total, value| {
                checked_cost_sum(&[total, checked_u64(value.len())?])
            })?;
            (
                checked_cost_sum(&[
                    payload,
                    checked_cost_product(&[length, checked_u64(core::mem::size_of::<String>())?])?,
                ])?,
                length,
                payload,
            )
        }
        _ => return Err(ResidentKernelError::InvalidInput),
    };
    let matrix_drafts =
        if planned.is_some_and(|plan| matches!(plan.source, SchemaBody::Matrix { .. })) {
            checked_cost_product(&[
                checked_u64(logical_input_len(input)?)?,
                checked_u64(core::mem::size_of::<ValueDataDraft>())?,
            ])?
        } else {
            0
        };
    if let ResidentValueMut::Snapshot([Some(previous)]) = output {
        super::budget::charge_canonical_value_footprint(&mut meter, previous, schemas)?;
    }
    let payload_axes = planned
        .and_then(|plan| plan.dynamic_payload.as_ref())
        .map_or(0, |(_, shape)| shape.len());
    let output_axes = kernel
        .snapshot_output()
        .map_or(0, |output| output.shape.parameter_values().len());
    let shape_bytes = checked_cost_product(&[
        checked_cost_sum(&[checked_u64(payload_axes)?, checked_u64(output_axes)?])?,
        8,
    ])?;
    // Count logical elements even when a canonical matrix packs an entire
    // primitive sequence into one retained node.
    let wrappers = planned.map_or(Ok(1), |plan| {
        let nested = match input {
            ResidentValueRef::Snapshot([Some(value)]) => {
                snapshot_presence_count(&plan.conversion.step, value.data())?
            }
            _ if matches!(plan.source, SchemaBody::Matrix { .. }) => {
                matrix_presence_count(&plan.conversion.step, length)?
            }
            _ => conversion_presence_depth(&plan.conversion.step),
        };
        checked_cost_sum(&[u64::from(plan.wrap_present), nested])
    })?;
    let wrapper_bytes = checked_cost_product(&[
        wrappers,
        checked_cost_sum(&[
            checked_u64(core::mem::size_of::<mech_core::ValueData>())?,
            checked_u64(core::mem::size_of::<mech_core::ValueData>())?,
        ])?,
    ])?;
    let output_elements =
        if planned.is_some_and(|plan| matches!(plan.target, SchemaBody::Matrix { .. })) {
            checked_u64(logical_input_len(input)?)?
        } else {
            1
        };
    let output_bytes = checked_cost_sum(&[
        bytes,
        wrapper_bytes,
        shape_bytes,
        matrix_drafts,
        checked_u64(core::mem::size_of::<ValueDataDraft>())?,
        checked_u64(core::mem::size_of::<ValueDraft>())?,
        checked_u64(core::mem::size_of::<mech_core::Value>())?,
    ])?;
    let measured = meter.estimate();
    Ok(super::budget::resident_cost! {
        comparison_work: checked_cost_sum(&[measured.comparison_work(), work, wrappers, 4])?,
        compute_work: checked_cost_sum(&[measured.compute_work(), work, wrappers, 4])?,
        output_elements, output_bytes,
        temporary_bytes: checked_cost_sum(&[measured.temporary_bytes(), checked_cost_product(&[output_bytes, 3])?])?, cloned_bytes: checked_cost_product(&[bytes, 2])?,
        retained_nodes: checked_cost_sum(&[measured.retained_nodes(), checked_cost_product(&[nodes, 2])?, checked_cost_product(&[wrappers, 4])?, 8])?,
        ..KernelCostEstimate::default()
    })
}

fn preflight_boxed_conversion(
    kernel: &BoundResidentKernel,
    input: ResidentValueRef<'_>,
    output: &ResidentValueMut<'_>,
) -> Result<(), ResidentKernelError> {
    super::budget::PreparedKernel::new((), boxed_conversion_cost(kernel, input, output)?)
        .admit()?
        .into_plan();
    Ok(())
}

fn conversion_presence_depth(step: &mech_core::ConversionStep) -> u64 {
    use mech_core::ConversionStep;
    match step {
        ConversionStep::OptionPresent(inner) => 1 + conversion_presence_depth(&inner.step),
        ConversionStep::ParseOptionalNumber(_) => 1,
        ConversionStep::MatrixElements(inner)
        | ConversionStep::MatrixToSet(inner)
        | ConversionStep::OptionPayload(inner) => conversion_presence_depth(&inner.step),
        ConversionStep::MatrixToMap { key, value } =>
            conversion_presence_depth(&key.step).max(conversion_presence_depth(&value.step)),
        ConversionStep::Identity | ConversionStep::Scalar(_) => 0,
    }
}

fn matrix_presence_count(
    step: &mech_core::ConversionStep,
    length: u64,
) -> Result<u64, ResidentKernelError> {
    use super::budget::{checked_cost_product, checked_cost_sum};
    use mech_core::ConversionStep;
    match step {
        ConversionStep::MatrixElements(inner) => {
            checked_cost_product(&[length, conversion_presence_depth(&inner.step)])
        }
        ConversionStep::OptionPresent(inner) => {
            checked_cost_sum(&[1, matrix_presence_count(&inner.step, length)?])
        }
        ConversionStep::Identity => Ok(0),
        _ => Err(ResidentKernelError::InvalidInput),
    }
}

fn snapshot_presence_count(
    step: &mech_core::ConversionStep,
    source: &mech_core::ValueData,
) -> Result<u64, ResidentKernelError> {
    use super::budget::{checked_cost_product, checked_cost_sum, checked_u64};
    use mech_core::{ConversionStep, ValueData};
    match step {
        ConversionStep::ParseOptionalNumber(_) => Ok(1),
        ConversionStep::OptionPresent(inner) => {
            checked_cost_sum(&[1, snapshot_presence_count(&inner.step, source)?])
        }
        ConversionStep::OptionPayload(inner) => match source {
            ValueData::Option(Some(value)) => snapshot_presence_count(&inner.step, value),
            ValueData::Option(None) => Ok(0),
            _ => Err(ResidentKernelError::InvalidInput),
        },
        ConversionStep::MatrixElements(inner) | ConversionStep::MatrixToSet(inner) => {
            match source {
                ValueData::Matrix(matrix) => match matrix.elements() {
                    SequenceView::Values(values) => values.iter().try_fold(0, |count, value| {
                        checked_cost_sum(&[count, snapshot_presence_count(&inner.step, value)?])
                    }),
                    SequenceView::OptionalU64(values) => {
                        use ConversionStep::{OptionPayload, OptionPresent, ParseOptionalNumber};
                        let mut step = &inner.step;
                        let mut depth = 0u64;
                        while let OptionPresent(nested) = step {
                            depth = checked_cost_sum(&[depth, 1])?;
                            step = &nested.step;
                        }
                        let count = checked_cost_product(&[checked_u64(values.len())?, depth])?;
                        match step {
                            OptionPayload(payload) => checked_cost_sum(&[
                                count,
                                checked_cost_product(&[
                                    checked_u64(values.iter().flatten().count())?,
                                    conversion_presence_depth(&payload.step),
                                ])?,
                            ]),
                            ParseOptionalNumber(_) => {
                                checked_cost_sum(&[count, checked_u64(values.len())?])
                            }
                            _ => Ok(count),
                        }
                    }
                    values => checked_cost_product(&[
                        checked_u64(values.len())?,
                        conversion_presence_depth(&inner.step),
                    ]),
                },
                _ => Err(ResidentKernelError::InvalidInput),
            }
        }
        ConversionStep::MatrixToMap { .. } => Err(ResidentKernelError::InvalidInput),
        ConversionStep::Identity | ConversionStep::Scalar(_) => Ok(0),
    }
}

pub(super) fn optional_u64_matrix_footprint(
    elements: u64,
    shape_parameters: usize,
) -> Result<mech_core::snapshot::ValueFootprint, ResidentKernelError> {
    let output_bytes = super::budget::checked_cost_product(&[
        elements,
        core::mem::size_of::<Option<u64>>() as u64,
    ])?;
    super::budget::projected_canonical_value_footprint(
        mech_core::snapshot::ValueFootprint {
            encoded_bytes: 0,
            retained_bytes: output_bytes
                .checked_add(core::mem::size_of::<mech_core::ValueData>() as u64)
                .ok_or(ResidentKernelError::InvalidShape)?,
            node_count: 2,
        },
        shape_parameters,
    )
}

fn parse_string_matrix(
    kernel: &BoundResidentKernel,
    strings: &[Box<str>],
    shape: &mech_core::ShapeInstance,
    target: &mut Option<mech_core::Value>,
) -> Result<bool, ResidentKernelError> {
    use super::budget::{ResidentBudgetMeter, checked_cost_sum, checked_u64};
    let schemas = kernel
        .shared_snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidInput)?;
    let metadata = kernel
        .snapshot_output()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let elements = checked_u64(strings.len())?;
    super::budget::check_output_element_count(elements)?;
    let mut meter = ResidentBudgetMeter::default();
    // Fund the scan of the immutable String lengths before inspecting them.
    meter.charge_compute_work(elements)?;
    let input_bytes = strings.iter().try_fold(0u64, |bytes, text| {
        bytes
            .checked_add(checked_u64(text.len())?)
            .ok_or(ResidentKernelError::InvalidShape)
    })?;
    let footprint = optional_u64_matrix_footprint(elements, shape.parameter_values().len())?;
    let (comparison, current_bytes, current_nodes) = if let Some(current) = target.as_ref() {
        let live = super::budget::measure_canonical_value_footprint(&mut meter, current, schemas)?;
        (elements, live.retained_bytes, live.node_count)
    } else {
        (0, 0, 0)
    };
    let measured = meter.estimate();
    let cost = super::budget::resident_cost! {
        comparison_work: checked_cost_sum(&[measured.comparison_work(), comparison])?,
        compute_work: checked_cost_sum(&[measured.compute_work(), input_bytes, elements, comparison])?,
        output_elements: strings.len(),
        output_bytes: footprint.retained_bytes,
        temporary_bytes: checked_cost_sum(&[
            footprint.retained_bytes, mech_core::Value::canonical_owner_allocation_bytes(), current_bytes,
        ])?,
        retained_nodes: checked_cost_sum(&[footprint.node_count, current_nodes])?,
        ..super::budget::KernelCostEstimate::default()
    };
    super::budget::PreparedKernel::new((), cost)
        .admit()?
        .into_plan();
    let context = SnapshotValidationContext::with_shared_schemas(schemas);
    let next = mech_core::snapshot::parse_optional_u64_matrix(
        metadata.schema,
        shape.parameter_values().into(),
        strings,
        &context,
    )
    .map_err(|_| ResidentKernelError::InvalidOutput)?;
    publish_snapshot_conversion(target, next, schemas, metadata.schema_key)
}

fn publish_snapshot_conversion(
    target: &mut Option<mech_core::Value>,
    next: mech_core::Value,
    schemas: &mech_core::SchemaTable,
    schema_key: mech_core::SchemaKey,
) -> Result<bool, ResidentKernelError> {
    if next.schema_key() != schema_key {
        return Err(ResidentKernelError::InvalidOutput);
    }
    let changed = match target.as_ref() {
        Some(current) => !current
            .snapshot_eq(schemas, &next, schemas)
            .map_err(|_| ResidentKernelError::InvalidOutput)?,
        None => true,
    };
    *target = Some(next);
    Ok(changed)
}

fn execute_kind_conversion(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    mut output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let Some(input) = inputs.get(0) else {
        return Err(ResidentKernelError::InvalidInput);
    };
    if inputs.len() != 1 {
        return Err(ResidentKernelError::InvalidInput);
    }
    let plan = kernel
        .retained_state::<ResidentConversionPlan>()
        .ok_or(ResidentKernelError::InvalidInput)?;
    let live_shape = if let Some(shape) = &plan.row_set_shape {
        Some((shape.clone(), 1))
    } else {
        plan.resolve_live_matrix_shape
            .then(|| resolve_live_matrix_conversion_shape(kernel, input, plan))
            .transpose()?
    };
    if let (
        Some((shape, _)),
        mech_core::ConversionStep::MatrixElements(element),
        ResidentValueRef::Snapshot([Some(source)]),
        ResidentValueMut::Snapshot([target]),
    ) = (&live_shape, &plan.conversion.step, input, &mut output)
        && !plan.wrap_present
        && matches!(element.step, mech_core::ConversionStep::ParseOptionalNumber(mech_core::TextNumberKind::U64))
        && let mech_core::ValueData::Matrix(matrix) = source.data()
        && let SequenceView::String(strings) = matrix.elements()
    {
        return parse_string_matrix(kernel, strings, shape, target);
    }
    if let Some((_, output_elements)) = &live_shape {
        let live_target = match (&plan.target, plan.wrap_present) {
            (SchemaBody::Option(payload), true) => payload.as_ref(),
            (target, false) => target,
            _ => return Err(ResidentKernelError::InvalidOutput),
        };
        preflight_snapshot_conversion(kernel, input, &output, *output_elements, live_target)?;
    } else if !plan.wrap_present
        && matches!(plan.target, SchemaBody::Matrix { .. })
        && !matches!(input, ResidentValueRef::Snapshot(_))
        && matches!(output, ResidentValueMut::Snapshot(_))
        && kernel
            .snapshot_output()
            .is_some_and(|m| !m.shape.parameter_values().is_empty())
    {
        preflight_boxed_conversion(kernel, input, &output)?;
    } else if plan.target == SchemaBody::String && matches!(output, ResidentValueMut::Snapshot(_)) {
        preflight_snapshot_conversion(kernel, input, &output, 1, &plan.target)?;
    } else {
        preflight_string_conversion(kernel, input, &output, &plan.target)?;
    }
    if plan.wrap_present || conversion_presence_depth(&plan.conversion.step) != 0 {
        preflight_boxed_conversion(kernel, input, &output)?;
    }
    if live_shape.is_some()
        && !plan.wrap_present
        && plan.source != plan.target
        && matches!(plan.conversion.step, mech_core::ConversionStep::Identity)
    {
        if let (ResidentValueRef::Snapshot([Some(value)]), ResidentValueMut::Snapshot([target])) =
            (input, output)
        {
            let metadata = kernel
                .snapshot_output()
                .ok_or(ResidentKernelError::InvalidOutput)?;
            let schemas = kernel
                .snapshot_schemas()
                .ok_or(ResidentKernelError::InvalidOutput)?;
            let shape = &live_shape
                .as_ref()
                .ok_or(ResidentKernelError::InvalidShape)?
                .0;
            let next = value
                .rebind(metadata.schema, shape, schemas)
                .map_err(|_| ResidentKernelError::InvalidOutput)?;
            return publish_snapshot_conversion(target, next, schemas, metadata.schema_key);
        }
        return Err(ResidentKernelError::InvalidShape);
    }
    let source = if matches!(plan.source, SchemaBody::Matrix { .. })
        && !matches!(input, ResidentValueRef::Snapshot(_))
    {
        // Conversion drafts always use canonical row-major order, regardless
        // of whether the result will use dense or snapshot storage.
        let matrix = match input {
            ResidentValueRef::F64(values) => {
                super::composite::canonical_matrix_elements(values, plan.source_layout, |value| {
                    Some(ValueDataDraft::F64(F64Bits::from_f64(*value)))
                })
            }
            ResidentValueRef::Index(values) => {
                super::composite::canonical_matrix_elements(values, plan.source_layout, |value| {
                    Some(ValueDataDraft::Index(*value))
                })
            }
            ResidentValueRef::Bool(values) => {
                super::composite::canonical_matrix_elements(values, plan.source_layout, |value| {
                    (*value <= 1).then_some(ValueDataDraft::Bool(*value != 0))
                })
            }
            ResidentValueRef::String(values) => {
                super::composite::canonical_matrix_elements(values, plan.source_layout, |value| {
                    Some(ValueDataDraft::String(value.clone()))
                })
            }
            ResidentValueRef::Snapshot(_) => unreachable!("snapshot handled below"),
        }
        .ok_or(ResidentKernelError::InvalidInput)?;
        ValueDataDraft::Matrix(matrix)
    } else {
        resident_input_draft(input, &plan.source)?
    };
    let converted = execute_conversion_draft(source, &plan.conversion.step)
        .map_err(|_| ResidentKernelError::Arithmetic)?;
    let converted = if let Some((schema, shape_values)) = &plan.dynamic_payload {
        ValueDataDraft::Dynamic(Some(Box::new(ValueDraft {
            schema: *schema,
            shape_values: shape_values.clone(),
            data: converted,
        })))
    } else {
        converted
    };
    let converted = if plan.wrap_present {
        ValueDataDraft::Option(mech_core::snapshot::OptionDraft {
            present: true,
            value: Some(Box::new(converted)),
        })
    } else {
        converted
    };
    let target_matrix =
        matches!(plan.target, SchemaBody::Matrix { .. }).then_some(plan.target_layout);
    match output {
        ResidentValueMut::Bool(target) => {
            let next = converted_elements(converted, &plan.target)?
                .into_iter()
                .map(|value| match value {
                    ValueDataDraft::Bool(value) => Ok(u8::from(value)),
                    _ => Err(ResidentKernelError::InvalidOutput),
                })
                .collect::<Result<Vec<_>, _>>()?;
            publish_slice(target, next, target_matrix, PartialEq::eq)
        }
        ResidentValueMut::Index(target) => {
            let next = converted_elements(converted, &plan.target)?
                .into_iter()
                .map(|value| match value {
                    ValueDataDraft::Index(value) => Ok(value),
                    _ => Err(ResidentKernelError::InvalidOutput),
                })
                .collect::<Result<Vec<_>, _>>()?;
            publish_slice(target, next, target_matrix, PartialEq::eq)
        }
        ResidentValueMut::F64(target) => {
            let next = converted_elements(converted, &plan.target)?
                .into_iter()
                .map(|value| match value {
                    ValueDataDraft::F64(value) => Ok(value.to_f64()),
                    _ => Err(ResidentKernelError::InvalidOutput),
                })
                .collect::<Result<Vec<_>, _>>()?;
            publish_slice(target, next, target_matrix, |current, next| {
                current.to_bits() == next.to_bits()
            })
        }
        ResidentValueMut::String(target) => {
            let next = converted_elements(converted, &plan.target)?
                .into_iter()
                .map(|value| match value {
                    ValueDataDraft::String(value) => Ok(value),
                    _ => Err(ResidentKernelError::InvalidOutput),
                })
                .collect::<Result<Vec<_>, _>>()?;
            publish_slice(target, next, target_matrix, PartialEq::eq)
        }
        ResidentValueMut::Snapshot([target]) => {
            let metadata = kernel
                .snapshot_output()
                .ok_or(ResidentKernelError::InvalidOutput)?;
            let schemas = kernel
                .shared_snapshot_schemas()
                .ok_or(ResidentKernelError::InvalidOutput)?;
            let payload_shape;
            let shape = if let Some((shape, _)) = &live_shape {
                shape
            } else if plan.wrap_present
                && !metadata.shape.parameter_values().is_empty()
                && let SchemaBody::Option(payload) = &plan.target
                && matches!(
                    payload.as_ref(),
                    SchemaBody::Tuple(_) | SchemaBody::Record(_)
                )
            {
                let ResidentValueRef::Snapshot([Some(value)]) = input else {
                    return Err(ResidentKernelError::InvalidInput);
                };
                let source = value
                    .validate_against(schemas)
                    .map_err(|_| ResidentKernelError::InvalidInput)?;
                let target_schema = schemas
                    .get(metadata.schema)
                    .ok_or(ResidentKernelError::InvalidOutput)?;
                payload_shape = super::composite::payload_shape(
                    target_schema,
                    payload,
                    &metadata.shape,
                    source,
                    value.shape(),
                )?;
                &payload_shape
            } else {
                &metadata.shape
            };
            let next = ValueDraft {
                schema: metadata.schema,
                shape_values: shape.parameter_values().to_vec().into_boxed_slice(),
                data: converted,
            }
            .finalize(&SnapshotValidationContext::with_shared_schemas(schemas))
            .map_err(|_| ResidentKernelError::InvalidOutput)?;
            publish_snapshot_conversion(target, next, schemas, metadata.schema_key)
        }
        ResidentValueMut::Snapshot(_) => Err(ResidentKernelError::InvalidShape),
    }
}

fn publish_slice<T>(
    target: &mut [T],
    next: Vec<T>,
    matrix: Option<mech_core::ResidentShape>,
    equal: impl Fn(&T, &T) -> bool,
) -> Result<bool, ResidentKernelError> {
    if target.len() != next.len() {
        return Err(ResidentKernelError::InvalidShape);
    }
    let (rows, columns) = match matrix {
        Some(shape) => {
            let rows =
                usize::try_from(shape.rows).map_err(|_| ResidentKernelError::InvalidShape)?;
            let columns =
                usize::try_from(shape.columns).map_err(|_| ResidentKernelError::InvalidShape)?;
            if rows.checked_mul(columns) != Some(next.len()) {
                return Err(ResidentKernelError::InvalidShape);
            }
            (rows, columns)
        }
        None => (1, next.len()),
    };
    // Validate the complete conversion and layout before changing any output.
    // Move the already converted values directly to their column-major dense
    // positions, without allocating a second transpose buffer.
    let dense_index = |canonical: usize| (canonical % columns) * rows + canonical / columns;
    let changed = next
        .iter()
        .enumerate()
        .any(|(canonical, next)| !equal(&target[dense_index(canonical)], next));
    for (canonical, next) in next.into_iter().enumerate() {
        target[dense_index(canonical)] = next;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_core::{DimensionExpr, IntegerWidth, SchemaDraft, SchemaTableBuilder};

    struct Inputs<'a>(&'a [ResidentValueRef<'a>]);

    impl ResidentKernelInputs for Inputs<'_> {
        fn len(&self) -> usize {
            self.0.len()
        }

        fn get(&self, index: usize) -> Option<ResidentValueRef<'_>> {
            self.0.get(index).copied()
        }
    }

    fn matrix_kernel(
        source: SchemaBody,
        target: SchemaBody,
        source_kind: ResidentValueKind,
        target_kind: ResidentValueKind,
        rows: u32,
        columns: u32,
    ) -> (
        BoundResidentKernel,
        mech_core::SchemaTable,
        mech_core::SchemaId,
    ) {
        let mut builder = SchemaTableBuilder::new();
        let mut insert = |element| {
            builder
                .insert(
                    SchemaDraft {
                        dimension_parameters: Box::new([]),
                        body: SchemaBody::Matrix {
                            element: Box::new(element),
                            dimensions: Box::new([
                                DimensionExpr::Constant(u64::from(rows)),
                                DimensionExpr::Constant(u64::from(columns)),
                            ]),
                        },
                    }
                    .finalize()
                    .unwrap(),
                )
                .unwrap()
        };
        let source = insert(source);
        let target = insert(target);
        let built = builder.finish().unwrap();
        let source = built.resolve(source).unwrap();
        let target = built.resolve(target).unwrap();
        let schemas = built.into_parts().0;
        let contract = ResolvedOperationContract::Declared(mech_core::DeclaredOperationContract {
            inputs: Box::new([mech_core::ResolvedInputPort {
                schema: source,
                access: AccessMode::Read,
                delivery: DeliveryMode::Signal,
            }]),
            outputs: Box::new([mech_core::ResolvedOutputPort {
                schema: target,
                access: AccessMode::Write,
                delivery: DeliveryMode::Signal,
                construction: OutputConstruction::FullWrite {
                    shape: ShapeRule::SameAsInput { input: 0 },
                },
                alias: AliasPolicy::NoAlias,
                change_detection: ChangeDetectionPolicy::KernelReported,
            }]),
            interaction: ExternalInteraction::Pure,
        });
        let layout = |schema_id, kind| mech_core::ResidentPortLayout {
            schema_id,
            schema_key: schemas.entry(schema_id).unwrap().key(),
            kind,
            shape: if kind == ResidentValueKind::Snapshot {
                mech_core::ResidentShape::SCALAR
            } else {
                mech_core::ResidentShape { rows, columns }
            },
            shape_instance: schemas
                .get(schema_id)
                .unwrap()
                .instantiate_shape(Box::new([]))
                .unwrap(),
            activation_fixed_shape: true,
            resolved_selector: None,
        };
        let kernel = bind_kind_conversion(&ResidentKernelBindRequest {
            contract: &contract,
            schemas: &schemas,
            inputs: &[layout(source, source_kind)],
            output: layout(target, target_kind),
        })
        .unwrap();
        (kernel, schemas, source)
    }

    #[test]
    fn snapshot_matrix_conversion_publishes_each_dense_coordinate_and_vector_shape() {
        for (rows, columns) in [(2, 3), (1, 6), (6, 1), (0, 3)] {
            let canonical = [0, 1, 9_007_199_254_740_993, u64::MAX, 17, 42];
            let count = (rows * columns) as usize;
            let dense_values = (0..columns)
                .flat_map(|column| {
                    (0..rows).map(move |row| canonical[(row * columns + column) as usize])
                })
                .collect::<Vec<_>>();
            for target_kind in [ResidentValueKind::F64, ResidentValueKind::String] {
                let target = if target_kind == ResidentValueKind::F64 {
                    SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)
                } else {
                    SchemaBody::String
                };
                let (kernel, schemas, source) = matrix_kernel(
                    SchemaBody::UnsignedInteger(IntegerWidth::W64),
                    target,
                    ResidentValueKind::Snapshot,
                    target_kind,
                    rows,
                    columns,
                );
                let value = ValueDraft {
                    schema: source,
                    shape_values: Box::new([]),
                    data: ValueDataDraft::Matrix(
                        canonical[..count]
                            .iter()
                            .copied()
                            .map(ValueDataDraft::U64)
                            .collect(),
                    ),
                }
                .finalize(&SnapshotValidationContext::new(&schemas))
                .unwrap();
                let snapshots = [Some(value)];
                let inputs = [ResidentValueRef::Snapshot(&snapshots)];
                if target_kind == ResidentValueKind::F64 {
                    let mut output = vec![0.0; count];
                    kernel
                        .execute(&Inputs(&inputs), ResidentValueMut::F64(&mut output))
                        .unwrap();
                    assert_eq!(
                        output,
                        dense_values
                            .iter()
                            .map(|value| *value as f64)
                            .collect::<Vec<_>>()
                    );
                    assert!(
                        !kernel
                            .execute(&Inputs(&inputs), ResidentValueMut::F64(&mut output))
                            .unwrap()
                    );
                } else {
                    let mut output = vec![String::new(); count];
                    kernel
                        .execute(&Inputs(&inputs), ResidentValueMut::String(&mut output))
                        .unwrap();
                    assert_eq!(
                        output,
                        dense_values.iter().map(u64::to_string).collect::<Vec<_>>()
                    );
                    assert!(
                        !kernel
                            .execute(&Inputs(&inputs), ResidentValueMut::String(&mut output))
                            .unwrap()
                    );
                }
            }
        }
    }

    #[test]
    fn dense_matrix_conversion_keeps_dense_coordinates_and_canonical_snapshot_order() {
        let dense = [0.0, 3.0, 1.0, 4.0, 2.0, 5.0];
        let inputs = [ResidentValueRef::F64(&dense)];
        let (kernel, _, _) = matrix_kernel(
            SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
            SchemaBody::String,
            ResidentValueKind::F64,
            ResidentValueKind::String,
            2,
            3,
        );
        let mut strings = vec![String::new(); 6];
        kernel
            .execute(&Inputs(&inputs), ResidentValueMut::String(&mut strings))
            .unwrap();
        assert_eq!(strings, ["0", "3", "1", "4", "2", "5"]);

        let (kernel, _, _) = matrix_kernel(
            SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
            SchemaBody::UnsignedInteger(IntegerWidth::W64),
            ResidentValueKind::F64,
            ResidentValueKind::Snapshot,
            2,
            3,
        );
        let mut snapshots = [None];
        kernel
            .execute(&Inputs(&inputs), ResidentValueMut::Snapshot(&mut snapshots))
            .unwrap();
        let mech_core::ValueData::Matrix(matrix) = snapshots[0].as_ref().unwrap().data() else {
            panic!("expected matrix")
        };
        let SequenceView::U64(values) = matrix.elements() else {
            panic!("expected u64")
        };
        assert_eq!(values, &[0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn dense_conversion_layout_errors_preserve_output_and_f64_change_bits() {
        let mut output = [7, 8, 9];
        assert_eq!(
            publish_slice(
                &mut output,
                vec![0, 1, 2],
                Some(mech_core::ResidentShape {
                    rows: 2,
                    columns: 3
                }),
                PartialEq::eq
            ),
            Err(ResidentKernelError::InvalidShape)
        );
        assert_eq!(output, [7, 8, 9]);
        let nan = f64::from_bits(0x7ff8_0000_0000_0001);
        let mut output = [nan, -0.0];
        assert!(
            !publish_slice(&mut output, vec![nan, -0.0], None, |left, right| left
                .to_bits()
                == right.to_bits())
            .unwrap()
        );
        assert!(
            publish_slice(&mut output, vec![nan, 0.0], None, |left, right| left
                .to_bits()
                == right.to_bits())
            .unwrap()
        );
    }

    #[test]
    fn optional_matrix_preflight_counts_each_element_and_wrapper() {
        let kernel = |length: usize| {
            let source = SchemaDraft {
                dimension_parameters: Box::new([]),
                body: SchemaBody::Matrix {
                    element: Box::new(SchemaBody::Bool),
                    dimensions: vec![
                        DimensionExpr::Constant(1),
                        DimensionExpr::Constant(length as u64),
                    ]
                    .into_boxed_slice(),
                },
            }
            .finalize()
            .unwrap();
            let target = SchemaDraft {
                dimension_parameters: Box::new([]),
                body: SchemaBody::Matrix {
                    element: Box::new(SchemaBody::Option(Box::new(SchemaBody::Bool))),
                    dimensions: vec![
                        DimensionExpr::Constant(1),
                        DimensionExpr::Constant(length as u64),
                    ]
                    .into_boxed_slice(),
                },
            }
            .finalize()
            .unwrap();
            let conversion = plan_explicit_cast(
                &ResolvedType::from_schema(
                    &source,
                    &source.instantiate_shape(Box::new([])).unwrap(),
                )
                .unwrap(),
                &ResolvedType::from_schema(
                    &target,
                    &target.instantiate_shape(Box::new([])).unwrap(),
                )
                .unwrap(),
            )
            .unwrap();
            let mut builder = SchemaTableBuilder::new();
            builder.insert(source.clone()).unwrap();
            let pending = builder.insert(target.clone()).unwrap();
            let build = builder.finish().unwrap();
            let id = build.resolve(pending).unwrap();
            let schemas = build.into_parts().0;
            let plan = ResidentConversionPlan {
                source: source.body().clone(),
                target: target.body().clone(),
                target_layout: mech_core::ResidentShape {
                    rows: 1,
                    columns: length as u32,
                },
                source_layout: mech_core::ResidentShape {
                    rows: 1,
                    columns: length as u32,
                },
                conversion,
                wrap_present: false,
                dynamic_payload: None,
                resolve_live_matrix_shape: false,
                row_set_shape: None,
            };
            (
                BoundResidentKernel::new(execute_kind_conversion, Box::new([]))
                    .with_snapshot_schemas(schemas.clone())
                    .with_retained_state(Arc::new(plan)),
                schemas,
                id,
            )
        };
        for length in [0, 1, 64] {
            let (kernel, schemas, id) = kernel(length);
            let input = vec![1; length];
            let mut output = [None];
            let cost = boxed_conversion_cost(
                &kernel,
                ResidentValueRef::Bool(&input),
                &ResidentValueMut::Snapshot(&mut output),
            )
            .unwrap();
            preflight_boxed_conversion(
                &kernel,
                ResidentValueRef::Bool(&input),
                &ResidentValueMut::Snapshot(&mut output),
            )
            .unwrap();
            let actual = ValueDraft {
                schema: id,
                shape_values: Box::new([]),
                data: ValueDataDraft::Matrix(
                    (0..length)
                        .map(|_| {
                            ValueDataDraft::Option(mech_core::snapshot::OptionDraft {
                                present: true,
                                value: Some(Box::new(ValueDataDraft::Bool(true))),
                            })
                        })
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                ),
            }
            .finalize(&SnapshotValidationContext::new(&schemas))
            .unwrap();
            let footprint = actual.retained_footprint(&schemas).unwrap();
            assert!(cost.temporary_bytes() >= footprint.retained_bytes * 3);
            assert!(cost.retained_nodes() >= footprint.node_count);
            let mut snapshot_plan = kernel
                .retained_state::<ResidentConversionPlan>()
                .unwrap()
                .clone();
            let source_key = SchemaDraft {
                body: snapshot_plan.source.clone(),
                dimension_parameters: Box::new([]),
            }
            .finalize()
            .unwrap()
            .key();
            let source = ValueDraft {
                schema: schemas.find_by_key(source_key).unwrap(),
                shape_values: Box::new([]),
                data: ValueDataDraft::Matrix(
                    vec![ValueDataDraft::Bool(true); length].into_boxed_slice(),
                ),
            }
            .finalize(&SnapshotValidationContext::new(&schemas))
            .unwrap();
            snapshot_plan.source_layout = mech_core::ResidentShape {
                rows: 1,
                columns: 1,
            };
            let snapshot_kernel = BoundResidentKernel::new(execute_kind_conversion, Box::new([]))
                .with_snapshot_schemas(schemas)
                .with_retained_state(Arc::new(snapshot_plan));
            let snapshots = [Some(source)];
            let cost = boxed_conversion_cost(
                &snapshot_kernel,
                ResidentValueRef::Snapshot(&snapshots),
                &ResidentValueMut::Snapshot(&mut output),
            )
            .unwrap();
            assert!(cost.temporary_bytes() >= footprint.retained_bytes * 3);
            assert!(cost.retained_nodes() >= footprint.node_count);
        }
        let length = super::super::budget::MAX_RESIDENT_OUTPUT_ELEMENTS as usize + 1;
        let (kernel, _, _) = kernel(length);
        let input = vec![1; length];
        let mut output = [None];
        assert_eq!(
            preflight_boxed_conversion(
                &kernel,
                ResidentValueRef::Bool(&input),
                &ResidentValueMut::Snapshot(&mut output)
            ),
            Err(ResidentKernelError::ResourceLimit {
                phase: mech_core::ResidentResourcePhase::Admission,
                dimension: mech_core::MemoryBudgetDimension::OutputElements,
                required: 65537,
                limit: 65536
            })
        );
        assert!(output[0].is_none());
    }

    #[test]
    fn present_option_preflights_payload_budget_before_publishing() {
        let mut builder = SchemaTableBuilder::new();
        let pending = builder
            .insert(
                SchemaDraft {
                    dimension_parameters: Box::new([]),
                    body: SchemaBody::Option(Box::new(SchemaBody::String)),
                }
                .finalize()
                .unwrap(),
            )
            .unwrap();
        let build = builder.finish().unwrap();
        let schema = build.resolve(pending).unwrap();
        let (schemas, _) = build.into_parts();
        let previous = ValueDraft {
            schema,
            shape_values: Box::new([]),
            data: ValueDataDraft::Option(mech_core::snapshot::OptionDraft {
                present: false,
                value: None,
            }),
        }
        .finalize(&SnapshotValidationContext::new(&schemas))
        .unwrap();
        let mut output = [Some(previous)];
        let kernel = BoundResidentKernel::new(execute_kind_conversion, Box::new([]))
            .with_snapshot_schemas(schemas);
        use core::mem::size_of;

        let limit = super::super::budget::MAX_RESIDENT_OUTPUT_BYTES;
        let oversized = ["x".repeat(limit as usize)];
        // The rejected payload includes its String, Option and publication
        // storage. Derive their sizes from the actual target representation.
        let envelope = size_of::<String>()
            + 2 * size_of::<mech_core::ValueData>()
            + size_of::<mech_core::ValueDataDraft>()
            + size_of::<mech_core::ValueDraft>()
            + size_of::<mech_core::Value>();
        assert_eq!(
            preflight_boxed_conversion(
                &kernel,
                ResidentValueRef::String(&oversized),
                &ResidentValueMut::Snapshot(&mut output)
            ),
            Err(ResidentKernelError::ResourceLimit {
                phase: mech_core::ResidentResourcePhase::Admission,
                dimension: mech_core::MemoryBudgetDimension::OutputBytes,
                required: limit + envelope as u64,
                limit,
            })
        );
        assert!(matches!(
            output[0].as_ref().unwrap().data(),
            mech_core::ValueData::Option(None)
        ));
        let valid = ["small".to_owned()];
        assert_eq!(
            preflight_boxed_conversion(
                &kernel,
                ResidentValueRef::String(&valid),
                &ResidentValueMut::Snapshot(&mut output)
            ),
            Ok(())
        );
    }

    #[test]
    fn packed_decimal_parse_checks_byte_work_before_replacing_the_previous_value() {
        use super::super::budget::{detached_turn_plan, with_resident_turn_plan};
        let body = SchemaBody::Matrix {
            element: Box::new(SchemaBody::Option(Box::new(SchemaBody::UnsignedInteger(
                IntegerWidth::W64,
            )))),
            dimensions: Box::new([DimensionExpr::Constant(1), DimensionExpr::Constant(2)]),
        };
        let mut builder = SchemaTableBuilder::new();
        let pending = builder
            .insert(
                SchemaDraft {
                    dimension_parameters: Box::new([]),
                    body,
                }
                .finalize()
                .unwrap(),
            )
            .unwrap();
        let built = builder.finish().unwrap();
        let id = built.resolve(pending).unwrap();
        let (schemas, _) = built.into_parts();
        let shape = schemas
            .get(id)
            .unwrap()
            .instantiate_shape(Box::new([]))
            .unwrap();
        let kernel = BoundResidentKernel::new(execute_kind_conversion, Box::new([]))
            .with_snapshot_output(ResidentSnapshotOutput {
                schema: id,
                schema_key: schemas.entry(id).unwrap().key(),
                shape: shape.clone(),
                exact_cardinality: None,
                maximum_cardinality: None,
            })
            .with_snapshot_schemas(schemas);
        let mut output = None;
        let small = ["0", "bad"].map(Box::<str>::from);
        assert_eq!(
            parse_string_matrix(&kernel, &small, &shape, &mut output),
            Ok(true)
        );
        assert_eq!(
            parse_string_matrix(&kernel, &small, &shape, &mut output),
            Ok(false)
        );
        let token = output.as_ref().unwrap().resident_token();
        let large = ["5".repeat(2000).into_boxed_str(), Box::<str>::from("1")];
        let mut plan = detached_turn_plan(mech_core::ResourceDemand::default()).unwrap();
        plan.budget_limits.max_compute_work = Some(256);
        let result = with_resident_turn_plan(Arc::new(plan), || {
            parse_string_matrix(&kernel, &large, &shape, &mut output)
        });
        assert!(
            matches!(
                result,
                Err(ResidentKernelError::ResourceLimit {
                    dimension: mech_core::MemoryBudgetDimension::ComputeWork,
                    limit: 256,
                    ..
                })
            ),
            "{result:?}"
        );
        assert_eq!(output.unwrap().resident_token(), token);
    }

    #[test]
    fn live_matrix_conversion_is_admitted_before_drafting() {
        let length = super::super::budget::MAX_RESIDENT_OUTPUT_ELEMENTS as usize + 1;
        let matrix = |element| {
            SchemaDraft {
                dimension_parameters: Box::new([]),
                body: SchemaBody::Matrix {
                    element: Box::new(element),
                    dimensions: vec![
                        DimensionExpr::Constant(1),
                        DimensionExpr::Constant(length as u64),
                    ]
                    .into_boxed_slice(),
                },
            }
            .finalize()
            .unwrap()
        };
        let source_schema = matrix(SchemaBody::UnsignedInteger(IntegerWidth::W8));
        let target_schema = matrix(SchemaBody::FloatingPoint(mech_core::FloatWidth::W64));
        let mut builder = SchemaTableBuilder::new();
        let source_pending = builder.insert(source_schema).unwrap();
        let target_pending = builder.insert(target_schema.clone()).unwrap();
        let build = builder.finish().unwrap();
        let source_id = build.resolve(source_pending).unwrap();
        let target_id = build.resolve(target_pending).unwrap();
        let (schemas, _) = build.into_parts();
        let value = ValueDraft {
            schema: source_id,
            shape_values: Box::new([]),
            data: ValueDataDraft::Matrix(vec![ValueDataDraft::U8(1); length].into_boxed_slice()),
        }
        .finalize(&SnapshotValidationContext::new(&schemas))
        .unwrap();
        let input = [Some(value)];
        let mut output = [None];
        let kernel = BoundResidentKernel::new(execute_kind_conversion, Box::new([]))
            .with_snapshot_output(ResidentSnapshotOutput {
                schema: target_id,
                schema_key: schemas.entry(target_id).unwrap().key(),
                shape: schemas
                    .get(target_id)
                    .unwrap()
                    .instantiate_shape(Box::new([]))
                    .unwrap(),
                exact_cardinality: None,
                maximum_cardinality: None,
            })
            .with_snapshot_schemas(schemas);
        assert_eq!(
            preflight_snapshot_conversion(
                &kernel,
                ResidentValueRef::Snapshot(&input),
                &ResidentValueMut::Snapshot(&mut output),
                length,
                target_schema.body(),
            ),
            Err(ResidentKernelError::ResourceLimit {
                phase: mech_core::ResidentResourcePhase::Admission,
                dimension: mech_core::MemoryBudgetDimension::OutputElements,
                required: 65537,
                limit: 65536
            })
        );
        assert!(output[0].is_none());
    }

    #[test]
    fn live_fixed_width_matrix_conversion_charges_work_per_element() {
        let length = super::super::budget::MAX_RESIDENT_OUTPUT_ELEMENTS as usize;
        let matrix = |element| {
            SchemaDraft {
                dimension_parameters: Box::new([]),
                body: SchemaBody::Matrix {
                    element: Box::new(element),
                    dimensions: vec![
                        DimensionExpr::Constant(1),
                        DimensionExpr::Constant(length as u64),
                    ]
                    .into_boxed_slice(),
                },
            }
            .finalize()
            .unwrap()
        };
        let source_schema = matrix(SchemaBody::UnsignedInteger(IntegerWidth::W8));
        let target_schema = matrix(SchemaBody::FloatingPoint(mech_core::FloatWidth::W64));
        let mut builder = SchemaTableBuilder::new();
        let source_pending = builder.insert(source_schema).unwrap();
        let target_pending = builder.insert(target_schema.clone()).unwrap();
        let build = builder.finish().unwrap();
        let source_id = build.resolve(source_pending).unwrap();
        let target_id = build.resolve(target_pending).unwrap();
        let (schemas, _) = build.into_parts();
        let value = ValueDraft {
            schema: source_id,
            shape_values: Box::new([]),
            data: ValueDataDraft::Matrix(vec![ValueDataDraft::U8(1); length].into_boxed_slice()),
        }
        .finalize(&SnapshotValidationContext::new(&schemas))
        .unwrap();
        let input = [Some(value)];
        let mut output = [None];
        let kernel = BoundResidentKernel::new(execute_kind_conversion, Box::new([]))
            .with_snapshot_output(ResidentSnapshotOutput {
                schema: target_id,
                schema_key: schemas.entry(target_id).unwrap().key(),
                shape: schemas
                    .get(target_id)
                    .unwrap()
                    .instantiate_shape(Box::new([]))
                    .unwrap(),
                exact_cardinality: None,
                maximum_cardinality: None,
            })
            .with_snapshot_schemas(schemas);
        assert_eq!(
            preflight_snapshot_conversion(
                &kernel,
                ResidentValueRef::Snapshot(&input),
                &ResidentValueMut::Snapshot(&mut output),
                length,
                target_schema.body(),
            ),
            Ok(())
        );
        assert!(output[0].is_none());
    }

    #[test]
    fn snapshot_matrix_string_conversion_plans_logical_elements_before_drafting() {
        let matrix_body = SchemaBody::Matrix {
            element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W64)),
            dimensions: vec![DimensionExpr::Constant(1), DimensionExpr::Constant(2)]
                .into_boxed_slice(),
        };
        let schema = SchemaDraft {
            dimension_parameters: Box::new([]),
            body: matrix_body,
        }
        .finalize()
        .unwrap();
        let mut builder = SchemaTableBuilder::new();
        let pending = builder.insert(schema).unwrap();
        let build = builder.finish().unwrap();
        let schema = build.resolve(pending).unwrap();
        let (schemas, _) = build.into_parts();
        let value = ValueDraft {
            schema,
            shape_values: Box::new([]),
            data: ValueDataDraft::Matrix(
                vec![ValueDataDraft::U64(1), ValueDataDraft::U64(2)].into_boxed_slice(),
            ),
        }
        .finalize(&SnapshotValidationContext::new(&schemas))
        .unwrap();
        let source = [Some(value)];
        let input = ResidentValueRef::Snapshot(&source);
        let mut current = ["old".to_owned(), "values".to_owned()];
        let output = ResidentValueMut::String(&mut current);
        let kernel = BoundResidentKernel::new(execute_kind_conversion, Box::new([]))
            .with_snapshot_schemas(schemas);
        let target = SchemaBody::Matrix {
            element: Box::new(SchemaBody::String),
            dimensions: vec![DimensionExpr::Constant(1), DimensionExpr::Constant(2)]
                .into_boxed_slice(),
        };

        assert_eq!(
            preflight_string_conversion(&kernel, input, &output, &target),
            Ok(()),
        );
        assert_eq!(current, ["old", "values"]);
    }
}
