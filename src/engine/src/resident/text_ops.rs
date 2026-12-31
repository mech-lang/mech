//! Budgeted resident text construction and transformation.
use super::budget::{self, PreparedKernel, ResidentBudgetMeter};
use crate::intrinsics::text_ops::{self as primitives, Operation};
use mech_core::{
    AccessMode, AliasPolicy, BoundResidentKernel, ChangeDetectionPolicy, DeliveryMode,
    ExternalInteraction, FunctionCatalogBuilder, MResult, OutputConstruction,
    ResidentKernelBindError, ResidentKernelBindRequest, ResidentKernelError, ResidentKernelInputs,
    ResidentKernelWorkAccounting, ResidentPortLayout, ResidentShape, ResidentSnapshotOutput,
    ResidentValueKind, ResidentValueMut, ResidentValueRef, ResolvedOperationContract, SchemaBody,
    SchemaId, SchemaKey, ShapeInstance, ShapeRule, ValueData, ValueDataDraft, ValueDraft,
    snapshot::{
        SequenceView, SnapshotCanonicalizationBudget, SnapshotValidationContext,
        StringMatrixSnapshotConstructor, prospective_string_value_footprint,
    },
};
use std::sync::Arc;

pub(crate) fn install(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    super::native_collection_semantics::register_text(builder)
}

#[derive(Clone, Debug)]
struct MatrixTextPlan {
    schema: SchemaId,
    key: SchemaKey,
    kind: ResidentValueKind,
    dimensions: (usize, usize),
    fixed: bool,
}

enum JoinSource {
    Matrix(MatrixTextPlan),
    Lines(ScalarTextPlan),
}

struct JoinPlan {
    source: JoinSource,
    separator: ScalarTextPlan,
    output_kind: ResidentValueKind,
}

/// Representation adapter only: both paths borrow the same String semantics.
/// Canonical values retain their exact schema identity and are never unpacked
/// or copied into a second dense String before the maintained leaf runs.
#[derive(Clone, Debug)]
pub(super) struct ScalarTextPlan {
    schema: SchemaId,
    key: SchemaKey,
    kind: ResidentValueKind,
}
impl ScalarTextPlan {
    pub(super) fn bind(
        request: &ResidentKernelBindRequest<'_>,
        layout: &ResidentPortLayout,
    ) -> Result<Self, ResidentKernelBindError> {
        let schema = request
            .schemas
            .get(layout.schema_id)
            .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
        if schema.body() != &SchemaBody::String
            || schema.key() != layout.schema_key
            || layout.shape != ResidentShape::SCALAR
            || (layout.kind == ResidentValueKind::Snapshot
                && !layout.shape_instance.parameter_values().is_empty())
            || !matches!(
                layout.kind,
                ResidentValueKind::String | ResidentValueKind::Snapshot
            )
        {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        }
        Ok(Self {
            schema: layout.schema_id,
            key: layout.schema_key,
            kind: layout.kind,
        })
    }
    pub(super) fn text<'a>(
        &self,
        input: ResidentValueRef<'a>,
    ) -> Result<&'a str, ResidentKernelError> {
        if input.kind() != self.kind {
            return Err(ResidentKernelError::InvalidInput);
        }
        match input {
            ResidentValueRef::String([text]) => Ok(text),
            ResidentValueRef::Snapshot([Some(value)])
                if value.schema() == self.schema && value.schema_key() == self.key =>
            {
                let ValueData::String(text) = value.data() else {
                    return Err(ResidentKernelError::InvalidInput);
                };
                Ok(text)
            }
            _ => Err(ResidentKernelError::InvalidInput),
        }
    }
}
fn dimensions(body: &SchemaBody, shape: &ShapeInstance) -> Option<(usize, usize)> {
    let SchemaBody::Matrix { dimensions, .. } = body else {
        return None;
    };
    let [rows, columns] = dimensions.as_ref() else {
        return None;
    };
    Some((
        usize::try_from(shape.resolve_dimension(rows).ok()?).ok()?,
        usize::try_from(shape.resolve_dimension(columns).ok()?).ok()?,
    ))
}
fn validate(
    request: &ResidentKernelBindRequest<'_>,
    operation: Operation,
) -> Result<(), ResidentKernelBindError> {
    let ResolvedOperationContract::Declared(contract) = request.contract else {
        return Err(ResidentKernelBindError::UnsupportedContract);
    };
    let [output] = contract.outputs.as_ref() else {
        return Err(ResidentKernelBindError::UnsupportedContract);
    };
    if request.inputs.len() != operation.arity()
        || contract.inputs.len() != operation.arity()
        || contract.interaction != ExternalInteraction::Pure
        || request
            .inputs
            .iter()
            .chain(core::iter::once(&request.output))
            .any(|layout| {
                request
                    .schemas
                    .get(layout.schema_id)
                    .map(|schema| schema.key())
                    != Some(layout.schema_key)
            })
        || contract
            .inputs
            .iter()
            .zip(request.inputs)
            .any(|(port, layout)| {
                port.schema != layout.schema_id
                    || port.access != AccessMode::Read
                    || port.delivery != DeliveryMode::Signal
            })
        || output.schema != request.output.schema_id
        || output.access != AccessMode::Write
        || output.delivery != DeliveryMode::Signal
        || output.alias != AliasPolicy::NoAlias
        || output.construction
            != (OutputConstruction::FullWrite {
                shape: ShapeRule::Declared,
            })
        || output.change_detection
            != if operation.outputs_row() || operation == Operation::SplitOnce {
                ChangeDetectionPolicy::KernelReported
            } else {
                ChangeDetectionPolicy::ExactScalar
            }
    {
        return Err(ResidentKernelBindError::UnsupportedContract);
    }
    Ok(())
}
pub(super) fn bind_lines(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_text_row(request, Operation::Lines, execute_lines)
}

pub(super) fn bind_split(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_text_row(request, Operation::Split, execute_split)
}

fn bind_text_row(
    request: &ResidentKernelBindRequest<'_>,
    operation: Operation,
    execute: mech_core::ResidentKernelExecutor,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    validate(request, operation)?;
    let source = &request.inputs[0];
    let source = ScalarTextPlan::bind(request, source)?;
    let output = request
        .schemas
        .get(request.output.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    if !primitives::is_string_matrix(output.body())
        || dimensions(output.body(), &request.output.shape_instance).map(|shape| shape.0) != Some(1)
        || request.output.kind != ResidentValueKind::Snapshot
        || request.output.shape != ResidentShape::SCALAR
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    Ok(BoundResidentKernel::new(execute, Box::new([]))
        .with_retained_state(Arc::new(source))
        .with_snapshot_schemas(request.schemas.clone())
        .with_snapshot_output(ResidentSnapshotOutput {
            schema: request.output.schema_id,
            schema_key: request.output.schema_key,
            shape: request.output.shape_instance.clone(),
            exact_cardinality: None,
            maximum_cardinality: None,
        })
        .with_work_accounting(ResidentKernelWorkAccounting::RuntimeMetered))
}
pub(super) fn bind_join(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    validate(request, Operation::Join)?;
    let [source, separator] = request.inputs else {
        unreachable!()
    };
    let schema = request
        .schemas
        .get(source.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    let separator = ScalarTextPlan::bind(request, separator)?;
    let target = ScalarTextPlan::bind(request, &request.output)?;
    let source = if schema.body() == &SchemaBody::String {
        JoinSource::Lines(ScalarTextPlan::bind(request, source)?)
    } else {
        let shape = dimensions(schema.body(), &source.shape_instance)
            .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
        if !primitives::is_string_matrix(schema.body())
            || !matches!(
                source.kind,
                ResidentValueKind::String | ResidentValueKind::Snapshot
            )
            || (source.kind == ResidentValueKind::Snapshot && source.shape != ResidentShape::SCALAR)
            || (source.kind == ResidentValueKind::String
                && (source.shape.rows as usize, source.shape.columns as usize) != shape)
        {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        }
        JoinSource::Matrix(MatrixTextPlan {
            schema: source.schema_id,
            key: source.schema_key,
            kind: source.kind,
            dimensions: shape,
            fixed: source.activation_fixed_shape || schema.dimension_parameters().is_empty(),
        })
    };
    Ok(BoundResidentKernel::new(execute_join, Box::new([]))
        .with_retained_state(Arc::new(JoinPlan {
            source,
            separator,
            output_kind: target.kind,
        }))
        .with_snapshot_schemas(request.schemas.clone())
        .with_snapshot_output(ResidentSnapshotOutput {
            schema: request.output.schema_id,
            schema_key: request.output.schema_key,
            shape: request.output.shape_instance.clone(),
            exact_cardinality: Some(1),
            maximum_cardinality: Some(1),
        })
        .with_work_accounting(ResidentKernelWorkAccounting::RuntimeMetered))
}

pub(super) fn copy_text(source: &str) -> Result<String, ResidentKernelError> {
    let mut result = String::new();
    result
        .try_reserve_exact(source.len())
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    result.push_str(source);
    Ok(result)
}

/// Shared geometry for the ordinary constructor and a compiler-private view.
/// The caller must admit the delimiter scan and declared-shape solver first.
#[cfg(feature = "native-artifact")]
pub(in crate::resident) fn line_shape(
    kernel: &BoundResidentKernel,
    text: &str,
) -> Result<(usize, ShapeInstance), ResidentKernelError> {
    let metadata = kernel
        .snapshot_output()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let schemas = kernel
        .snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let schema = schemas
        .get(metadata.schema)
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let count = primitives::line_count(text);
    Ok((count, line_shape_from_count(schema, count)?))
}

/// Resolve the actual declared line-matrix schema from an established final
/// count. Incremental physical availability is never a language shape.
pub(in crate::resident) fn line_shape_from_count(
    schema: &mech_core::Schema,
    count: usize,
) -> Result<ShapeInstance, ResidentKernelError> {
    mech_core::shape_for_resolved_extents(schema, &[1, budget::checked_u64(count)?])
        .map_err(|_| ResidentKernelError::InvalidShape)
}
fn bound_text<'a>(
    kernel: &BoundResidentKernel,
    inputs: &'a dyn ResidentKernelInputs,
) -> Result<&'a str, ResidentKernelError> {
    kernel.retained_state::<ScalarTextPlan>()
        .ok_or(ResidentKernelError::InvalidInput)?
        .text(inputs.get(0).ok_or(ResidentKernelError::InvalidInput)?)
}

fn execute_lines(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let text = bound_text(kernel, inputs)?;
    execute_text_row(kernel, output, text, || primitives::line_count(text), text.lines())
}

fn execute_split(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let text = bound_text(kernel, inputs)?;
    let words = text.split_whitespace();
    execute_text_row(kernel, output, text, || words.clone().count(), words.clone())
}

fn execute_text_row<'a>(
    kernel: &BoundResidentKernel,
    output: ResidentValueMut<'_>,
    text: &str,
    count: impl FnOnce() -> usize,
    parts: impl Iterator<Item = &'a str>,
) -> Result<bool, ResidentKernelError> {
    let _work_scope = budget::ControlWorkScopeGuard::enter();
    let ResidentValueMut::Snapshot([target]) = output else {
        return Err(ResidentKernelError::InvalidOutput);
    };
    let metadata = kernel
        .snapshot_output()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let schemas = kernel
        .shared_snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let schema = schemas
        .get(metadata.schema)
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let shape_scratch = schema
        .clone_allocation_bound_bytes()
        .and_then(|bytes| bytes.checked_mul(4))
        .and_then(|bytes| {
            bytes.checked_add((metadata.shape.parameter_values().len() as u64 + 2).checked_mul(64)?)
        })
        .ok_or(ResidentKernelError::InvalidShape)?;
    // Admit the complete delimiter scan and shape scratch before either runs.
    let scan = text
        .len()
        .checked_mul(4)
        .ok_or(ResidentKernelError::InvalidShape)?;
    PreparedKernel::new(
        (),
        budget::resident_cost! {compute_work: scan, temporary_bytes: shape_scratch, ..budget::KernelCostEstimate::default()},
    )
    .admit()?
    .into_plan();
    let count = count();
    let shape = line_shape_from_count(schema, count)?;
    let prospective = prospective_string_value_footprint(
        shape.parameter_values().len(),
        true,
        budget::checked_u64(count)?,
        budget::checked_u64(text.len())?,
    )
    .map_err(|_| ResidentKernelError::InvalidShape)?;
    let mut meter = ResidentBudgetMeter::default();
    let comparison = if let Some(previous) = target.as_ref() {
        let previous_footprint =
            budget::published_canonical_footprint(&mut meter, previous, schemas)?;
        budget::projected_language_equality_work(
            schemas,
            previous,
            previous_footprint,
            metadata.schema,
            shape.parameter_values().len(),
            prospective,
        )?
    } else {
        0
    };
    let staging_bytes = count
        .checked_mul(core::mem::size_of::<Box<str>>())
        .ok_or(ResidentKernelError::InvalidShape)?;
    let finalization_work = budget::checked_u64(text.len())?
        .checked_mul(8)
        .and_then(|work| work.checked_add(budget::checked_u64(count).ok()?.checked_mul(8)?))
        .and_then(|work| work.checked_add(32))
        .ok_or(ResidentKernelError::InvalidShape)?;
    let measured = meter.estimate();
    PreparedKernel::new((), budget::resident_cost! {
        comparison_work: measured.comparison_work().checked_add(comparison).ok_or(ResidentKernelError::InvalidShape)?,
        compute_work: measured.compute_work().checked_add(finalization_work).and_then(|work| work.checked_add(budget::checked_u64(scan).ok()?)).and_then(|work| work.checked_add(comparison)).ok_or(ResidentKernelError::InvalidShape)?,
        output_elements: count, output_bytes: prospective.retained_bytes,
        temporary_bytes: prospective.retained_bytes.checked_add(budget::checked_u64(staging_bytes)?).and_then(|bytes| bytes.checked_add(shape_scratch)).ok_or(ResidentKernelError::InvalidShape)?,
        cloned_bytes: text.len().checked_mul(2).ok_or(ResidentKernelError::InvalidShape)?, retained_nodes: prospective.node_count.checked_mul(2).ok_or(ResidentKernelError::InvalidShape)?,
        ..budget::KernelCostEstimate::default()
    }).admit()?.into_plan();
    let constructor =
        StringMatrixSnapshotConstructor::bind(metadata.schema, shape, Arc::clone(schemas))
            .map_err(|_| ResidentKernelError::InvalidOutput)?;
    let mut lines = Vec::new();
    lines
        .try_reserve_exact(count)
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    for part in parts {
        lines.push(copy_text(part)?.into_boxed_str());
    }
    // Same canonical String sequence, built directly from its already-paid
    // UTF-8 owners instead of a large generic draft array and repacking pass.
    let next = constructor
        .construct(lines.into_boxed_slice())
        .map_err(|_| ResidentKernelError::InvalidOutput)?;
    let changed = match target.as_ref() {
        Some(previous) => !previous
            .snapshot_eq(schemas, &next, schemas)
            .map_err(|_| ResidentKernelError::InvalidOutput)?,
        None => true,
    };
    *target = Some(next);
    Ok(changed)
}

enum Texts<'a> {
    Dense(&'a [String], usize, usize),
    Canonical(&'a [Box<str>]),
}
impl Texts<'_> {
    fn len(&self) -> usize {
        match self {
            Self::Dense(values, ..) => values.len(),
            Self::Canonical(values) => values.len(),
        }
    }
    fn get(&self, index: usize) -> &str {
        match self {
            Self::Dense(values, rows, columns) => {
                &values[(index % columns) * rows + index / columns]
            }
            Self::Canonical(values) => &values[index],
        }
    }
}
fn matrix_texts<'a>(
    kernel: &BoundResidentKernel,
    plan: &MatrixTextPlan,
    input: ResidentValueRef<'a>,
) -> Result<Texts<'a>, ResidentKernelError> {
    if input.kind() != plan.kind {
        return Err(ResidentKernelError::InvalidInput);
    }
    match input {
        ResidentValueRef::String(values)
            if plan.dimensions.0.checked_mul(plan.dimensions.1) == Some(values.len()) =>
        {
            Ok(Texts::Dense(values, plan.dimensions.0, plan.dimensions.1))
        }
        ResidentValueRef::Snapshot([Some(value)])
            if value.schema() == plan.schema && value.schema_key() == plan.key =>
        {
            let schema = kernel
                .snapshot_schemas()
                .and_then(|schemas| schemas.get(plan.schema))
                .ok_or(ResidentKernelError::InvalidInput)?;
            let actual = dimensions(schema.body(), value.shape())
                .ok_or(ResidentKernelError::InvalidShape)?;
            let ValueData::Matrix(matrix) = value.data() else {
                return Err(ResidentKernelError::InvalidInput);
            };
            let SequenceView::String(values) = matrix.elements() else {
                return Err(ResidentKernelError::InvalidInput);
            };
            if (plan.fixed && actual != plan.dimensions)
                || actual.0.checked_mul(actual.1) != Some(values.len())
            {
                return Err(ResidentKernelError::InvalidShape);
            }
            Ok(Texts::Canonical(values))
        }
        _ => Err(ResidentKernelError::InvalidInput),
    }
}
/// The Unicode fallback preserves grapheme clusters that can form across a
/// removed line ending. A single line can still borrow its original bytes.
#[cfg(feature = "convert")]
pub(super) fn joined_unicode_text(
    text: &str,
) -> Result<std::borrow::Cow<'_, str>, ResidentKernelError> {
    let ((), joined) = joined_unicode_text_with(text, admit_join_scratch)?;
    Ok(joined)
}

pub(super) fn admit_join_scratch(bytes: usize) -> Result<(), ResidentKernelError> {
    let bytes = budget::checked_u64(bytes)?;
    let work = bytes
        .checked_mul(8)
        .ok_or(ResidentKernelError::InvalidShape)?;
    PreparedKernel::new(
        (),
        budget::resident_cost! {
            compute_work: work, temporary_bytes: bytes, cloned_bytes: bytes,
            ..budget::KernelCostEstimate::default()
        },
    )
    .admit()?
    .into_plan();
    Ok(())
}

/// Reserve before copying and keep the caller's reservation with the buffer.
pub(super) fn joined_unicode_text_with<R: Default, E: From<ResidentKernelError>>(
    text: &str,
    reserve: impl FnOnce(usize) -> Result<R, E>,
) -> Result<(R, std::borrow::Cow<'_, str>), E> {
    use std::borrow::Cow;
    let mut lines = text.lines();
    let Some(first) = lines.next() else {
        return Ok((R::default(), Cow::Borrowed("")));
    };
    let Some(second) = lines.next() else {
        return Ok((R::default(), Cow::Borrowed(first)));
    };
    let reservation = reserve(text.len())?;
    let mut joined = String::new();
    joined
        .try_reserve_exact(text.len())
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    joined.push_str(first);
    joined.push_str(second);
    for line in lines {
        joined.push_str(line);
    }
    Ok((reservation, Cow::Owned(joined)))
}

/// Common append mechanics for ordinary TextJoin and a proved native sink.
/// The caller MUST admit/reserve complete capacity before either push. Ordinary
/// TextJoin already computes/reserves its whole payload; the selected native
/// wrapper checks each incremental prefix before entering these same mechanics.
pub(crate) fn append_joined(target: &mut String, separator: &str, has_previous: bool, value: &str) {
    if has_previous {
        target.push_str(separator);
    }
    target.push_str(value);
}
fn execute_join(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let _work_scope = budget::ControlWorkScopeGuard::enter();
    let plan = kernel
        .retained_state::<JoinPlan>()
        .ok_or(ResidentKernelError::InvalidInput)?;
    let source = inputs.get(0).ok_or(ResidentKernelError::InvalidInput)?;
    let separator = plan
        .separator
        .text(inputs.get(1).ok_or(ResidentKernelError::InvalidInput)?)?;
    match &plan.source {
        JoinSource::Matrix(matrix) => {
            let strings = matrix_texts(kernel, matrix, source)?;
            let scan = strings
                .len()
                .checked_mul(4)
                .ok_or(ResidentKernelError::InvalidShape)?;
            join_strings(
                kernel,
                output,
                plan.output_kind,
                (0..strings.len()).map(|i| strings.get(i)),
                separator,
                scan,
            )
        }
        JoinSource::Lines(raw) => {
            let text = raw.text(source)?;
            // Admit both delimiter scans before walking the original String.
            let scan = text
                .len()
                .checked_mul(8)
                .and_then(|n| n.checked_add(16))
                .ok_or(ResidentKernelError::InvalidShape)?;
            join_strings(
                kernel,
                output,
                plan.output_kind,
                text.lines(),
                separator,
                scan,
            )
        }
    }
}

pub(super) fn bind_split_once(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    validate(request, Operation::SplitOnce)?;
    let [source, separator] = request.inputs else { unreachable!() };
    let output = request.schemas.get(request.output.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    if !primitives::is_optional_string_pair(output.body())
        || request.output.kind != ResidentValueKind::Snapshot
        || request.output.shape != ResidentShape::SCALAR
        || !request.output.shape_instance.parameter_values().is_empty()
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let spans = [ScalarTextPlan::bind(request, source)?, ScalarTextPlan::bind(request, separator)?];
    Ok(BoundResidentKernel::new(execute_split_once, Box::new([]))
        .with_retained_state(Arc::new(spans))
        .with_snapshot_schemas(request.schemas.clone())
        .with_snapshot_output(transformation_output(request))
        .with_work_accounting(ResidentKernelWorkAccounting::RuntimeMetered))
}

fn execute_split_once(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let _work_scope = budget::ControlWorkScopeGuard::enter();
    let spans = kernel.retained_state::<[ScalarTextPlan; 2]>()
        .ok_or(ResidentKernelError::InvalidInput)?;
    let [source, separator] = spans;
    let source = source.text(inputs.get(0).ok_or(ResidentKernelError::InvalidInput)?)?;
    let separator = separator.text(inputs.get(1).ok_or(ResidentKernelError::InvalidInput)?)?;
    let scan = source.len().checked_add(separator.len())
        .and_then(|bytes| bytes.checked_mul(8))
        .and_then(|work| work.checked_add(32))
        .ok_or(ResidentKernelError::InvalidShape)?;
    PreparedKernel::new((), budget::resident_cost! {
        compute_work: scan, ..budget::KernelCostEstimate::default()
    }).admit()?.into_plan();
    let parts = source.split_once(separator);
    let bytes = parts.map_or(0, |(left, right)| left.len() + right.len());
    let footprint = primitives::split_once_footprint(budget::checked_u64(bytes)?)
        .ok_or(ResidentKernelError::InvalidShape)?;
    let finalization = footprint.encoded_bytes.checked_mul(16)
        .ok_or(ResidentKernelError::InvalidShape)?;
    let workspace = footprint.retained_bytes.checked_mul(3)
        .ok_or(ResidentKernelError::InvalidShape)?;
    PreparedKernel::new((), budget::resident_cost! {
        compute_work: finalization,
        comparison_work: footprint.encoded_bytes,
        output_elements: 1,
        output_bytes: footprint.retained_bytes,
        temporary_bytes: workspace,
        cloned_bytes: workspace,
        retained_nodes: footprint.node_count * 2,
        ..budget::KernelCostEstimate::default()
    }).admit()?.into_plan();
    let payload = if let Some((left, right)) = parts {
        let mut fields = Vec::new();
        fields.try_reserve_exact(2).map_err(|_| ResidentKernelError::InvalidShape)?;
        for field in [left, right] {
            let mut text = String::new();
            text.try_reserve_exact(field.len()).map_err(|_| ResidentKernelError::InvalidShape)?;
            text.push_str(field);
            fields.push(ValueDataDraft::String(text));
        }
        Some(Box::new(ValueDataDraft::Tuple(fields.into_boxed_slice())))
    } else {
        None
    };
    super::numeric::write_snapshot_data_with_work_budget(
        kernel, output,
        ValueDataDraft::Option(mech_core::snapshot::OptionDraft {
            present: payload.is_some(),
            value: payload,
        }),
        Some(finalization),
    )
}

struct ReplacePlan {
    inputs: [ScalarTextPlan; 3],
    output_kind: ResidentValueKind,
}

pub(super) fn bind_replace(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    validate(request, Operation::Replace)?;
    let [text, from, to] = request.inputs else { unreachable!() };
    let plan = ReplacePlan {
        inputs: [
            ScalarTextPlan::bind(request, text)?,
            ScalarTextPlan::bind(request, from)?,
            ScalarTextPlan::bind(request, to)?,
        ],
        output_kind: ScalarTextPlan::bind(request, &request.output)?.kind,
    };
    Ok(BoundResidentKernel::new(execute_replace, Box::new([]))
        .with_retained_state(Arc::new(plan))
        .with_snapshot_schemas(request.schemas.clone())
        .with_snapshot_output(transformation_output(request))
        .with_work_accounting(ResidentKernelWorkAccounting::RuntimeMetered))
}

fn transformation_output(request: &ResidentKernelBindRequest<'_>) -> ResidentSnapshotOutput {
    ResidentSnapshotOutput {
        schema: request.output.schema_id,
        schema_key: request.output.schema_key,
        shape: request.output.shape_instance.clone(),
        exact_cardinality: Some(1),
        maximum_cardinality: Some(1),
    }
}

fn execute_replace(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let _work_scope = budget::ControlWorkScopeGuard::enter();
    let plan = kernel.retained_state::<ReplacePlan>().ok_or(ResidentKernelError::InvalidInput)?;
    let text = |index: usize| {
        plan.inputs[index].text(inputs.get(index).ok_or(ResidentKernelError::InvalidInput)?)
    };
    let (input, from, to) = (text(0)?, text(1)?, text(2)?);
    // The substring searcher can preprocess its needle before the first scan.
    let scan = input.len().checked_add(from.len()).and_then(|bytes| bytes.checked_mul(8))
        .and_then(|work| work.checked_add(32)).ok_or(ResidentKernelError::InvalidShape)?;
    PreparedKernel::new((), budget::resident_cost! {
        compute_work: scan, ..budget::KernelCostEstimate::default()
    }).admit()?.into_plan();
    join_strings(kernel, output, plan.output_kind, input.split(from), to, scan)
}

struct RadixPlan {
    inputs: [(SchemaId, SchemaKey); 2],
    output_kind: ResidentValueKind,
}

pub(super) fn bind_format_radix(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    validate(request, Operation::FormatRadix)?;
    let mut inputs = request.inputs.iter().map(|input| {
        let schema = request.schemas.get(input.schema_id).ok_or(ResidentKernelBindError::UnsupportedLayout)?;
        if schema.body() != &SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64)
            || input.kind != ResidentValueKind::Snapshot || input.shape != ResidentShape::SCALAR
            || !input.shape_instance.parameter_values().is_empty()
        {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        }
        Ok((input.schema_id, input.schema_key))
    });
    let plan = RadixPlan {
        inputs: [inputs.next().expect("value input")?, inputs.next().expect("radix input")?],
        output_kind: ScalarTextPlan::bind(request, &request.output)?.kind,
    };
    Ok(BoundResidentKernel::new(execute_format_radix, Box::new([]))
        .with_retained_state(Arc::new(plan))
        .with_snapshot_schemas(request.schemas.clone())
        .with_snapshot_output(transformation_output(request))
        .with_work_accounting(ResidentKernelWorkAccounting::RuntimeMetered))
}

fn execute_format_radix(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let _work_scope = budget::ControlWorkScopeGuard::enter();
    let plan = kernel.retained_state::<RadixPlan>().ok_or(ResidentKernelError::InvalidInput)?;
    let word = |index: usize| {
        let Some(ResidentValueRef::Snapshot([Some(value)])) = inputs.get(index) else {
            return Err(ResidentKernelError::InvalidInput);
        };
        if (value.schema(), value.schema_key()) != plan.inputs[index] {
            return Err(ResidentKernelError::InvalidInput);
        }
        match value.data() {
            ValueData::U64(word) => Ok(*word),
            _ => Err(ResidentKernelError::InvalidInput),
        }
    };
    let (value, radix) = (word(0)?, word(1)?);
    PreparedKernel::new((), budget::resident_cost! {
        compute_work: 512, ..budget::KernelCostEstimate::default()
    }).admit()?.into_plan();
    let mut buffer = [0; 64];
    let digits = primitives::radix_digits(value, radix, &mut buffer).ok_or(ResidentKernelError::InvalidInput)?;
    join_strings(kernel, output, plan.output_kind, core::iter::once(digits), "", 1)
}

fn join_strings<'a>(
    kernel: &BoundResidentKernel,
    output: ResidentValueMut<'_>,
    output_kind: ResidentValueKind,
    strings: impl Iterator<Item = &'a str> + Clone,
    separator: &str,
    scan: usize,
) -> Result<bool, ResidentKernelError> {
    let metadata = kernel
        .snapshot_output()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let previous = match &output {
        ResidentValueMut::String([target]) if output_kind == ResidentValueKind::String => {
            Some(target.as_str())
        }
        ResidentValueMut::Snapshot([target]) if output_kind == ResidentValueKind::Snapshot => {
            match target.as_ref() {
                Some(value)
                    if value.schema() == metadata.schema
                        && value.schema_key() == metadata.schema_key =>
                {
                    let ValueData::String(text) = value.data() else {
                        return Err(ResidentKernelError::InvalidOutput);
                    };
                    Some(text.as_ref())
                }
                Some(_) => return Err(ResidentKernelError::InvalidOutput),
                None => None,
            }
        }
        _ => return Err(ResidentKernelError::InvalidOutput),
    };
    PreparedKernel::new(
        (),
        budget::resident_cost! {compute_work: scan, ..budget::KernelCostEstimate::default()},
    )
    .admit()?
    .into_plan();
    let (count, bytes) = strings
        .clone()
        .try_fold((0usize, 0usize), |(count, bytes), text| {
            Some((count.checked_add(1)?, bytes.checked_add(text.len())?))
        })
        .ok_or(ResidentKernelError::InvalidShape)?;
    let payload = separator
        .len()
        .checked_mul(count.saturating_sub(1))
        .and_then(|separators| bytes.checked_add(separators))
        .ok_or(ResidentKernelError::InvalidShape)?;
    // String equality first compares lengths. Unequal lengths are decided
    // without traversing either payload; equal lengths may compare every byte.
    let comparison = previous.map_or(0, |target| {
        if target.len() == payload {
            payload.max(1)
        } else {
            1
        }
    });
    let canonical = output_kind == ResidentValueKind::Snapshot;
    let finalization = if canonical {
        payload
            .checked_mul(8)
            .and_then(|n| n.checked_add(32))
            .ok_or(ResidentKernelError::InvalidShape)?
    } else {
        0
    };
    let footprint = if canonical {
        Some(
            prospective_string_value_footprint(
                metadata.shape.parameter_values().len(),
                false,
                1,
                budget::checked_u64(payload)?,
            )
            .map_err(|_| ResidentKernelError::InvalidShape)?,
        )
    } else {
        None
    };
    let output_bytes = match footprint {
        Some(footprint) => footprint.retained_bytes,
        None => budget::checked_u64(
            payload
                .checked_add(core::mem::size_of::<String>())
                .ok_or(ResidentKernelError::InvalidShape)?,
        )?,
    };
    let temporary = if canonical {
        output_bytes
            .checked_add(
                budget::checked_u64(payload)?
                    .checked_mul(2)
                    .ok_or(ResidentKernelError::InvalidShape)?,
            )
            .and_then(|n| n.checked_add(core::mem::size_of::<ValueDataDraft>() as u64))
            .ok_or(ResidentKernelError::InvalidShape)?
    } else {
        budget::checked_u64(payload)?
    };
    let retained_nodes = match footprint {
        Some(footprint) => footprint
            .node_count
            .checked_mul(2)
            .and_then(|n| n.checked_add(1))
            .ok_or(ResidentKernelError::InvalidShape)?,
        None => 1,
    };
    let compute = scan
        .checked_add(
            payload
                .checked_mul(4)
                .ok_or(ResidentKernelError::InvalidShape)?,
        )
        .and_then(|work| work.checked_add(comparison))
        .and_then(|work| work.checked_add(finalization))
        .ok_or(ResidentKernelError::InvalidShape)?;
    PreparedKernel::new((), budget::resident_cost! {
        compute_work: compute, comparison_work: comparison, output_elements: 1,
        output_bytes,
        temporary_bytes: temporary, cloned_bytes: if canonical { payload.checked_mul(2).ok_or(ResidentKernelError::InvalidShape)? } else { payload },
        retained_nodes,
        ..budget::KernelCostEstimate::default()
    }).admit()?.into_plan();
    let mut joined = String::new();
    joined
        .try_reserve_exact(payload)
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    for (index, text) in strings.enumerate() {
        append_joined(&mut joined, separator, index != 0, text);
    }
    let changed = previous != Some(joined.as_str());
    match output {
        ResidentValueMut::String([target]) => {
            if changed {
                *target = joined;
            }
        }
        ResidentValueMut::Snapshot([target]) => {
            if changed {
                let schemas = kernel
                    .shared_snapshot_schemas()
                    .ok_or(ResidentKernelError::InvalidOutput)?;
                let canonical =
                    SnapshotCanonicalizationBudget::new(budget::checked_u64(finalization)?);
                let next = ValueDraft {
                    schema: metadata.schema,
                    shape_values: Box::new([]),
                    data: ValueDataDraft::String(joined),
                }
                .finalize(
                    &SnapshotValidationContext::with_shared_schemas(schemas)
                        .with_canonicalization_budget(&canonical),
                )
                .map_err(|_| ResidentKernelError::InvalidOutput)?;
                *target = Some(next);
            }
        }
        _ => return Err(ResidentKernelError::InvalidOutput),
    }
    Ok(changed)
}
