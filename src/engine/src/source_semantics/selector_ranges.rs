//! A range inside a matrix subscript can refer to the end of the selected
//! axis. Standalone numeric ranges retain their original arithmetic semantics.

use super::*;
use mech_core::selector::{canonical_selector_range, signed_positional_ordinal};

impl SemanticBuilder {
    pub(super) fn matrix_selector_range(
        &mut self,
        base: PendingValue,
        axis: usize,
        bounds: Vec<PendingValue>,
        operator: CanonicalOperator,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let inclusive = operator == CanonicalOperator::RangeInclusive;
        let operation = match (inclusive, bounds.len()) {
            (true, 2) => "access/selector-range-inclusive",
            (false, 2) => "access/selector-range-exclusive",
            (true, 3) => "access/selector-range-inclusive-increment",
            (false, 3) => "access/selector-range-exclusive-increment",
            _ => unreachable!("validated selector range"),
        };
        let width = self.selector_range_width(base, axis, &bounds, inclusive)?;
        // When one endpoint is known to be relative, the runtime resolves
        // each ordinal against its axis independently. A shared arithmetic
        // kind is necessary only when ordinary numeric ranges can run.
        let bounds = if self.has_concrete_relative_bounds(&bounds)? {
            bounds
        } else {
            self.conform_range_bounds(syntax, bounds)?.0
        };
        let parameter = DimensionParameterId::new(0);
        let mut inputs = vec![
            base,
            self.constant(BuiltinSchema::U64, ValueDataDraft::U64(axis as u64)),
        ];
        inputs.extend(bounds);
        Ok(self.emit_with_schema_draft(
            operation,
            inputs,
            SchemaDraft {
                body: SchemaBody::Matrix {
                    element: Box::new(schema_body(BuiltinSchema::U64)),
                    dimensions: vec![
                        DimensionExpr::Constant(1),
                        width
                            .map(DimensionExpr::Constant)
                            .unwrap_or(DimensionExpr::Parameter(parameter)),
                    ]
                    .into_boxed_slice(),
                },
                dimension_parameters: if width.is_some() {
                    Box::new([])
                } else {
                    vec![DimensionParameterDeclaration {
                        id: parameter,
                        origin: DimensionParameterOrigin::Inferred,
                        lifetime: DimensionLifetime::Turn,
                        lower_bound: DimensionExpr::Constant(0),
                        upper_bound: None,
                    }]
                    .into_boxed_slice()
                },
            },
            syntax,
            "subscript-range",
            None,
        ))
    }

    fn has_concrete_relative_bounds(
        &self,
        bounds: &[PendingValue],
    ) -> Result<bool, SourceSemanticError> {
        let mut negative_endpoint = false;
        for (i, &bound) in bounds.iter().enumerate() {
            if !mech_core::is_positional_selector_schema(&self.schema_draft_of(bound)?.body) {
                return Ok(false);
            }
            if i == 0 || i == bounds.len() - 1 {
                negative_endpoint |= self.constant_value(bound).is_some_and(|value| {
                    signed_positional_ordinal(value.data()).is_ok_and(|n| n < 0)
                });
            }
        }
        Ok(negative_endpoint)
    }

    fn selector_range_width(
        &self,
        base: PendingValue,
        axis: usize,
        bounds: &[PendingValue],
        inclusive: bool,
    ) -> Result<Option<u64>, SourceSemanticError> {
        let ordinals = bounds
            .iter()
            .map(|value| signed_positional_ordinal(self.constant_value(*value)?.data()).ok())
            .collect::<Option<Vec<_>>>();
        let Some(ordinals) = ordinals else {
            return Ok(None);
        };
        let schema = self.schema_draft_of(base)?;
        let SchemaBody::Matrix { dimensions, .. } = &schema.body else {
            return Ok(None);
        };
        let extent = |expr: &DimensionExpr| match expr {
            DimensionExpr::Constant(n) => usize::try_from(*n).ok(),
            _ => None,
        };
        let upper = if axis == 0 {
            dimensions
                .iter()
                .try_fold(1usize, |product, dim| product.checked_mul(extent(dim)?))
        } else {
            dimensions.get(axis - 1).and_then(extent)
        };
        Ok(selector_width(upper, &ordinals, inclusive))
    }
}

/// Two offsets measured from the same end have an extent independent
/// of the base. Runtime still checks both against the actual extent.
pub(crate) fn selector_width(
    upper: Option<usize>,
    ordinals: &[i64],
    inclusive: bool,
) -> Option<u64> {
    let (&first, &last) = (ordinals.first()?, ordinals.last()?);
    let step = (ordinals.len() == 3).then(|| ordinals[1]);
    let upper = upper.or_else(|| (first.signum() == last.signum()).then_some(u32::MAX as usize))?;
    let range = canonical_selector_range(upper, first, step, last, inclusive).ok()?;
    u64::try_from(range.len()).ok()
}
