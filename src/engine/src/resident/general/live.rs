//! Borrowed, bounded measurements at the actual Resident execution boundary.
//! No activation-time allocation estimate is evidence of a later payload.

use super::*;
use crate::memory_planner::TurnMemoryFacts;
use mech_core::{CallMemoryPlan, PortDirection, RegionPolicy, ResourceDemand, ValueData};

pub(super) use crate::memory_planner::has_invariant_resident_memory_facts as has_invariant_memory_facts;

/// A check may admit a bounded metadata walk. A declined preview leaves
/// incremental measurement and the first failing prefix intact.
pub(super) trait MeasurementCheck {
    fn check(
        &mut self,
        footprint: CurrentMemoryFootprint,
        work: ResourceDemand,
    ) -> Result<(), MemoryPlanError>;

    fn try_metadata_scan(
        &mut self,
        _value: &Value,
        _body: &mech_core::SchemaBody,
        _footprint: CurrentMemoryFootprint,
        _work: ResourceDemand,
    ) -> Result<bool, MemoryPlanError> {
        Ok(false)
    }
}

impl<F> MeasurementCheck for F
where
    F: FnMut(CurrentMemoryFootprint, ResourceDemand) -> Result<(), MemoryPlanError>,
{
    fn check(
        &mut self,
        footprint: CurrentMemoryFootprint,
        work: ResourceDemand,
    ) -> Result<(), MemoryPlanError> {
        self(footprint, work)
    }
}

fn add(left: u64, right: u64) -> Result<u64, MemoryPlanError> {
    left.checked_add(right)
        .ok_or(MemoryPlanError::ArithmeticOverflow {
            field: "live Resident footprint",
        })
}

pub(super) fn footprint(
    value: ResidentValueRef<'_>,
    descriptor: &mech_core::ResolvedValueDescriptor,
    _schemas: &mech_core::SchemaTable,
    work: &mut ResourceDemand,
) -> Result<CurrentMemoryFootprint, MemoryPlanError> {
    let limits = crate::resident::budget::resident_target()?.limits;
    footprint_with_check(
        value,
        descriptor,
        _schemas,
        work,
        &mut ResidentMeasurementCheck(limits),
    )
}

struct ResidentMeasurementCheck(mech_core::MemoryBudgetLimits);

impl MeasurementCheck for ResidentMeasurementCheck {
    fn check(
        &mut self,
        footprint: CurrentMemoryFootprint,
        work: ResourceDemand,
    ) -> Result<(), MemoryPlanError> {
        check_measurement_with_limits(footprint, work, self.0)
    }

    fn try_metadata_scan(
        &mut self,
        value: &Value,
        body: &mech_core::SchemaBody,
        footprint: CurrentMemoryFootprint,
        work: ResourceDemand,
    ) -> Result<bool, MemoryPlanError> {
        // This check has no side effects and only nodes and compute grow
        // during the packed String metadata walk. Core still measures each
        // actual payload length and checks its running byte sums.
        Ok(packed_string_scan_end(value, body, footprint, work)
            .is_some_and(|(upper, work)| self.check(upper, work).is_ok()))
    }
}

pub(super) fn packed_string_scan_end(
    value: &Value,
    body: &mech_core::SchemaBody,
    mut footprint: CurrentMemoryFootprint,
    mut work: ResourceDemand,
) -> Option<(CurrentMemoryFootprint, ResourceDemand)> {
    let (mech_core::SchemaBody::Matrix { element, .. }, ValueData::Matrix(matrix)) =
        (body, value.data())
    else {
        return None;
    };
    if element.as_ref() != &mech_core::SchemaBody::String {
        return None;
    }
    let mech_core::snapshot::SequenceView::String(strings) = matrix.elements() else {
        return None;
    };
    // The matrix header, the sequence header and each string contribute
    // one chunk to Core's retained-footprint visitor.
    let chunks = u64::try_from(strings.len()).ok()?.checked_add(2)?;
    footprint.retained_nodes = footprint.retained_nodes.checked_add(chunks)?;
    work.work.compute = work.work.compute.checked_add(chunks)?;
    Some((footprint, work))
}

pub(super) fn footprint_with_check(
    value: ResidentValueRef<'_>,
    descriptor: &mech_core::ResolvedValueDescriptor,
    _schemas: &mech_core::SchemaTable,
    work: &mut ResourceDemand,
    check: &mut impl MeasurementCheck,
) -> Result<CurrentMemoryFootprint, MemoryPlanError> {
    footprint_impl(value, descriptor, work, check, None, InputDataMemo::None)
}

/// A retained schema header is immutable geometry, independent of a DATA
/// transaction. Current snapshots and every payload chunk are still checked.
#[cfg(all(
    feature = "native-artifact",
    any(
        feature = "pure_text",
        feature = "map_ops",
        feature = "sequence_buffers"
    )
))]
pub(super) fn footprint_with_schema_check(
    value: ResidentValueRef<'_>,
    descriptor: &mech_core::ResolvedValueDescriptor,
    entry: &mech_core::SchemaEntry,
    work: &mut ResourceDemand,
    check: &mut impl MeasurementCheck,
) -> Result<CurrentMemoryFootprint, MemoryPlanError> {
    if entry.schema() != descriptor.schema() {
        return Err(MemoryPlanError::DescriptorMismatch);
    }
    footprint_impl(
        value,
        descriptor,
        work,
        check,
        Some((entry.canonical_bytes().len() as u64, entry.key())),
        InputDataMemo::None,
    )
}

#[cfg(all(
    feature = "native-artifact",
    any(
        feature = "pure_text",
        feature = "map_ops",
        feature = "sequence_buffers"
    )
))]
pub(super) fn footprint_with_data_check(
    value: ResidentValueRef<'_>,
    descriptor: &mech_core::ResolvedValueDescriptor,
    work: &mut ResourceDemand,
    check: &mut impl MeasurementCheck,
    transaction: &crate::resident::budget::native_turn_plan_cache::DataFootprintTransaction<'_>,
    ordinal: usize,
    key: mech_core::SchemaKey,
) -> Result<CurrentMemoryFootprint, MemoryPlanError> {
    footprint_impl(
        value,
        descriptor,
        work,
        check,
        None,
        InputDataMemo::Borrowed {
            transaction,
            ordinal,
            key,
        },
    )
}

#[derive(Clone, Copy)]
enum InputDataMemo<'a> {
    None,
    #[cfg(all(
        feature = "native-artifact",
        any(
            feature = "pure_text",
            feature = "map_ops",
            feature = "sequence_buffers"
        )
    ))]
    Borrowed {
        transaction:
            &'a crate::resident::budget::native_turn_plan_cache::DataFootprintTransaction<'a>,
        ordinal: usize,
        key: mech_core::SchemaKey,
    },
    // Keep this local measurement adapter valid when native collections are
    // disabled; it does not enable any native-cache module in those profiles.
    #[cfg(not(all(
        feature = "native-artifact",
        any(
            feature = "pure_text",
            feature = "map_ops",
            feature = "sequence_buffers"
        )
    )))]
    _Lifetime(core::marker::PhantomData<&'a ()>),
}

impl InputDataMemo<'_> {
    fn header(self) -> Result<Option<(u64, mech_core::SchemaKey)>, MemoryPlanError> {
        match self {
            #[cfg(all(
                feature = "native-artifact",
                any(
                    feature = "pure_text",
                    feature = "map_ops",
                    feature = "sequence_buffers"
                )
            ))]
            Self::Borrowed {
                transaction,
                ordinal,
                key,
            } => Ok(Some((transaction.header(ordinal, key)?, key))),
            _ => Ok(None),
        }
    }

    fn measure(
        self,
        value: &Value,
        body: &mech_core::SchemaBody,
        mut consume: impl FnMut(mech_core::snapshot::ValueFootprint, u64) -> Result<(), MemoryPlanError>,
    ) -> Result<(), MemoryPlanError> {
        #[cfg(all(
            feature = "native-artifact",
            any(
                feature = "pure_text",
                feature = "map_ops",
                feature = "sequence_buffers"
            )
        ))]
        if let Self::Borrowed {
            transaction,
            ordinal,
            key,
        } = self
        {
            return transaction.measure(ordinal, value, key, consume);
        }
        mech_core::snapshot::visit_canonical_data_work(body, value.data(), |chunk| {
            consume(
                mech_core::snapshot::ValueFootprint {
                    encoded_bytes: chunk.encoded_bytes,
                    retained_bytes: chunk.retained_bytes,
                    node_count: chunk.node_count,
                },
                chunk.node_count.max(1),
            )
        })
        .map_err(|error| match error {
            mech_core::snapshot::CanonicalDataWorkError::Visitor(error) => error,
            _ => MemoryPlanError::DescriptorMismatch,
        })
    }
}

fn footprint_impl(
    value: ResidentValueRef<'_>,
    descriptor: &mech_core::ResolvedValueDescriptor,
    work: &mut ResourceDemand,
    check: &mut impl MeasurementCheck,
    header: Option<(u64, mech_core::SchemaKey)>,
    memo: InputDataMemo<'_>,
) -> Result<CurrentMemoryFootprint, MemoryPlanError> {
    // Only a single native Snapshot input is a memo candidate. All other
    // carriers and the prior publication retain the original measurement.
    let memo = match value {
        ResidentValueRef::Snapshot([Some(_)]) => memo,
        _ => InputDataMemo::None,
    };
    let header = memo.header()?.or(header);
    let mut result = CurrentMemoryFootprint {
        logical_elements: value.len() as u64,
        schema_bytes: header.map_or_else(
            || descriptor.schema().canonical_bytes().len() as u64,
            |(bytes, _)| bytes,
        ),
        shape_parameter_count: descriptor.shape().parameter_values().len() as u64,
        ..CurrentMemoryFootprint::default()
    };
    match value {
        ResidentValueRef::String(values) => {
            for value in values {
                result.payload_bytes = add(result.payload_bytes, value.capacity() as u64)?;
                result.encoded_bytes = add(result.encoded_bytes, add(8, value.len() as u64)?)?;
                result.retained_nodes = add(result.retained_nodes, 1)?;
                // Reading a length is O(1), not a scan of the string contents.
                work.work.compute = add(work.work.compute, 1)?;
                check.check(result, *work)?;
            }
        }
        ResidentValueRef::Snapshot(values) => {
            // Snapshot lanes are physical carriers. An unpublished None retains
            // no semantic value, including when the declared extent is zero.
            result.logical_elements = 0;
            for value in values.iter().flatten() {
                result.logical_elements = add(result.logical_elements, 1)?;
                // Schema IDs belong to the value's retained arena. Validate
                // its declared contract before using that arena for payload work.
                let owner = value.schemas().ok_or(MemoryPlanError::DescriptorMismatch)?;
                let entry = owner
                    .entry(value.schema())
                    .ok_or(MemoryPlanError::DescriptorMismatch)?;
                work.work.compute = add(work.work.compute, entry.canonical_bytes().len() as u64)?;
                check.check(result, *work)?;
                let schema = value
                    .validate_against(&owner)
                    .map_err(|_| MemoryPlanError::DescriptorMismatch)?;
                let schema_matches = if let Some((_, key)) = header {
                    // The exact selected port key was frozen from this
                    // descriptor; the current retained arena is checked fresh.
                    entry.key() == key && value.schema_key() == key
                } else {
                    schema == descriptor.schema()
                };
                if !schema_matches
                    || !mech_core::shape_change_allowed(schema, descriptor.shape(), value.shape())
                {
                    return Err(MemoryPlanError::DescriptorMismatch);
                }
                let shape_bytes = (value.shape().parameter_values().len() as u64)
                    .checked_mul(8)
                    .ok_or(MemoryPlanError::TargetAddressOverflow)?;
                result.payload_bytes = add(
                    result.payload_bytes,
                    add(core::mem::size_of::<Value>() as u64, shape_bytes)?,
                )?;
                result.retained_nodes = add(result.retained_nodes, 1)?;
                // Memoized inputs retain their existing transaction protocol.
                // This only coalesces the uncached, fixed-count metadata walk;
                // Core still supplies every actual footprint chunk below.
                let prepaid = matches!(memo, InputDataMemo::None)
                    && check.try_metadata_scan(value, schema.body(), result, *work)?;
                let consume = |chunk: mech_core::snapshot::ValueFootprint, compute| {
                    result.payload_bytes = add(result.payload_bytes, chunk.retained_bytes)?;
                    result.encoded_bytes = add(result.encoded_bytes, chunk.encoded_bytes)?;
                    result.retained_nodes = add(result.retained_nodes, chunk.node_count)?;
                    work.work.compute = add(work.work.compute, compute)?;
                    if prepaid {
                        Ok(())
                    } else {
                        check.check(result, *work)
                    }
                };
                memo.measure(value, schema.body(), consume)?;
            }
            if let [Some(value)] = values {
                result.logical_elements = match value.data() {
                    ValueData::Set(set) => set.elements().len() as u64,
                    ValueData::Map(map) => map.entries().len() as u64,
                    ValueData::Table(table) => {
                        table.column(0).map_or(0, |column| column.len()) as u64
                    }
                    ValueData::Matrix(matrix) => matrix.elements().len() as u64,
                    _ => result.logical_elements,
                };
            }
        }
        ResidentValueRef::Bool(values) => result.encoded_bytes = values.len() as u64,
        ResidentValueRef::Index(values) => {
            result.encoded_bytes = (values.len() as u64)
                .checked_mul(8)
                .ok_or(MemoryPlanError::TargetAddressOverflow)?
        }
        ResidentValueRef::F64(values) => {
            result.encoded_bytes = (values.len() as u64)
                .checked_mul(8)
                .ok_or(MemoryPlanError::TargetAddressOverflow)?
        }
    }
    check.check(result, *work)?;
    Ok(result)
}

fn check_measurement(
    f: CurrentMemoryFootprint,
    work: ResourceDemand,
) -> Result<(), MemoryPlanError> {
    let target = crate::resident::budget::resident_target()?;
    check_measurement_with_limits(f, work, target.limits)
}

pub(super) fn check_measurement_with_limits(
    f: CurrentMemoryFootprint,
    work: ResourceDemand,
    limits: mech_core::MemoryBudgetLimits,
) -> Result<(), MemoryPlanError> {
    // Inspecting an input or the old publication produces no new output.
    // Keep call-scoped traversal/retention guards here; facts() carries the
    // complete measured storage into memory planning's coexistence and candidate admission.
    // Aggregate-only admission would incorrectly drop the traversal guards.
    let demand = ResourceDemand {
        output_elements: 0,
        retained_nodes: f.retained_nodes.max(work.retained_nodes),
        ..work
    };
    if let Some(violation) = mech_core::first_call_memory_budget_violation(
        mech_core::MemoryObjectOwner::DirectCallPort {
            call: 0,
            direction: PortDirection::Input,
            port: 0,
        },
        demand,
        0,
        0,
        limits,
    ) {
        return Err(MemoryPlanError::TargetLimitExceeded { violation });
    }
    Ok(())
}

/// All inputs are in semantic port order, including the RMW base that the
/// optimized execution tape omits. The old output is measured independently.
pub(super) fn facts(
    call: &CallMemoryPlan,
    node: NodeId,
    inputs: &[ResidentValueRef<'_>],
    published: ResidentValueRef<'_>,
    schemas: &mech_core::SchemaTable,
) -> Result<TurnMemoryFacts, MemoryPlanError> {
    #[cfg(feature = "runtime_bench_probes")]
    let _planning =
        crate::resident::turn_profile::enter(crate::resident::turn_profile::Phase::Footprint);
    facts_with(call, node, inputs, published, schemas, footprint)
}

pub(super) fn facts_with(
    call: &CallMemoryPlan,
    node: NodeId,
    inputs: &[ResidentValueRef<'_>],
    published: ResidentValueRef<'_>,
    schemas: &mech_core::SchemaTable,
    measure: impl FnMut(
        ResidentValueRef<'_>,
        &mech_core::ResolvedValueDescriptor,
        &mech_core::SchemaTable,
        &mut ResourceDemand,
    ) -> Result<CurrentMemoryFootprint, MemoryPlanError>,
) -> Result<TurnMemoryFacts, MemoryPlanError> {
    let mut facts = TurnMemoryFacts::default();
    facts_with_into(call, node, inputs, published, schemas, &mut facts, measure)?;
    Ok(facts)
}

/// Same borrowed current-value measurements, reusing only fixed-key fact
/// storage owned by one immutable binding. No previous numeric fact is used
/// before every current input/publication has been measured successfully.
pub(super) fn facts_with_into(
    call: &CallMemoryPlan,
    node: NodeId,
    inputs: &[ResidentValueRef<'_>],
    published: ResidentValueRef<'_>,
    schemas: &mech_core::SchemaTable,
    facts: &mut TurnMemoryFacts,
    mut measure: impl FnMut(
        ResidentValueRef<'_>,
        &mech_core::ResolvedValueDescriptor,
        &mech_core::SchemaTable,
        &mut ResourceDemand,
    ) -> Result<CurrentMemoryFootprint, MemoryPlanError>,
) -> Result<(), MemoryPlanError> {
    facts_with_indexed_into(
        call,
        node,
        inputs,
        published,
        schemas,
        facts,
        |_, value, descriptor, schemas, demand| measure(value, descriptor, schemas, demand),
    )
}

pub(super) fn facts_with_indexed_into(
    call: &CallMemoryPlan,
    node: NodeId,
    inputs: &[ResidentValueRef<'_>],
    published: ResidentValueRef<'_>,
    schemas: &mech_core::SchemaTable,
    facts: &mut TurnMemoryFacts,
    mut measure: impl FnMut(
        Option<usize>,
        ResidentValueRef<'_>,
        &mech_core::ResolvedValueDescriptor,
        &mech_core::SchemaTable,
        &mut ResourceDemand,
    ) -> Result<CurrentMemoryFootprint, MemoryPlanError>,
) -> Result<(), MemoryPlanError> {
    if inputs.len() != call.inputs.len() || call.outputs.len() != 1 {
        return Err(MemoryPlanError::DescriptorArityMismatch);
    }
    facts.additional_demand = ResourceDemand::default();
    facts.observed_demand = None;
    for (ordinal, (value, port)) in inputs.iter().zip(&call.inputs).enumerate() {
        let f = measure(
            Some(ordinal),
            *value,
            &port.descriptor,
            schemas,
            &mut facts.additional_demand,
        )?;
        facts
            .resolved_footprints
            .insert((node, PortDirection::Input, ordinal as u16), f);
    }
    let current = measure(
        None,
        published,
        &call.outputs[0].descriptor,
        schemas,
        &mut facts.additional_demand,
    )?;
    facts.published_footprints.insert((node, 0), current);
    // This seeds the scope, not a candidate materialization permit. The
    // existing bounded kernel preflight supplies/refines the candidate before
    // its first clone, draft, finalization, or publication.
    facts
        .resolved_footprints
        .insert((node, PortDirection::Output, 0), current);
    for (ordinal, output) in call.outputs.iter().enumerate() {
        if let RegionAccessPlan::Deferred(policy) = output.region {
            let region = selected_region(policy, inputs, &output.value, facts)?;
            facts
                .resolved_regions
                .insert((node, ordinal as u16), region);
        }
    }
    Ok(())
}

fn selected_count(
    value: ResidentValueRef<'_>,
    work: &mut ResourceDemand,
) -> Result<u64, MemoryPlanError> {
    match value {
        ResidentValueRef::Bool(values) => {
            work.work.compute = add(work.work.compute, 2 * values.len() as u64)?;
            check_measurement(CurrentMemoryFootprint::default(), *work)?;
            if values.iter().any(|v| *v > 1) {
                return Err(MemoryPlanError::DescriptorMismatch);
            }
            Ok(values.iter().filter(|v| **v != 0).count() as u64)
        }
        ResidentValueRef::Snapshot([Some(value)]) => match value.data() {
            ValueData::Matrix(matrix) => match matrix.elements() {
                mech_core::snapshot::SequenceView::Bool(values) => {
                    work.work.compute = add(work.work.compute, values.len() as u64)?;
                    check_measurement(CurrentMemoryFootprint::default(), *work)?;
                    Ok(values.iter().filter(|v| **v).count() as u64)
                }
                values => Ok(values.len() as u64),
            },
            _ => Ok(1),
        },
        value => Ok(value.len() as u64),
    }
}

fn selected_region(
    policy: RegionPolicy,
    inputs: &[ResidentValueRef<'_>],
    output: &mech_core::ValueLayoutPlan,
    facts: &mut TurnMemoryFacts,
) -> Result<RegionAccessPlan, MemoryPlanError> {
    if policy == RegionPolicy::WholeValue {
        return Ok(RegionAccessPlan::WholeValue);
    }
    if policy == RegionPolicy::CollectionEntry {
        return Ok(RegionAccessPlan::CollectionEntry {
            key_bytes: facts
                .resolved_footprints
                .iter()
                .filter(|((_, direction, _), _)| *direction == PortDirection::Input)
                .next_back()
                .map_or(0, |(_, f)| f.encoded_bytes),
        });
    }
    // Indexed RMW's validated port order is base, source, selector(s).
    let selector = inputs
        .last()
        .ok_or(MemoryPlanError::DescriptorArityMismatch)?;
    let mut selected = selected_count(*selector, &mut facts.additional_demand)?;
    match policy {
        RegionPolicy::RectangularRegion if inputs.len() >= 4 => {
            selected = selected
                .checked_mul(selected_count(
                    inputs[inputs.len() - 2],
                    &mut facts.additional_demand,
                )?)
                .ok_or(MemoryPlanError::TargetAddressOverflow)?;
        }
        RegionPolicy::IndexedAxis { axis } => {
            for (ordinal, extent) in output.axes.iter().enumerate() {
                if ordinal != usize::from(axis) {
                    selected = selected
                        .checked_mul(extent.current)
                        .ok_or(MemoryPlanError::TargetAddressOverflow)?;
                }
            }
        }
        _ => {}
    }
    Ok(RegionAccessPlan::Gather {
        selected_elements: selected,
        index_bytes: selected
            .checked_mul(8)
            .ok_or(MemoryPlanError::TargetAddressOverflow)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_core::snapshot::SnapshotValidationContext;
    use mech_core::{SchemaDraft, SchemaTableBuilder, ValueDataDraft, ValueDraft};

    fn schema(
        body: SchemaBody,
    ) -> (
        mech_core::ResolvedValueDescriptor,
        mech_core::SchemaTable,
        SchemaId,
    ) {
        let schema = SchemaDraft {
            dimension_parameters: Box::new([]),
            body,
        }
        .finalize()
        .unwrap();
        let shape = schema.instantiate_shape(Box::new([])).unwrap();
        let descriptor =
            mech_core::ResolvedValueDescriptor::from_schema(schema.clone(), shape).unwrap();
        let mut builder = SchemaTableBuilder::new();
        let handle = builder.insert(schema).unwrap();
        let built = builder.finish().unwrap();
        let id = built.resolve(handle).unwrap();
        (descriptor, built.into_parts().0, id)
    }

    #[test]
    fn packed_string_measurement_preserves_facts_and_first_denied_prefix() {
        let (descriptor, schemas, id) = schema(SchemaBody::Matrix {
            element: Box::new(SchemaBody::String),
            dimensions: Box::new([DimensionExpr::Constant(1), DimensionExpr::Constant(4)]),
        });
        let cells = ["", "10", "é", "longer"].map(|s| ValueDataDraft::String(s.into()));
        let values = [Some(
            ValueDraft {
                schema: id,
                shape_values: Box::new([]),
                data: ValueDataDraft::Matrix(cells.into()),
            }
            .finalize(&SnapshotValidationContext::new(&schemas))
            .unwrap(),
        )];
        for max_nodes in 0..=8 {
            let limits = mech_core::MemoryBudgetLimits {
                max_retained_nodes: Some(max_nodes),
                ..Default::default()
            };
            let mut observed = ResourceDemand::default();
            let mut expected = ResourceDemand::default();
            let measure = |work: &mut ResourceDemand, check: &mut ResidentMeasurementCheck| {
                footprint_with_check(
                    ResidentValueRef::Snapshot(&values),
                    &descriptor,
                    &schemas,
                    work,
                    check,
                )
            };
            let actual = measure(&mut observed, &mut ResidentMeasurementCheck(limits));
            let incremental = footprint_with_check(
                ResidentValueRef::Snapshot(&values),
                &descriptor,
                &schemas,
                &mut expected,
                &mut |footprint, work| check_measurement_with_limits(footprint, work, limits),
            );
            assert_eq!(actual, incremental);
            assert_eq!(observed, expected);
        }
    }

    #[test]
    fn live_snapshot_contract_checks_schema_identity_and_dimension_lifetime() {
        let (descriptor, schemas, _) = schema(SchemaBody::String);
        let (_, other, id) = schema(SchemaBody::Bool);
        let wrong = ValueDraft {
            schema: id,
            shape_values: Box::new([]),
            data: ValueDataDraft::Bool(true),
        }
        .finalize(&SnapshotValidationContext::new(&other))
        .unwrap();
        assert!(matches!(
            footprint(
                ResidentValueRef::Snapshot(&[Some(wrong.clone())]),
                &descriptor,
                &schemas,
                &mut ResourceDemand::default()
            ),
            Err(MemoryPlanError::DescriptorMismatch)
        ));
        #[cfg(all(
            feature = "native-artifact",
            any(
                feature = "pure_text",
                feature = "map_ops",
                feature = "sequence_buffers"
            )
        ))]
        {
            assert_eq!(id, SchemaId::new(0));
            assert!(matches!(
                footprint_with_schema_check(
                    ResidentValueRef::Snapshot(&[Some(wrong)]),
                    &descriptor,
                    schemas.entry(id).unwrap(),
                    &mut ResourceDemand::default(),
                    &mut check_measurement,
                ),
                Err(MemoryPlanError::DescriptorMismatch)
            ));
        }
        for (lifetime, allowed) in [
            (mech_core::DimensionLifetime::Activation, false),
            (mech_core::DimensionLifetime::Turn, true),
        ] {
            let parameter = mech_core::DimensionParameterId::new(0);
            let schema = SchemaDraft {
                body: SchemaBody::Table {
                    columns: vec![mech_core::SchemaField {
                        name: "a".into(),
                        schema: SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W8),
                    }]
                    .into_boxed_slice(),
                    rows: mech_core::CardinalitySpec::Exact(mech_core::DimensionExpr::Parameter(
                        parameter,
                    )),
                },
                dimension_parameters: vec![mech_core::DimensionParameterDeclaration {
                    id: parameter,
                    origin: mech_core::DimensionParameterOrigin::Explicit,
                    lifetime,
                    lower_bound: mech_core::DimensionExpr::Constant(0),
                    upper_bound: None,
                }]
                .into_boxed_slice(),
            }
            .finalize()
            .unwrap();
            let descriptor = mech_core::ResolvedValueDescriptor::from_schema(
                schema.clone(),
                schema
                    .instantiate_shape(vec![1].into_boxed_slice())
                    .unwrap(),
            )
            .unwrap();
            let mut builder = SchemaTableBuilder::new();
            let handle = builder.insert(schema).unwrap();
            let built = builder.finish().unwrap();
            let id = built.resolve(handle).unwrap();
            let (schemas, _) = built.into_parts();
            let value = ValueDraft {
                schema: id,
                shape_values: vec![2].into_boxed_slice(),
                data: ValueDataDraft::Table(
                    vec![mech_core::snapshot::TableColumnDraft {
                        name: "a".into(),
                        values: vec![ValueDataDraft::U8(1), ValueDataDraft::U8(2)]
                            .into_boxed_slice(),
                    }]
                    .into_boxed_slice(),
                ),
            }
            .finalize(&SnapshotValidationContext::new(&schemas))
            .unwrap();
            let result = footprint(
                ResidentValueRef::Snapshot(&[Some(value)]),
                &descriptor,
                &schemas,
                &mut ResourceDemand::default(),
            );
            if allowed {
                assert_eq!(result.unwrap().logical_elements, 2);
            } else {
                assert!(matches!(result, Err(MemoryPlanError::DescriptorMismatch)));
            }
        }
    }

    #[test]
    fn live_string_measurements_follow_growth_shrinkage_and_retained_capacity() {
        let (descriptor, schemas, _) = schema(SchemaBody::String);
        let mut value = [String::new()];
        for text in ["abc".to_owned(), "x".repeat(1024), "z".to_owned()] {
            value[0].clear();
            value[0].push_str(&text);
            let measured = footprint(
                ResidentValueRef::String(&value),
                &descriptor,
                &schemas,
                &mut ResourceDemand::default(),
            )
            .unwrap();
            assert_eq!(measured.logical_elements, 1);
            assert_eq!(measured.payload_bytes, value[0].capacity() as u64);
            assert_eq!(measured.encoded_bytes, text.len() as u64 + 8);
        }
    }

    #[test]
    fn unpublished_snapshot_lanes_have_no_logical_elements_or_payload() {
        for (rows, columns) in [(0, 3), (2, 0), (0, 0), (2, 3)] {
            let (descriptor, schemas, id) = schema(SchemaBody::Matrix {
                element: Box::new(SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W8)),
                dimensions: vec![
                    mech_core::DimensionExpr::Constant(rows),
                    mech_core::DimensionExpr::Constant(columns),
                ]
                .into_boxed_slice(),
            });
            let empty_lane = [None];
            let unpublished = footprint(
                ResidentValueRef::Snapshot(&empty_lane),
                &descriptor,
                &schemas,
                &mut ResourceDemand::default(),
            )
            .unwrap();
            assert_eq!(unpublished.logical_elements, 0, "{rows}x{columns}");
            assert_eq!(unpublished.payload_bytes, 0);
            assert_eq!(unpublished.encoded_bytes, 0);
            assert_eq!(unpublished.retained_nodes, 0);
            let published = ValueDraft {
                schema: id,
                shape_values: Box::new([]),
                data: ValueDataDraft::Matrix(
                    (0..rows * columns)
                        .map(|_| ValueDataDraft::U8(7))
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                ),
            }
            .finalize(&SnapshotValidationContext::new(&schemas))
            .unwrap();
            let retained = published.retained_footprint(&schemas).unwrap();
            let values = [Some(published)];
            let measured = footprint(
                ResidentValueRef::Snapshot(&values),
                &descriptor,
                &schemas,
                &mut ResourceDemand::default(),
            )
            .unwrap();
            assert_eq!(measured.logical_elements, rows * columns);
            assert_eq!(measured.payload_bytes, retained.retained_bytes);
            assert_eq!(measured.encoded_bytes, retained.encoded_bytes);
            assert_eq!(measured.retained_nodes, retained.node_count);
            assert!(
                measured.payload_bytes > 0,
                "materialized empty values still retain their value object"
            );
        }
    }

    #[test]
    fn live_recursive_snapshot_measurements_match_canonical_retained_footprints() {
        let (descriptor, schemas, id) = schema(SchemaBody::Set {
            element: Box::new(SchemaBody::Tuple(
                vec![SchemaBody::String, SchemaBody::String].into(),
            )),
            cardinality: mech_core::CardinalitySpec::Dynamic { upper_bound: None },
        });
        for (count, length) in [(1, 3), (7, 80), (2, 1)] {
            let value = ValueDraft {
                schema: id,
                shape_values: Box::new([]),
                data: ValueDataDraft::Set(
                    (0..count)
                        .map(|i| {
                            ValueDataDraft::Tuple(
                                vec![
                                    ValueDataDraft::String(format!("{i}")),
                                    ValueDataDraft::String("x".repeat(length)),
                                ]
                                .into(),
                            )
                        })
                        .collect::<Vec<_>>()
                        .into(),
                ),
            }
            .finalize(&SnapshotValidationContext::new(&schemas))
            .unwrap();
            let expected = value.retained_footprint(&schemas).unwrap();
            let values = [Some(value)];
            let measured = footprint(
                ResidentValueRef::Snapshot(&values),
                &descriptor,
                &schemas,
                &mut ResourceDemand::default(),
            )
            .unwrap();
            assert_eq!(measured.logical_elements, count as u64);
            assert_eq!(measured.payload_bytes, expected.retained_bytes);
            assert_eq!(measured.retained_nodes, expected.node_count);
            assert_eq!(measured.encoded_bytes, expected.encoded_bytes);
        }
    }

    #[test]
    fn live_existing_payload_measurement_is_not_output_admission() {
        let (descriptor, schemas, _) = schema(SchemaBody::String);
        let value = ["x".repeat(mech_core::RESIDENT_MAX_BYTES as usize + 1)];
        let measured = footprint(
            ResidentValueRef::String(&value),
            &descriptor,
            &schemas,
            &mut ResourceDemand::default(),
        )
        .unwrap();
        assert_eq!(measured.logical_elements, 1);
        assert_eq!(measured.payload_bytes, value[0].capacity() as u64);
        assert_eq!(measured.encoded_bytes, value[0].len() as u64 + 8);
        assert_eq!(measured.retained_nodes, 1);

        // The same bytes would still be rejected as a prospective output.
        let violations = mech_core::evaluate_call_memory_budget(
            mech_core::MemoryObjectOwner::NodeOutput {
                node: NodeId::new(0),
                port: 0,
            },
            ResourceDemand {
                output_elements: measured.logical_elements,
                retained_nodes: measured.retained_nodes,
                ..ResourceDemand::default()
            },
            measured.payload_bytes,
            0,
            TargetMemoryProfile::current_resident_cpu().unwrap().limits,
        );
        assert!(violations.iter().any(|violation| {
            violation.dimension == mech_core::MemoryBudgetDimension::OutputBytes
        }));
        assert_eq!(value[0].len(), mech_core::RESIDENT_MAX_BYTES as usize + 1);
    }

    #[test]
    fn live_existing_measurement_retains_work_and_retention_guards() {
        use mech_core::{MemoryBudgetDimension, WorkDemand};

        let footprint = CurrentMemoryFootprint {
            logical_elements: mech_core::RESIDENT_MAX_OUTPUT_ELEMENTS + 1,
            payload_bytes: mech_core::RESIDENT_MAX_BYTES + 1,
            retained_nodes: mech_core::RESIDENT_MAX_RETAINED_NODES,
            ..CurrentMemoryFootprint::default()
        };
        let work = ResourceDemand {
            work: WorkDemand {
                compute: mech_core::RESIDENT_MAX_COMPUTE_WORK,
                comparison: mech_core::RESIDENT_MAX_COMPARISON_WORK,
                ..WorkDemand::default()
            },
            ..ResourceDemand::default()
        };
        check_measurement(footprint, work).unwrap();
        for (measured, demand, expected) in [
            (
                CurrentMemoryFootprint {
                    retained_nodes: footprint.retained_nodes + 1,
                    ..footprint
                },
                work,
                MemoryBudgetDimension::RetainedNodes,
            ),
            (
                footprint,
                ResourceDemand {
                    work: WorkDemand {
                        compute: work.work.compute + 1,
                        ..work.work
                    },
                    ..work
                },
                MemoryBudgetDimension::ComputeWork,
            ),
            (
                footprint,
                ResourceDemand {
                    work: WorkDemand {
                        comparison: work.work.comparison + 1,
                        ..work.work
                    },
                    ..work
                },
                MemoryBudgetDimension::ComparisonWork,
            ),
            (
                footprint,
                ResourceDemand {
                    turn_peak_bytes: mech_core::RESIDENT_MAX_BYTES + 1,
                    ..work
                },
                MemoryBudgetDimension::TemporaryBytes,
            ),
        ] {
            assert!(matches!(
                check_measurement(measured, demand),
                Err(MemoryPlanError::TargetLimitExceeded { violation })
                    if violation.dimension == expected
            ));
        }
    }

    #[test]
    fn live_selector_measurement_checks_work_before_traversal() {
        let selector = [1, 0, 1];
        let work = ResourceDemand {
            work: mech_core::WorkDemand {
                compute: mech_core::RESIDENT_MAX_COMPUTE_WORK - 6,
                ..mech_core::WorkDemand::default()
            },
            ..ResourceDemand::default()
        };
        let mut exact = work;
        assert_eq!(
            selected_count(ResidentValueRef::Bool(&selector), &mut exact).unwrap(),
            2
        );
        assert_eq!(exact.work.compute, mech_core::RESIDENT_MAX_COMPUTE_WORK);
        let mut over = work;
        over.work.compute += 1;
        assert!(matches!(
            selected_count(ResidentValueRef::Bool(&selector), &mut over),
            Err(MemoryPlanError::TargetLimitExceeded { violation })
                if violation.dimension == mech_core::MemoryBudgetDimension::ComputeWork
        ));
        assert_eq!(selector, [1, 0, 1]);
    }
}

#[cfg(test)]
mod turn_tests {
    use super::*;
    use crate::memory_planner::{ProgramMemoryPlan, plan_turn_memory};
    use mech_core::{
        AliasPolicy, ChangeDetectionPolicy, DeliveryMode, ExternalInteraction, FloatWidth,
        FunctionValueRepresentation, InputPortLayout, InputPortPolicy,
        OperationContractDeclaration, OutputPortPolicy, ResolvedOperationDescriptor,
        RuntimeFunctionId, SchemaDraft, ShapeRule,
    };

    fn scalar_descriptor(body: SchemaBody) -> mech_core::ResolvedValueDescriptor {
        let schema = SchemaDraft {
            dimension_parameters: Box::new([]),
            body,
        }
        .finalize()
        .unwrap();
        let shape = schema.instantiate_shape(Box::new([])).unwrap();
        mech_core::ResolvedValueDescriptor::from_schema(schema, shape).unwrap()
    }

    fn fixed_numeric_call() -> CallMemoryPlan {
        fixed_numeric_call_with_class(ImplementationMemoryClass::NoAdditionalScratch)
    }

    fn fixed_numeric_call_with_class(
        implementation_memory: ImplementationMemoryClass,
    ) -> CallMemoryPlan {
        let descriptor = scalar_descriptor(SchemaBody::FloatingPoint(FloatWidth::W64));
        let operation = ResolvedOperationDescriptor::from_name(
            "test/fixed-copy",
            OperationContractDeclaration {
                inputs: InputPortLayout::Fixed(
                    vec![InputPortPolicy {
                        access: AccessMode::Read,
                        delivery: DeliveryMode::Signal,
                    }]
                    .into(),
                ),
                outputs: vec![OutputPortPolicy {
                    access: AccessMode::Write,
                    delivery: DeliveryMode::Signal,
                    construction: OutputConstruction::FullWrite {
                        shape: ShapeRule::Declared,
                    },
                    alias: AliasPolicy::NoAlias,
                    change_detection: ChangeDetectionPolicy::ExactScalar,
                }]
                .into(),
                interaction: ExternalInteraction::Pure,
            },
        )
        .unwrap();
        let binding = BoundCall::syntax_directed(
            operation,
            vec![descriptor.clone()].into(),
            vec![descriptor].into(),
            RuntimeFunctionId::from_name("FixedCopy"),
            ExecutionTarget::ResidentCpu,
        )
        .unwrap();
        let target = TargetMemoryProfile::current_resident_cpu().unwrap();
        let storage = mech_core::physical_storage_descriptor(
            FunctionValueRepresentation::F64,
            &target,
            MemoryLifetime::Turn {
                first: MemoryPlanPoint::new(0),
                last: MemoryPlanPoint::new(1),
            },
        );
        let witness = MemoryFootprintWitness::Known(CurrentMemoryFootprint {
            logical_elements: 1,
            ..Default::default()
        });
        plan_call_memory(CallMemoryPlanningRequest {
            bound_call: &binding,
            input_storage: &[storage.clone()],
            output_storage: &[storage],
            input_witnesses: &[witness],
            output_witnesses: &[witness],
            published_output_witnesses: &[witness],
            implementation_memory,
            target: &target,
            regions: &[RegionAccessPlan::WholeValue],
        })
        .unwrap()
    }

    fn fixed_numeric_turn() -> crate::memory_planner::TurnMemoryPlan {
        fixed_numeric_turn_with_class(ImplementationMemoryClass::NoAdditionalScratch)
    }

    fn fixed_numeric_turn_with_class(
        implementation_memory: ImplementationMemoryClass,
    ) -> crate::memory_planner::TurnMemoryPlan {
        let call = fixed_numeric_call_with_class(implementation_memory);
        assert!(has_invariant_memory_facts(&call));
        let node = NodeId::new(0);
        let program = ProgramMemoryPlan {
            call_nodes: vec![node].into(),
            calls: vec![call.clone()].into(),
            allocations: call.allocations.clone(),
            budget_limits: call.target.limits,
            ..Default::default()
        };
        let mut schemas = mech_core::SchemaTableBuilder::new();
        schemas
            .insert(call.inputs[0].descriptor.schema().clone())
            .unwrap();
        let schemas = schemas.finish().unwrap().into_parts().0;
        let values = [0.0];
        let facts = facts(
            &call,
            node,
            &[ResidentValueRef::F64(&values)],
            ResidentValueRef::F64(&values),
            &schemas,
        )
        .unwrap();
        plan_turn_memory(&program, node, &facts).unwrap()
    }

    #[test]
    fn fixed_canonical_fallback_caches_scratch_without_weakening_admission() {
        use crate::memory_planner::{apply_observed_turn_demand, try_admit_fixed_turn_memory};
        let plan = fixed_numeric_turn_with_class(ImplementationMemoryClass::CanonicalFinalize);
        assert_eq!(
            plan.call.as_ref().unwrap().implementation_memory,
            ImplementationMemoryClass::CanonicalFinalize
        );
        assert!(plan.allocations.iter().any(|allocation| {
            allocation.role == mech_core::AllocationRole::ConstructionWorkspace
                && allocation.capacity_bytes > 0
                && plan.arenas.iter().any(|arena| {
                    arena.id == allocation.placement.arena
                        && arena.backing == mech_core::ArenaBackingKind::ReservationOnlyWorkspace
                })
        }));
        for work in [0, 1, mech_core::RESIDENT_MAX_COMPUTE_WORK + 1] {
            let observed = ResourceDemand {
                work: mech_core::WorkDemand {
                    compute: work,
                    ..Default::default()
                },
                ..Default::default()
            };
            let cached = try_admit_fixed_turn_memory(&plan, observed, None);
            let complete = apply_observed_turn_demand(plan.clone(), observed, None);
            match (cached, complete) {
                (Ok(Some(demand)), Ok(complete)) => {
                    assert_eq!(demand, complete.demand);
                    assert_eq!(plan.allocations, complete.allocations);
                }
                (Err(MemoryPlanError::TargetLimitExceeded { violation }), Ok(complete)) => {
                    assert_eq!(complete.budget_violations.first(), Some(&violation));
                    assert_eq!(plan.allocations, complete.allocations);
                }
                (Err(cached), Err(complete)) => assert_eq!(cached, complete),
                pair => panic!("fixed and complete admission disagree: {pair:?}"),
            }
        }
        let mut variable = plan.call.unwrap();
        variable.outputs[0].value.payload.current_bytes = 1;
        assert!(!has_invariant_memory_facts(&variable));
    }

    #[test]
    fn cached_numeric_plan_is_still_subject_to_concrete_kernel_admission() {
        let cached = std::sync::Arc::new(fixed_numeric_turn());
        let before = (*cached).clone();
        for amount in [1, mech_core::RESIDENT_MAX_COMPUTE_WORK + 1] {
            let accepted = crate::resident::budget::with_resident_turn_plan(cached.clone(), || {
                crate::resident::budget::PreparedKernel::new((), {
                    let mut cost = crate::resident::budget::KernelCostEstimate::default();
                    cost.set_compute_work(amount).unwrap();
                    cost
                })
                .admit()
                .is_ok()
            });
            assert_eq!(accepted, amount == 1);
        }
        assert_eq!(*cached, before);
    }

    #[test]
    fn fixed_admission_matches_full_reconciliation_for_every_budget_dimension() {
        use crate::memory_planner::{apply_observed_turn_demand, try_admit_fixed_turn_memory};
        let mut base = fixed_numeric_turn();
        base.facts.additional_demand.work.compute = 17;
        // Re-derive once so the base includes the additional measurement work.
        base = apply_observed_turn_demand(base, ResourceDemand::default(), None).unwrap();
        for amount in [0, 1, 1 << 40, u64::MAX] {
            let demands = [
                ResourceDemand {
                    work: mech_core::WorkDemand {
                        compute: amount,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ResourceDemand {
                    work: mech_core::WorkDemand {
                        comparison: amount,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ResourceDemand {
                    work: mech_core::WorkDemand {
                        canonicalization: amount,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ResourceDemand {
                    work: mech_core::WorkDemand {
                        scalar_instructions: amount,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ResourceDemand {
                    turn_peak_bytes: amount,
                    ..Default::default()
                },
                ResourceDemand {
                    cloned_bytes: amount,
                    ..Default::default()
                },
                ResourceDemand {
                    retained_nodes: amount,
                    ..Default::default()
                },
                ResourceDemand {
                    transfer_bytes: amount,
                    ..Default::default()
                },
                ResourceDemand {
                    storage_bindings: u32::try_from(amount).unwrap_or(u32::MAX),
                    ..Default::default()
                },
            ];
            for demand in demands {
                let full = apply_observed_turn_demand(base.clone(), demand, None);
                let fast = try_admit_fixed_turn_memory(&base, demand, None);
                let full_admitted = full
                    .as_ref()
                    .is_ok_and(|plan| plan.budget_violations.is_empty());
                assert_eq!(
                    fast.as_ref().is_ok_and(Option::is_some),
                    full_admitted,
                    "{demand:?}"
                );
                if let Ok(Some(admitted)) = fast {
                    assert_eq!(admitted, full.unwrap().demand);
                }
            }
        }
    }

    #[test]
    fn fixed_admission_reuses_only_unchanged_output_and_transaction_extents() {
        use crate::memory_planner::{apply_observed_turn_demand, try_admit_fixed_turn_memory};
        let base = fixed_numeric_turn();
        let demand = ResourceDemand {
            persistent_bytes: 8,
            output_elements: 1,
            ..Default::default()
        };
        let full = apply_observed_turn_demand(base.clone(), demand, None).unwrap();
        assert_eq!(
            try_admit_fixed_turn_memory(&base, demand, None).unwrap(),
            Some(full.demand)
        );
        assert_eq!(base.allocations, full.allocations);
        assert_eq!(base.arenas, full.arenas);
        assert_eq!(base.transactions, full.transactions);
        for changed in [
            ResourceDemand {
                persistent_bytes: 16,
                output_elements: 2,
                ..Default::default()
            },
            ResourceDemand {
                retained_nodes: 1,
                ..demand
            },
            ResourceDemand {
                persistent_bytes: 9,
                ..demand
            },
        ] {
            assert_eq!(
                try_admit_fixed_turn_memory(&base, changed, None).unwrap(),
                None
            );
        }
        let final_output = CurrentMemoryFootprint {
            logical_elements: 1,
            fixed_bytes: 8,
            ..Default::default()
        };
        let full = apply_observed_turn_demand(base.clone(), demand, Some(final_output)).unwrap();
        assert_eq!(
            try_admit_fixed_turn_memory(&base, demand, Some(final_output)).unwrap(),
            Some(full.demand)
        );
        assert_eq!(
            try_admit_fixed_turn_memory(
                &base,
                demand,
                Some(CurrentMemoryFootprint {
                    payload_bytes: 1,
                    ..final_output
                })
            )
            .unwrap(),
            None
        );
        let mut undersized = base.clone();
        for allocation in undersized
            .allocations
            .iter_mut()
            .filter(|a| a.role == mech_core::AllocationRole::TransactionStage)
        {
            allocation.current_bytes = 0;
            allocation.capacity_bytes = 0;
        }
        assert_eq!(
            try_admit_fixed_turn_memory(&undersized, demand, None).unwrap(),
            None
        );
        let mut bounded = base;
        bounded.budget_limits.max_output_bytes = Some(7);
        assert!(try_admit_fixed_turn_memory(&bounded, demand, None).is_err());
    }

    #[test]
    fn cache_eligibility_accepts_fixed_ordinal_lists_but_not_masks_or_payloads() {
        use mech_core::{FloatWidth, PlannedSlotKind, ScalarMemoryKind, StorageLayoutClass};
        let call = fixed_numeric_call();
        let mut selector = call.clone();
        selector.output_regions[0] = RegionAccessPlan::Deferred(RegionPolicy::WholeValue);
        assert!(has_invariant_memory_facts(&selector));
        for region in [
            RegionPolicy::IndexedAxis { axis: 0 },
            RegionPolicy::SingleElement,
        ] {
            selector.output_regions[0] = RegionAccessPlan::Deferred(region);
            for kind in [
                ScalarMemoryKind::Index,
                ScalarMemoryKind::Floating(FloatWidth::W64),
            ] {
                let slot = PlannedSlotKind::FixedScalar(kind);
                for storage in [
                    StorageLayoutClass::Scalar { slot },
                    StorageLayoutClass::DenseColumnMajor { slot },
                ] {
                    selector.inputs[0].value.storage = storage;
                    assert!(has_invariant_memory_facts(&selector));
                }
            }
            for slot in [
                PlannedSlotKind::FixedScalar(ScalarMemoryKind::Bool),
                PlannedSlotKind::StringHeader,
                PlannedSlotKind::CanonicalValueHandle,
            ] {
                for storage in [
                    StorageLayoutClass::Scalar { slot },
                    StorageLayoutClass::DenseColumnMajor { slot },
                ] {
                    selector.inputs[0].value.storage = storage;
                    assert!(!has_invariant_memory_facts(&selector));
                }
            }
        }
        let mut rectangle = call.clone();
        rectangle.inputs = vec![call.inputs[0].clone(); 4].into();
        rectangle.output_regions[0] = RegionAccessPlan::Deferred(RegionPolicy::RectangularRegion);
        assert!(has_invariant_memory_facts(&rectangle));
        for index in [2, 3] {
            let mut masked = rectangle.clone();
            masked.inputs[index].value.storage = StorageLayoutClass::Scalar {
                slot: PlannedSlotKind::FixedScalar(ScalarMemoryKind::Bool),
            };
            assert!(!has_invariant_memory_facts(&masked));
        }
        let mut scratch = call.clone();
        scratch.implementation_memory = ImplementationMemoryClass::CloneInput { input: 0 };
        assert!(!has_invariant_memory_facts(&scratch));
        for slot in [
            PlannedSlotKind::StringHeader,
            PlannedSlotKind::CanonicalValueHandle,
        ] {
            let mut payload = call.clone();
            payload.inputs[0].value.storage = StorageLayoutClass::Scalar { slot };
            assert!(!has_invariant_memory_facts(&payload));
        }
    }

    #[test]
    fn one_program_replans_distinct_live_and_candidate_payloads_across_turns() {
        let descriptor = scalar_descriptor(SchemaBody::String);
        let operation = ResolvedOperationDescriptor::from_name(
            "test/live-copy",
            OperationContractDeclaration {
                inputs: InputPortLayout::Fixed(
                    vec![InputPortPolicy {
                        access: AccessMode::Read,
                        delivery: DeliveryMode::Signal,
                    }]
                    .into(),
                ),
                outputs: vec![OutputPortPolicy {
                    access: AccessMode::Write,
                    delivery: DeliveryMode::Signal,
                    construction: OutputConstruction::FullWrite {
                        shape: ShapeRule::Declared,
                    },
                    alias: AliasPolicy::NoAlias,
                    change_detection: ChangeDetectionPolicy::SemanticHash,
                }]
                .into(),
                interaction: ExternalInteraction::Pure,
            },
        )
        .unwrap();
        let binding = BoundCall::syntax_directed(
            operation,
            vec![descriptor.clone()].into(),
            vec![descriptor.clone()].into(),
            RuntimeFunctionId::from_name("LiveCopy"),
            ExecutionTarget::ResidentCpu,
        )
        .unwrap();
        let target = TargetMemoryProfile::current_resident_cpu().unwrap();
        let storage = mech_core::physical_storage_descriptor(
            FunctionValueRepresentation::String,
            &target,
            MemoryLifetime::Turn {
                first: MemoryPlanPoint::new(0),
                last: MemoryPlanPoint::new(1),
            },
        );
        let deferred = MemoryFootprintWitness::Deferred(mech_core::MemoryWitnessStage::Turn);
        let call = plan_call_memory(CallMemoryPlanningRequest {
            bound_call: &binding,
            input_storage: &[storage.clone()],
            output_storage: &[storage],
            input_witnesses: &[deferred],
            output_witnesses: &[deferred],
            published_output_witnesses: &[deferred],
            implementation_memory: ImplementationMemoryClass::CloneInput { input: 0 },
            target: &target,
            regions: &[RegionAccessPlan::WholeValue],
        })
        .unwrap();
        let node = NodeId::new(0);
        let program = ProgramMemoryPlan {
            call_nodes: vec![node].into(),
            calls: vec![call.clone()].into(),
            allocations: call.allocations.clone(),
            budget_limits: target.limits,
            ..ProgramMemoryPlan::default()
        };
        let mut schemas = mech_core::SchemaTableBuilder::new();
        schemas.insert(descriptor.schema().clone()).unwrap();
        let schemas = schemas.finish().unwrap().into_parts().0;
        let mut published = [String::new()];
        for length in [3, 40_000, 5] {
            let input = ["x".repeat(length)];
            let mut facts = facts(
                &call,
                node,
                &[ResidentValueRef::String(&input)],
                ResidentValueRef::String(&published),
                &schemas,
            )
            .unwrap();
            let candidate = facts.resolved_footprints[&(node, PortDirection::Input, 0)];
            let provisional = plan_turn_memory(&program, node, &facts).unwrap();
            let candidate_bytes = target.primitives.string_header.bytes + candidate.payload_bytes;
            let admitted = crate::memory_planner::apply_observed_turn_demand(
                provisional,
                ResourceDemand {
                    persistent_bytes: candidate_bytes,
                    output_elements: 1,
                    retained_nodes: candidate.retained_nodes,
                    ..ResourceDemand::default()
                },
                Some(CurrentMemoryFootprint {
                    fixed_bytes: target.primitives.string_header.bytes,
                    ..candidate
                }),
            )
            .unwrap();
            assert!(
                admitted.budget_violations.is_empty(),
                "a legal shrink must not retain provisional same-old-value violations"
            );
            // Identity copy's candidate is a borrowed, exact projection.
            facts
                .resolved_footprints
                .insert((node, PortDirection::Output, 0), candidate);
            let turn = plan_turn_memory(&program, node, &facts).unwrap();
            let scoped = turn.call.as_ref().unwrap();
            assert_eq!(
                scoped.inputs[0].value.payload.current_bytes,
                input[0].capacity() as u64
            );
            assert_eq!(
                scoped.outputs[0].value.payload.current_bytes,
                input[0].capacity() as u64
            );
            assert_eq!(
                turn.facts.published_footprints[&(node, 0)].encoded_bytes,
                published[0].len() as u64 + 8
            );
            let comparison = mech_core::publication_comparison_work(
                turn.facts.published_footprints[&(node, 0)],
                candidate,
            )
            .unwrap();
            assert_eq!(scoped.demand.work.comparison, comparison);
            let scratch = turn
                .allocations
                .iter()
                .find(|a| matches!(a.owner, mech_core::MemoryObjectOwner::NodeScratch { .. }))
                .unwrap();
            assert_eq!(
                scratch.current_bytes,
                target.primitives.string_header.bytes + input[0].capacity() as u64
            );
            assert!(turn.budget_violations.is_empty());
            published = input;
        }
        assert!(
            program.calls[0].deferred_witnesses.len() == 2,
            "turn facts must not mutate the immutable program template"
        );
    }
}
