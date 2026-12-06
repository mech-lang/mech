//! Stable lexicographic indices over named, typed table columns.
#[cfg(feature = "resident-artifact")]
use super::sorting_work;
use super::{Direction, heap_sort, invalid, matrix_element};
use crate::*;
use core::cmp::Ordering;
use mech_core::snapshot::SequenceView;

pub(crate) fn schemas(table: &SchemaBody, by: &SchemaBody, output: &SchemaBody) -> bool {
    matches!(
        table,
        SchemaBody::Table {
            rows: CardinalitySpec::Exact(_),
            ..
        }
    ) && matrix_element(by, &mech_core::sort_criterion_schema())
        && matches!(by, SchemaBody::Matrix { dimensions, .. } if dimensions[0] == DimensionExpr::Constant(1))
        && matrix_element(output, &SchemaBody::Index)
        && matches!(output, SchemaBody::Matrix { dimensions, .. } if dimensions[0] == DimensionExpr::Constant(1))
}

pub(crate) fn row_count(descriptor: &ResolvedValueDescriptor) -> MResult<u64> {
    match descriptor.current_extents()?.as_ref() {
        [n] => Ok(*n),
        _ => Err(invalid("sort table requires an exact current row count")),
    }
}

pub(crate) struct Columns<'a> {
    keys: Vec<(SequenceView<'a>, Direction)>,
    rows: usize,
    #[cfg(feature = "resident-artifact")]
    maximum_width: usize,
}

impl<'a> Columns<'a> {
    pub(crate) fn new(table: &'a Value, by: &Value, table_schema: &SchemaBody) -> MResult<Self> {
        let (
            SchemaBody::Table {
                columns,
                rows: CardinalitySpec::Exact(rows),
            },
            ValueData::Table(data),
            ValueData::Matrix(criteria),
        ) = (table_schema, table.data(), by.data())
        else {
            return Err(invalid(
                "sort-indices requires a table and a row of (column, direction) pairs",
            ));
        };
        let n = usize::try_from(table.shape().resolve_dimension(rows)?)
            .map_err(|_| invalid("table row count exceeds usize"))?;
        let SequenceView::Values(specs) = criteria.elements() else {
            return Err(invalid("sort criteria must be (column, direction) pairs"));
        };
        let mut keys = Vec::new();
        keys.try_reserve_exact(specs.len())
            .map_err(|_| invalid("sort criteria exceed allocation limits"))?;
        let mut maximum_width = 0usize;
        for spec in specs {
            let ValueData::Tuple(pair) = spec else {
                return Err(invalid("invalid sort criterion"));
            };
            let [ValueData::Id(key), ValueData::Enum(order)] = pair.as_ref() else {
                return Err(invalid("invalid sort criterion"));
            };
            let mut matches = columns
                .iter()
                .enumerate()
                .filter(|(_, column)| mech_core::hash_str(&column.name) == *key);
            let (ordinal, _) = matches.next().ok_or_else(|| {
                MechError::new(
                    GenericError {
                        msg: format!("no column matches field key {key}"),
                    },
                    None,
                )
            })?;
            if matches.next().is_some() {
                return Err(invalid("ambiguous column key in sort criteria"));
            }
            let column = data
                .column(ordinal)
                .ok_or_else(|| invalid("missing table column storage"))?;
            if column.len() != n {
                return Err(invalid("sort column length differs from row count"));
            }
            let width = column_width(column)?;
            let direction = direction_from_enum(order)?;
            maximum_width = maximum_width
                .checked_add(width)
                .ok_or_else(|| invalid("sort key width exceeds usize"))?;
            keys.push((column, direction));
        }
        Ok(Self {
            keys,
            rows: n,
            #[cfg(feature = "resident-artifact")]
            maximum_width,
        })
    }

    #[cfg(feature = "resident-artifact")]
    pub(crate) fn work(&self) -> MResult<u64> {
        sorting_work(self.rows, self.maximum_width)
    }
    pub(crate) fn len(&self) -> usize {
        self.rows
    }

    pub(crate) fn sort(&self, positions: &mut [u64]) {
        for (i, position) in positions.iter_mut().enumerate() {
            *position = i as u64 + 1;
        }
        if self.keys.is_empty() {
            return;
        }
        heap_sort(positions, |a, b| {
            let (i, j) = ((a - 1) as usize, (b - 1) as usize);
            for &(column, order) in &self.keys {
                let result = compare(column, i, j);
                if result != Ordering::Equal {
                    return order.apply(result);
                }
            }
            a.cmp(&b)
        });
    }
}

pub(super) fn column_width(column: SequenceView<'_>) -> MResult<usize> {
    Ok(match column {
        SequenceView::String(values) => values.iter().map(|s| s.len()).max().unwrap_or(0).max(1),
        SequenceView::U8(_)
        | SequenceView::U16(_)
        | SequenceView::U32(_)
        | SequenceView::U64(_)
        | SequenceView::U128(_)
        | SequenceView::I8(_)
        | SequenceView::I16(_)
        | SequenceView::I32(_)
        | SequenceView::I64(_)
        | SequenceView::I128(_)
        | SequenceView::Index(_)
        | SequenceView::Id(_)
        | SequenceView::Bool(_)
        | SequenceView::Rational64(_)
        | SequenceView::F32(_)
        | SequenceView::F64(_) => 1,
        _ => return Err(invalid("sort column requires an ordered scalar kind")),
    })
}

pub(super) fn direction_from_enum(order: &mech_core::snapshot::EnumValue) -> MResult<Direction> {
    match (order.ordinal(), order.payload()) {
        (0, None) => Ok(Direction::Ascending),
        (1, None) => Ok(Direction::Descending),
        _ => Err(invalid("invalid sort direction")),
    }
}

// Each slice is homogeneous; sorting only moves row indices and borrows its keys.
// Floating-point values use numeric order, with all NaNs equal and after numbers in ascending order.
pub(super) fn compare(column: SequenceView<'_>, i: usize, j: usize) -> Ordering {
    macro_rules! ordered {
        ($($variant:ident),+) => {
            match column {
                $(SequenceView::$variant(v) => v[i].cmp(&v[j]),)+
                SequenceView::F32(v) => float_order(f64::from(v[i].to_f32()), f64::from(v[j].to_f32())),
                SequenceView::F64(v) => float_order(v[i].to_f64(),v[j].to_f64()),
                SequenceView::Rational64(v) => (i128::from(v[i].numerator()) * i128::from(v[j].denominator()))
                    .cmp(&(i128::from(v[j].numerator()) * i128::from(v[i].denominator()))),
                _ => unreachable!("ordered column verified at preparation"),
            }
        };
    }
    ordered!(
        U8, U16, U32, U64, U128, I8, I16, I32, I64, I128, Index, Id, Bool, String
    )
}

pub(super) fn float_order(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b)
        .unwrap_or_else(|| a.is_nan().cmp(&b.is_nan()))
}
