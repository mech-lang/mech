//! Ordinary lexicographic sorting of aligned rank-two sequences.
//!
//! Primary keys retain exact U64 identity. Secondary keys use the core
//! canonical String relation; original canonical ordinals break complete
//! ties. Returned positions are one-based and refer to canonical row-major
//! input order independently of either input's physical storage.
use crate::*;
use core::cmp::Ordering;
use mech_core::snapshot::SequenceView;
use std::sync::LazyLock;

pub(crate) fn invalid(message: &'static str) -> MechError {
    MechError::new(
        GenericError {
            msg: message.into(),
        },
        None,
    )
    .with_compiler_loc()
}

pub(crate) const NAME: &str = "sequence/sort-indices";
#[cfg(feature = "semantic-compiler")]
const VALUE_RUNTIME: &str = "SequenceValueSortIndices";
pub(crate) const TABLE_NAME: &str = "table/sort-indices";
static CONTRACT: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| mech_core::maintained_operation_contract(NAME, 4, true).unwrap());
pub(crate) fn contract() -> &'static OperationContractDeclaration {
    &CONTRACT
}

static TABLE_CONTRACT: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| mech_core::maintained_operation_contract(TABLE_NAME, 2, true).unwrap());
pub(crate) fn contract_for(arity: usize) -> &'static OperationContractDeclaration {
    if arity == 2 {
        &TABLE_CONTRACT
    } else {
        contract()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Direction {
    Ascending,
    Descending,
}
impl Direction {
    pub(crate) fn parse(value: &str) -> MResult<Self> {
        match value {
            "asc" => Ok(Self::Ascending),
            "desc" => Ok(Self::Descending),
            _ => Err(invalid("sort order must be exactly asc or desc")),
        }
    }
    fn apply(self, order: Ordering) -> Ordering {
        match self {
            Self::Ascending => order,
            Self::Descending => order.reverse(),
        }
    }
}

pub(crate) fn matrix_element(body: &SchemaBody, expected: &SchemaBody) -> bool {
    matches!(body, SchemaBody::Matrix { element, dimensions }
        if element.as_ref() == expected && dimensions.len() == 2)
}

pub(crate) fn canonical_u64s(value: &Value) -> MResult<&[u64]> {
    let ValueData::Matrix(matrix) = value.data() else {
        return Err(invalid("primary sort keys require a rank-two U64 matrix"));
    };
    let SequenceView::U64(values) = matrix.elements() else {
        return Err(invalid("primary sort keys require exact U64 elements"));
    };
    Ok(values)
}

pub(crate) fn canonical_strings(value: &Value) -> MResult<&[Box<str>]> {
    let ValueData::Matrix(matrix) = value.data() else {
        return Err(invalid(
            "secondary sort keys require a rank-two String matrix",
        ));
    };
    let SequenceView::String(values) = matrix.elements() else {
        return Err(invalid("secondary sort keys require String elements"));
    };
    Ok(values)
}

// The grouping path makes at most two scans of seven-byte keys, with at
// most sixteen probes per key. From 512 elements onward the margin between
// the heap's three comparisons per element per level and the eight charged
// below covers those scans, sorting at most n/4 groups, and unpacking.
/// Work bound for the explicit binary heap below. Every comparison has two
/// scalar U64 comparisons at most, one canonical String comparison at most,
/// and one ordinal comparison. Each heap level makes at most two comparator
/// calls. The bound includes heap construction, extraction, metadata passes,
/// key population, and conversion to one-based result positions.
pub(crate) fn sorting_work(count: usize, maximum_key_bytes: usize) -> MResult<u64> {
    let n = u64::try_from(count).map_err(|_| invalid("sort length exceeds u64"))?;
    let bytes = u64::try_from(maximum_key_bytes)
        .map_err(|_| invalid("String key length exceeds u64"))?
        .max(1);
    let levels = u64::from(count.max(1).ilog2()) + 1;
    n.checked_mul(levels)
        .and_then(|value| value.checked_mul(8))
        .and_then(|value| value.checked_add(n.checked_mul(8)?))
        .and_then(|value| value.checked_mul(bytes.checked_add(4)?))
        .ok_or_else(|| invalid("sort comparison work exceeds u64"))
}

/// Sort into the canonical one-based Index buffer. Every ordinal originates
/// from this slice, so it can index a Rust slice and its successor fits a U64.
pub(crate) fn sort_indices<'a>(
    positions: &mut [u64],
    primary: &[u64],
    primary_order: Direction,
    secondary: impl Fn(usize) -> &'a str,
    secondary_order: Direction,
) {
    debug_assert_eq!(positions.len(), primary.len());
    if positions.len() <= 1 {
        positions.fill(1);
        return;
    }
    let ordinal_bits = u64::BITS - ((positions.len() - 1) as u64).leading_zeros();
    let key_bytes = ((u64::BITS - ordinal_bits) / 9) as usize;
    if key_bytes > 0 && primary.iter().all(|value| *value == primary[0]) {
        if grouped::sort(positions, &secondary, secondary_order).is_some() {
            return;
        }
        // Nine bits encode each UTF-8 byte plus an end marker. The low
        // bits hold the original ordinal, preserving stable ties in either order.
        let all_fit = positions.iter_mut().enumerate().all(|(ordinal, slot)| {
            let Some(key) = super::short_string_key::pack(secondary(ordinal), key_bytes) else {
                return false;
            };
            let key = match secondary_order {
                Direction::Ascending => key,
                Direction::Descending => !key,
            };
            *slot = (key << ordinal_bits) | ordinal as u64;
            true
        });
        if all_fit {
            heap_sort(positions, |left, right| left.cmp(&right));
            let ordinal_mask = u64::MAX >> (u64::BITS - ordinal_bits);
            for slot in positions {
                *slot = (*slot & ordinal_mask) + 1;
            }
            return;
        }
    }
    for (ordinal, slot) in positions.iter_mut().enumerate() {
        *slot = ordinal as u64;
    }
    let compare = |left: u64, right: u64| {
        let (left, right) = (left as usize, right as usize);
        primary_order
            .apply(primary[left].cmp(&primary[right]))
            .then_with(|| {
                secondary_order.apply(secondary(left).as_bytes().cmp(secondary(right).as_bytes()))
            })
            .then_with(|| left.cmp(&right))
    };
    heap_sort(positions, compare);
    for slot in positions {
        *slot += 1;
    }
}

mod grouped;
pub(crate) mod table;

fn heap_sort(positions: &mut [u64], compare: impl Fn(u64, u64) -> Ordering) {
    fn sift_down(
        values: &mut [u64],
        mut root: usize,
        end: usize,
        compare: &impl Fn(u64, u64) -> Ordering,
    ) {
        loop {
            let Some(mut child) = root.checked_mul(2).and_then(|value| value.checked_add(1)) else {
                return;
            };
            if child >= end {
                return;
            }
            if child + 1 < end && compare(values[child], values[child + 1]).is_lt() {
                child += 1;
            }
            if !compare(values[root], values[child]).is_lt() {
                return;
            }
            values.swap(root, child);
            root = child;
        }
    }
    for root in (0..positions.len() / 2).rev() {
        let end = positions.len();
        sift_down(positions, root, end, &compare);
    }
    for end in (1..positions.len()).rev() {
        positions.swap(0, end);
        sift_down(positions, 0, end, &compare);
    }
}

pub(crate) fn index_footprint(
    count: u64,
    shape_parameters: usize,
) -> MResult<mech_core::snapshot::ValueFootprint> {
    mech_core::snapshot::prospective_u64_matrix_footprint(count, shape_parameters)
        .map_err(|_| invalid("sort result footprint exceeds u64"))
}

fn element_count(cell: &ValueCell) -> MResult<u64> {
    let descriptor = cell.resolved_descriptor()?;
    let extents = descriptor.current_extents()?;
    let [rows, columns] = extents.as_ref() else {
        return Err(invalid("sort keys require rank-two matrices"));
    };
    rows.checked_mul(*columns)
        .ok_or_else(|| invalid("sort length exceeds u64"))
}

pub(crate) fn value_schemas(
    source: &SchemaBody,
    direction: &SchemaBody,
    output: &SchemaBody,
) -> bool {
    matches!(source, SchemaBody::Matrix {element,dimensions} if dimensions.len()==2 &&
        matches!(element.as_ref(), SchemaBody::UnsignedInteger(_) | SchemaBody::SignedInteger(_) | SchemaBody::IntegerInterval(_)
            | SchemaBody::FloatingPoint(_) | SchemaBody::Rational64 | SchemaBody::Index | SchemaBody::String))
        && direction == &mech_core::sort_order_schema()
        && matrix_element(output, &SchemaBody::Index)
        && matches!(output, SchemaBody::Matrix {dimensions,..} if dimensions[0]==DimensionExpr::Constant(1))
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum SortMode {
    Legacy,
    Table,
    Values,
}
fn validate_binary(output: &ValueCell, inputs: &[ValueCell], mode: SortMode) -> MResult<()> {
    if let [source, by] = inputs {
        let schemas = if mode == SortMode::Table {
            table::schemas
        } else {
            value_schemas
        };
        if schemas(
            &source.closed_schema_body()?,
            &by.closed_schema_body()?,
            &output.closed_schema_body()?,
        ) && output.requires_canonical_output_builder()?
        {
            return Ok(());
        }
    }
    Err(invalid("inputs do not satisfy the sort signature"))
}
fn validate_table(output: &ValueCell, inputs: &[ValueCell]) -> MResult<()> {
    validate_binary(output, inputs, SortMode::Table)
}
fn validate_values(output: &ValueCell, inputs: &[ValueCell]) -> MResult<()> {
    validate_binary(output, inputs, SortMode::Values)
}

pub(crate) enum SortValues<'a> {
    Canonical(SequenceView<'a>),
    #[cfg(feature = "resident-artifact")]
    Floats(&'a [f64]),
    #[cfg(feature = "resident-artifact")]
    Text(&'a [String]),
}
impl SortValues<'_> {
    pub(crate) fn len(&self) -> usize {
        match self {
            Self::Canonical(v) => v.len(),
            #[cfg(feature = "resident-artifact")]
            Self::Floats(v) => v.len(),
            #[cfg(feature = "resident-artifact")]
            Self::Text(v) => v.len(),
        }
    }
    pub(crate) fn width(&self) -> MResult<usize> {
        match self {
            Self::Canonical(v) => table::column_width(*v),
            #[cfg(feature = "resident-artifact")]
            Self::Floats(_) => Ok(1),
            #[cfg(feature = "resident-artifact")]
            Self::Text(v) => Ok(v.iter().map(String::len).max().unwrap_or(0).max(1)),
        }
    }
    pub(crate) fn sort(&self, positions: &mut [u64], direction: Direction) {
        if let Self::Canonical(SequenceView::U64(values) | SequenceView::Index(values)) = self {
            sort_unsigned_values(positions, values, direction);
            return;
        }
        for (i, p) in positions.iter_mut().enumerate() {
            *p = i as u64 + 1;
        }
        heap_sort(positions, |a, b| {
            let (i, j) = ((a - 1) as usize, (b - 1) as usize);
            let ordering = match self {
                Self::Canonical(v) => table::compare(*v, i, j),
                #[cfg(feature = "resident-artifact")]
                Self::Floats(v) => table::float_order(v[i], v[j]),
                #[cfg(feature = "resident-artifact")]
                Self::Text(v) => v[i].cmp(&v[j]),
            };
            direction.apply(ordering).then_with(|| a.cmp(&b))
        });
    }
}
/// Reuse the output words for the key and original ordinal whenever the
/// live key span fits. Its low bits make duplicate keys stable in both orders.
fn sort_unsigned_values(positions: &mut [u64], values: &[u64], direction: Direction) {
    debug_assert_eq!(positions.len(), values.len());
    if positions.len() <= 1 {
        positions.fill(1);
        return;
    }
    if positions.len() >= 128 {
        let (min, max) = values.iter().fold((u64::MAX, 0), |(min, max), &key| {
            (min.min(key), max.max(key))
        });
        let ordinal_bits = u64::BITS - ((positions.len() - 1) as u64).leading_zeros();
        let span = max - min;
        if ordinal_bits < u64::BITS && span <= (u64::MAX >> ordinal_bits) {
            let ordinal_mask = (1u64 << ordinal_bits) - 1;
            if span == 0 {
                for (ordinal, word) in positions.iter_mut().enumerate() {
                    *word = ordinal as u64 + 1;
                }
                return;
            }
            for (ordinal, (word, &key)) in positions.iter_mut().zip(values).enumerate() {
                let key = match direction {
                    Direction::Ascending => key - min,
                    Direction::Descending => max - key,
                };
                *word = (key << ordinal_bits) | ordinal as u64;
            }
            let upper = (span << ordinal_bits) | ordinal_mask;
            radix_sort_words(positions, 1 << (u64::BITS - 1 - upper.leading_zeros()));
            for word in positions {
                *word = (*word & ordinal_mask) + 1;
            }
            return;
        }
    }

    for (ordinal, word) in positions.iter_mut().enumerate() {
        *word = ordinal as u64;
    }
    heap_sort(positions, |a, b| {
        direction
            .apply(values[a as usize].cmp(&values[b as usize]))
            .then_with(|| a.cmp(&b))
    });
    for word in positions {
        *word += 1;
    }
}

/// A binary radix partition uses no buffer beside the output. Recur on the
/// shorter side to bound stack depth. Each of at most 64 bit levels checks
/// each word at most twice and swaps at most half of them. With a minimum
/// width of 128 the existing sorting_work bound covers those visits, the
/// small heaps, and the scans to pack and decode the result.
fn radix_sort_words(mut words: &mut [u64], mut bit: u64) {
    while words.len() > 16 {
        if bit == 0 {
            return;
        }
        let mut lower = 0;
        let mut upper = words.len();
        loop {
            while lower < upper && words[lower] & bit == 0 {
                lower += 1;
            }
            while lower < upper && words[upper - 1] & bit != 0 {
                upper -= 1;
            }
            if lower == upper {
                break;
            }
            words.swap(lower, upper - 1);
            lower += 1;
            upper -= 1;
        }
        bit >>= 1;
        let (low, high) = words.split_at_mut(lower);
        let (shorter, longer) = if low.len() <= high.len() { (low, high) } else { (high, low) };
        radix_sort_words(shorter, bit);
        words = longer;
    }
    heap_sort(words, |a, b| a.cmp(&b));
}

pub(crate) fn enum_direction(value: &Value) -> MResult<Direction> {
    let ValueData::Enum(order) = value.data() else {
        return Err(invalid("expected :asc or :desc"));
    };
    table::direction_from_enum(order)
}

fn validate(output: &ValueCell, inputs: &[ValueCell]) -> MResult<()> {
    let [primary, first_order, secondary, second_order] = inputs else {
        return Err(invalid("sequence/sort-indices requires four inputs"));
    };
    let primary_schema = primary.closed_schema_body()?;
    let secondary_schema = secondary.closed_schema_body()?;
    let output_schema = output.closed_schema_body()?;
    if !matrix_element(
        &primary_schema,
        &SchemaBody::UnsignedInteger(IntegerWidth::W64),
    ) || !matrix_element(&secondary_schema, &SchemaBody::String)
        || first_order.closed_schema_body()? != SchemaBody::String
        || second_order.closed_schema_body()? != SchemaBody::String
        || !matches!(&output_schema, SchemaBody::Matrix { element, dimensions }
            if element.as_ref() == &SchemaBody::Index && dimensions.len() == 2
                && dimensions[0] == DimensionExpr::Constant(1))
        || !output.requires_canonical_output_builder()?
    {
        return Err(invalid(
            "sort-indices requires U64/String matrices, String orders and a canonical Index row result",
        ));
    }
    if element_count(primary)? != element_count(secondary)? {
        return Err(invalid("sort key sequences must have equal lengths"));
    }
    Ok(())
}

#[derive(Debug)]
struct SortIndicesRuntime {
    mode: SortMode,
    inputs: Box<[ValueCell]>,
    output: ValueCell,
}

impl SortIndicesRuntime {
    fn new(invocation: FunctionInvocation, mode: SortMode) -> MResult<Box<dyn MechFunction>> {
        let check = match mode {
            SortMode::Legacy => validate,
            SortMode::Table => validate_table,
            SortMode::Values => validate_values,
        };
        check(invocation.output_cell(), invocation.input_cells())?;
        let inputs = invocation.input_cells().to_vec().into_boxed_slice();
        Ok(Box::new(Self {
            mode, inputs,
            output: invocation.output_cell().clone(),
        }))
    }

    fn count(&self) -> MResult<u64> {
        if self.mode == SortMode::Table {
            return table::row_count(&self.inputs[0].resolved_descriptor()?);
        }
        let n = element_count(&self.inputs[0])?;
        if self.mode == SortMode::Legacy && n != element_count(&self.inputs[2])? {
            return Err(invalid("sort key sequences must have equal lengths"));
        }
        Ok(n)
    }

    fn footprint_for_count(&self, n: u64) -> MResult<CurrentMemoryFootprint> {
        let shape_parameters = self.output.shape().parameter_values().len();
        let footprint = index_footprint(n, shape_parameters)?;
        Ok(CurrentMemoryFootprint {
            logical_elements: n,
            payload_bytes: footprint.retained_bytes,
            encoded_bytes: footprint.encoded_bytes,
            retained_nodes: footprint.node_count,
            schema_bytes: self
                .output
                .retained_schema_table()
                .clone_allocation_bound_bytes()
                .ok_or_else(|| invalid("sort output schema allocation exceeds u64"))?,
            shape_parameter_count: shape_parameters as u64,
            ..CurrentMemoryFootprint::default()
        })
    }

    fn construct(
        &self,
        frame: &KernelMemoryFrame<'_>,
        construction: &mut FrozenSnapshotConstruction,
    ) -> MResult<Value> {
        let primary =
            frame.snapshot_input_cell_with_construction(&self.inputs[0], 0, construction)?;
        if self.inputs.len() == 2 {
            let by =
                frame.snapshot_input_cell_with_construction(&self.inputs[1], 1, construction)?;
            if self.mode == SortMode::Values {
                let ValueData::Matrix(matrix) = primary.data() else {
                    return Err(invalid("expected a sequence"));
                };
                let values = SortValues::Canonical(matrix.elements());
                values.width()?;
                let direction = enum_direction(&by)?;
                let mut positions = construction.try_vec_with_capacity(values.len())?;
                positions.resize(values.len(), 0);
                values.sort(&mut positions, direction);
                return self.finish(positions, construction);
            }
            let owner = self.inputs[0].retained_schema_table();
            let schema = owner
                .get(self.inputs[0].schema())
                .ok_or_else(|| invalid("missing sort table schema"))?;
            let keys = table::Columns::new(&primary, &by, schema.body())?;
            let mut positions = construction.try_vec_with_capacity(keys.len())?;
            positions.resize(keys.len(), 0);
            keys.sort(&mut positions);
            return self.finish(positions, construction);
        }
        let first_order =
            frame.snapshot_input_cell_with_construction(&self.inputs[1], 1, construction)?;
        let secondary =
            frame.snapshot_input_cell_with_construction(&self.inputs[2], 2, construction)?;
        let second_order =
            frame.snapshot_input_cell_with_construction(&self.inputs[3], 3, construction)?;
        let primary = canonical_u64s(&primary)?;
        let strings = canonical_strings(&secondary)?;
        let (ValueData::String(first_order), ValueData::String(second_order)) =
            (first_order.data(), second_order.data())
        else {
            return Err(invalid("sort directions require scalar String values"));
        };
        let first_order = Direction::parse(first_order)?;
        let second_order = Direction::parse(second_order)?;
        if primary.len() != strings.len() {
            return Err(invalid("sort key sequences must have equal lengths"));
        }
        let mut positions = construction.try_vec_with_capacity(primary.len())?;
        positions.resize(primary.len(), 0);
        sort_indices(
            &mut positions,
            primary,
            first_order,
            |i| &strings[i],
            second_order,
        );
        self.finish(positions, construction)
    }

    fn finish(
        &self,
        positions: Vec<u64>,
        construction: &mut FrozenSnapshotConstruction,
    ) -> MResult<Value> {
        let values = construction.try_boxed_slice_with(positions.len(), |_, index| {
            Ok(ValueDataDraft::Index(positions[index]))
        })?;
        let n = u64::try_from(positions.len()).map_err(|_| invalid("sort length exceeds u64"))?;
        let dimensions =
            construction.try_boxed_slice_with(2, |_, index| Ok(if index == 0 { 1 } else { n }))?;
        construction.try_rebuild_matrix_drafts(&self.output, dimensions, values)
    }
}

impl MechFunctionImpl for SortIndicesRuntime {
    fn planned_output_shapes(&self) -> MResult<Option<Box<[ShapeInstance]>>> {
        let n = self.count()?;
        let schemas = self.output.retained_schema_table();
        let schema = schemas
            .get(self.output.schema())
            .ok_or_else(|| invalid("sort output schema is unavailable"))?;
        Ok(Some(
            vec![shape_for_resolved_extents(schema, &[1, n])?].into_boxed_slice(),
        ))
    }

    fn planned_output_footprints(&self) -> MResult<Option<Box<[CurrentMemoryFootprint]>>> {
        Ok(Some(
            vec![self.footprint_for_count(self.count()?)?].into_boxed_slice(),
        ))
    }

    fn planned_output_footprints_with_request(
        &self,
        request: &ExecutionDemandPlanningRequest<'_>,
    ) -> MResult<Option<Box<[CurrentMemoryFootprint]>>> {
        if self.mode == SortMode::Table {
            let n = table::row_count(&request.inputs[0])?;
            return Ok(Some(vec![self.footprint_for_count(n)?].into_boxed_slice()));
        }
        let n = request
            .input_footprint(0)
            .map_err(|error| MechError::new(error, None).with_compiler_loc())?
            .logical_elements;
        if self.mode == SortMode::Legacy && n != request
            .input_footprint(2)
            .map_err(|error| MechError::new(error, None).with_compiler_loc())?
            .logical_elements
        {
            return Err(invalid("sort key sequences must have equal lengths"));
        }
        Ok(Some(vec![self.footprint_for_count(n)?].into_boxed_slice()))
    }

    fn planned_execution_demand(
        &self,
        request: &ExecutionDemandPlanningRequest<'_>,
    ) -> MResult<PlannedExecutionDemand> {
        let primary = request
            .input_footprint(0)
            .map_err(|error| MechError::new(error, None).with_compiler_loc())?;
        let table_sort = self.mode == SortMode::Table;
        let secondary = request
            .input_footprint(if self.mode == SortMode::Legacy { 2 } else { 1 })
            .map_err(|e| MechError::new(e, None).with_compiler_loc())?;
        let (n, width) = if table_sort {
            let n = table::row_count(&request.inputs[0])?;
            let width = primary
                .encoded_bytes
                .max(1)
                .checked_mul(secondary.logical_elements.max(1))
                .ok_or_else(|| invalid("sort key work exceeds u64"))?;
            (n, width)
        } else if self.mode == SortMode::Values {
            (primary.logical_elements, primary.encoded_bytes.max(1))
        } else {
            if primary.logical_elements != secondary.logical_elements {
                return Err(invalid("sort key sequences must have equal lengths"));
            }
            (primary.logical_elements, secondary.encoded_bytes)
        };
        let work = sorting_work(
            usize::try_from(n).map_err(|_| invalid("sort length exceeds usize"))?,
            usize::try_from(width).map_err(|_| invalid("sort key work exceeds usize"))?,
        )?;
        let mut scratch = 0u64;
        let mut cloned = 0u64;
        let mut nodes = n
            .checked_add(4)
            .ok_or_else(|| invalid("sort node count exceeds u64"))?;
        let mut setup_work = 0u64;
        for index in 0..self.inputs.len() {
            let input = request
                .input_footprint(index)
                .map_err(|error| MechError::new(error, None).with_compiler_loc())?;
            let payload = input
                .payload_bytes
                .checked_add(input.fixed_bytes)
                .ok_or_else(|| invalid("sort input payload exceeds u64"))?;
            // Input reconstruction, its draft/frozen overlap, schema owner,
            // and the secondary canonical-key population coexist in the call.
            let input_scratch = payload
                .checked_mul(3)
                .and_then(|bytes| bytes.checked_add(input.encoded_bytes.checked_mul(2)?))
                .and_then(|bytes| bytes.checked_add(input.schema_bytes.checked_mul(3)?))
                .and_then(|bytes| {
                    bytes.checked_add(
                        input
                            .logical_elements
                            .checked_mul(core::mem::size_of::<ValueDataDraft>() as u64)?,
                    )
                })
                .ok_or_else(|| invalid("sort reconstruction workspace exceeds u64"))?;
            scratch = scratch
                .checked_add(input_scratch)
                .ok_or_else(|| invalid("sort scratch exceeds u64"))?;
            cloned = cloned
                .checked_add(
                    payload
                        .checked_mul(2)
                        .ok_or_else(|| invalid("sort clone count exceeds u64"))?,
                )
                .ok_or_else(|| invalid("sort clone count exceeds u64"))?;
            nodes = nodes
                .checked_add(
                    input
                        .retained_nodes
                        .checked_mul(3)
                        .ok_or_else(|| invalid("sort node count exceeds u64"))?,
                )
                .ok_or_else(|| invalid("sort node count exceeds u64"))?;
            setup_work = setup_work
                .checked_add(input.encoded_bytes)
                .and_then(|value| value.checked_add(payload))
                .and_then(|value| value.checked_add(input.logical_elements))
                .ok_or_else(|| invalid("sort setup work exceeds u64"))?;
        }
        scratch = scratch
            .checked_add(
                n.checked_mul(core::mem::size_of::<u64>() as u64)
                    .ok_or_else(|| invalid("sort index workspace exceeds u64"))?,
            )
            .ok_or_else(|| invalid("sort scratch exceeds u64"))?;
        Ok(PlannedExecutionDemand {
            temporary_bytes: scratch,
            cloned_bytes: cloned,
            retained_nodes: nodes,
            work: WorkDemand {
                comparison: work,
                compute: work
                    .checked_add(setup_work)
                    .ok_or_else(|| invalid("sort work exceeds u64"))?,
                ..WorkDemand::default()
            },
        })
    }

    fn solve_managed(
        &self,
        frame: &mut KernelMemoryFrame<'_>,
        _: &mut dyn MechExecutionServices,
    ) -> MResult<ReactiveSolveStatus> {
        let descriptor = frame.input_cell_descriptor(&self.inputs[0], 0)?;
        let extents = descriptor.current_extents()?;
        let count = match extents.as_ref() {
            [rows] if self.inputs.len() == 2 => *rows,
            [rows, cols] => rows
                .checked_mul(*cols)
                .ok_or_else(|| invalid("sort length exceeds u64"))?,
            _ => return Err(invalid("invalid sort geometry")),
        };
        frame.with_admitted_canonical_output(
            &self.output,
            self.footprint_for_count(count)?,
            |frame, construction| Ok(((), self.construct(frame, construction)?)),
        )?;
        Ok(ReactiveSolveStatus::Changed)
    }
    fn semantic_operation_name(&self) -> Option<&str> {
        Some(NAME)
    }
    fn semantic_operation_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(contract_for(self.inputs.len()))
    }
    fn to_string(&self) -> String {
        NAME.into()
    }
}

#[cfg(feature = "semantic-compiler")]
impl MechFunctionCompiler for SortIndicesRuntime {
    fn compiler_owned_value_cells(&self) -> Vec<ValueCell> {
        self.inputs
            .iter()
            .cloned()
            .chain([self.output.clone()])
            .collect()
    }
    fn compile(&self, context: &mut dyn BytecodeCompilerContext) -> MResult<Register> {
        let output = compile_value_cell_register(&self.output, context)?;
        let inputs = self
            .inputs
            .iter()
            .map(|cell| compile_value_cell_register(cell, context))
            .collect::<MResult<Vec<_>>>()?;
        if let [table, by] = inputs.as_slice() {
            let function = context.function_id(if self.mode == SortMode::Table {
                TABLE_NAME
            } else {
                VALUE_RUNTIME
            })?;
            context.emit_binop(function, output, *table, *by);
        } else {
            let function = context.function_id(NAME)?;
            context.emit_quadop(function, output, inputs[0], inputs[1], inputs[2], inputs[3]);
        }
        Ok(output)
    }
}

struct SortIndicesFactory;
impl MechFunctionFactory for SortIndicesFactory {
    const SIGNATURE: RuntimeFunctionSignature = RuntimeFunctionSignature::quaternary(
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::String,
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::String,
    );
    fn implementation_memory_class() -> ImplementationMemoryClass {
        ImplementationMemoryClass::CanonicalFinalize
    }
    fn new_invocation(invocation: FunctionInvocation) -> MResult<Box<dyn MechFunction>> {
        SortIndicesRuntime::new(invocation, SortMode::Legacy)
    }
    fn declared_operation_contract() -> Option<&'static OperationContractDeclaration> {
        Some(contract())
    }
}

mech_core::declare_native_runtime_factory! {
    cfg: feature = "sequence_sort", registration: register_sort_indices, installer: install_sequence_sort_indices,
    name: "sequence/sort-indices", factory_type: SortIndicesFactory,
    contract: RuntimeFunctionContract::canonical_custom("sequence/sort-indices", RuntimeOutputAliasPolicy::DisallowInputAlias, validate),
    operations: [OperationId::from_name("sequence/sort-indices")],
    package: "mech-engine", crate_name: "mech_engine",
    installer_path: "mech_engine::__mech_native::install_sequence_sort_indices",
    extra_cargo_features: ["sequence_sort"],
}

struct BinarySortFactory<const TABLE: bool>;
impl<const TABLE: bool> MechFunctionFactory for BinarySortFactory<TABLE> {
    const SIGNATURE: RuntimeFunctionSignature = RuntimeFunctionSignature::binary(
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue,
    );
    fn implementation_memory_class() -> ImplementationMemoryClass {
        ImplementationMemoryClass::CanonicalFinalize
    }
    fn new_invocation(invocation: FunctionInvocation) -> MResult<Box<dyn MechFunction>> {
        SortIndicesRuntime::new(
            invocation,
            if TABLE {
                SortMode::Table
            } else {
                SortMode::Values
            },
        )
    }
    fn declared_operation_contract() -> Option<&'static OperationContractDeclaration> {
        Some(contract_for(2))
    }
}
type TableSortFactory = BinarySortFactory<true>;
type ValueSortFactory = BinarySortFactory<false>;
mech_core::declare_native_runtime_factory! {
    cfg: feature = "sequence_sort", registration: register_table_sort, installer: install_table_sort_indices,
    name: "table/sort-indices", factory_type: TableSortFactory,
    contract: RuntimeFunctionContract::canonical_custom("table/sort-indices", RuntimeOutputAliasPolicy::DisallowInputAlias, validate_table),
    operations: [OperationId::from_name("table/sort-indices")],
    package: "mech-engine", crate_name: "mech_engine",
    installer_path: "mech_engine::__mech_native::install_table_sort_indices",
    extra_cargo_features: ["sequence_sort"],
}

mech_core::declare_native_runtime_factory! {
    cfg: feature = "sequence_sort", registration: register_value_sort, installer: install_sequence_value_sort_indices,
    name: "SequenceValueSortIndices", factory_type: ValueSortFactory,
    contract: RuntimeFunctionContract::canonical_custom("SequenceValueSortIndices", RuntimeOutputAliasPolicy::DisallowInputAlias, validate_values),
    operations: [OperationId::from_name("sequence/sort-indices")],
    package: "mech-engine", crate_name: "mech_engine",
    installer_path: "mech_engine::__mech_native::install_sequence_value_sort_indices",
    extra_cargo_features: ["sequence_sort"],
}

pub(crate) fn install_runtime(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    register_sort_indices(builder)?;
    register_value_sort(builder)?;
    register_table_sort(builder)
}

#[cfg(feature = "semantic-compiler")]
struct SourceOperation(&'static str);
#[cfg(feature = "semantic-compiler")]
impl CanonicalFunctionSpecializer for SourceOperation {
    fn specialize_invocation(
        &self,
        invocation: &SpecializationInvocation,
        context: &mut SpecializationContext<'_>,
    ) -> MResult<SpecializedFunction> {
        if let [table, by] = invocation.inputs() {
            let n = if self.0 == TABLE_NAME {
                table::row_count(&table.cell()?.resolved_descriptor()?)?
            } else {
                element_count(table.cell()?)?
            };
            return context.bind_resolved_runtime(
                RuntimeBindingSelector::Operation(OperationId::from_name(self.0)),
                ExecutionTarget::DirectRuntime,
                vec![vec![1, n].into_boxed_slice()].into_boxed_slice(),
                &[table, by],
            );
        }
        let [primary, first, secondary, second] = invocation.inputs() else {
            return Err(invalid("sort-indices requires four inputs"));
        };
        let n = element_count(primary.cell()?)?;
        if n != element_count(secondary.cell()?)? {
            return Err(invalid("sort key sequences must have equal lengths"));
        }
        context.bind_resolved_runtime(
            RuntimeBindingSelector::Operation(OperationId::from_name(NAME)),
            ExecutionTarget::DirectRuntime,
            vec![vec![1, n].into_boxed_slice()].into_boxed_slice(),
            &[primary, first, secondary, second],
        )
    }
}
#[cfg(feature = "semantic-compiler")]
pub(crate) fn install_source(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    for (name, module, contracts) in [
        (
            NAME,
            "sequence",
            vec![contract().clone(), contract_for(2).clone()],
        ),
        (TABLE_NAME, "table", vec![contract_for(2).clone()]),
    ] {
        let operation = builder.insert_maintained_specializer_with_contracts(
            name,
            contracts,
            std::sync::Arc::new(SourceOperation(name)),
        )?;
        builder.insert_export(FunctionExport {
            operation,
            canonical_name: name.into(),
            module: Some(module.into()),
            item: Some("sort-indices".into()),
            exposure: FunctionExposure::ModuleOnly,
        })?;
        builder.insert_export(FunctionExport {
            operation,
            canonical_name: name.into(),
            module: None,
            item: None,
            exposure: FunctionExposure::Prelude,
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod ordering_tests {
    use super::*;
    fn indices(
        primary: &[u64],
        secondary: &[&str],
        first: Direction,
        second: Direction,
    ) -> Vec<u64> {
        let mut result = vec![0; primary.len()];
        sort_indices(&mut result, primary, first, |i| secondary[i], second);
        result
    }
    #[test]
    fn equal_primary_keys_preserve_utf8_prefixes_nuls_and_stable_ties() {
        let sets: &[&[&str]] = &[
            &[],
            &[""],
            &["x", "", "á", "x\0", "x", "\0", "e\u{301}", "😀", "xx", ""],
            &["ab", "", "abcdefg-too-long-to-pack", "a", "ab"],
        ];
        for &keys in sets {
            let primary = vec![u64::MAX; keys.len()];
            for direction in [Direction::Ascending, Direction::Descending] {
                let mut expected: Vec<_> = (0..keys.len()).collect();
                expected
                    .sort_by(|&a, &b| direction.apply(keys[a].as_bytes().cmp(keys[b].as_bytes())));
                let expected: Vec<_> = expected.into_iter().map(|i| i as u64 + 1).collect();
                assert_eq!(
                    indices(&primary, keys, Direction::Descending, direction),
                    expected
                );
            }
        }
    }

    #[test]
    fn unsigned_value_sort_preserves_stable_positions_in_both_orders() {
        for length in [0, 1, 16, 127, 128, 129, 2_049] {
            let repeated = (0..length)
                .map(|index| u64::MAX - ((index * 97) % 19) as u64)
                .collect::<Vec<_>>();
            let full_width = (0..length)
                .map(|index| match index % 5 {
                    0 => 0,
                    1 => u64::MAX,
                    2 => 9_007_199_254_740_993,
                    3 => 9_007_199_254_740_992,
                    _ => 0,
                })
                .collect::<Vec<_>>();
            let constant = vec![42; length];
            let scattered = (0..length)
                .map(|index| ((index * 215_167) as u64) & 0xffff)
                .collect::<Vec<_>>();
            for values in [&repeated, &full_width, &constant, &scattered] {
                for direction in [Direction::Ascending, Direction::Descending] {
                    let mut expected = (1..=length as u64).collect::<Vec<_>>();
                    expected.sort_by(|a, b| {
                        direction.apply(values[(*a - 1) as usize].cmp(&values[(*b - 1) as usize]))
                    });
                    for view in [SequenceView::U64(values), SequenceView::Index(values)] {
                        let mut result = vec![0; length];
                        SortValues::Canonical(view).sort(&mut result, direction);
                        assert_eq!(result, expected, "{direction:?} over {length} keys");
                    }
                }
            }
        }
    }

    #[test]
    fn exact_u64_primary_and_string_secondary_preserve_ordinal_ties() {
        assert_eq!(
            indices(
                &[
                    u64::MAX,
                    9_007_199_254_740_992,
                    9_007_199_254_740_993,
                    u64::MAX,
                    u64::MAX,
                    0
                ],
                &["é", "x", "x", "A", "A", ""],
                Direction::Descending,
                Direction::Ascending,
            ),
            [4, 5, 1, 3, 2, 6]
        );
    }
    #[test]
    fn directions_are_independent_and_empty_is_valid() {
        assert_eq!(
            indices(
                &[1, 2, 1, 2],
                &["a", "b", "z", "a"],
                Direction::Ascending,
                Direction::Descending
            ),
            [3, 1, 2, 4]
        );
        assert!(indices(&[], &[], Direction::Descending, Direction::Ascending).is_empty());
        for invalid in ["", "ascending", "DESC", "desc\n", " asc"] {
            assert!(Direction::parse(invalid).is_err());
        }
    }
    #[test]
    fn canonical_utf8_keys_remain_distinct_without_normalization() {
        assert_eq!(
            indices(
                &[1, 1, 1, 1],
                &["é", "e\u{301}", "🦀", "A"],
                Direction::Ascending,
                Direction::Ascending
            ),
            [4, 2, 1, 3]
        );
    }
}
