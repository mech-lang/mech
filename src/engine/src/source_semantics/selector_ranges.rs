//! A range inside a matrix subscript can refer to the end of the selected
//! axis. Standalone numeric ranges retain their original arithmetic semantics.

use super::*;
use mech_core::selector::{canonical_selector_range, signed_positional_ordinal};

impl SemanticBuilder {
    pub(super) fn subscript_values(
        &mut self,
        source: PendingValue,
        selectors: &[SubscriptValueSyntax],
    ) -> Result<Vec<Option<PendingValue>>, SourceSemanticError> {
        let matrix = matches!(
            self.schema_draft_of(source)?.body,
            SchemaBody::Matrix { .. }
        );
        self.subscript_values_with(selectors, |_| Ok(matrix.then_some(source)))
    }

    pub(super) fn subscript_values_with(
        &mut self,
        selectors: &[SubscriptValueSyntax],
        mut matrix_base: impl FnMut(&mut Self) -> Result<Option<PendingValue>, SourceSemanticError>,
    ) -> Result<Vec<Option<PendingValue>>, SourceSemanticError> {
        selectors
            .iter()
            .enumerate()
            .map(|(column, selector)| {
                let result = match selector {
                    SubscriptValueSyntax::SelectAll(_) => return Ok(None),
                    SubscriptValueSyntax::Formula(value) => {
                        let formula =
                            self.required(value.formula(), value.syntax(), "a subscript value")?;
                        self.formula(&formula)?
                    }
                    SubscriptValueSyntax::Range(value) => {
                        let range =
                            self.required(value.range(), value.syntax(), "a subscript range")?;
                        let (bounds, terminal) = self.range_bounds(&range, false)?;
                        if self.relative_range_candidate(&bounds)?
                            && let Some(base) = matrix_base(self)?
                        {
                            let axis = if selectors.len() == 1 { 0 } else { column + 1 };
                            self.matrix_selector_range(
                                base,
                                axis,
                                bounds,
                                terminal,
                                range.syntax(),
                            )?
                        } else {
                            self.ordinary_range(&range, bounds, terminal)?
                        }
                    }
                };
                Ok(Some(result))
            })
            .collect()
    }

    fn relative_range_candidate(
        &self,
        bounds: &[PendingValue],
    ) -> Result<bool, SourceSemanticError> {
        let mut relative = false;
        for &value in [bounds[0], *bounds.last().expect("validated range")].iter() {
            if self.is_genuinely_dynamic(value)? {
                // Ordinary range conformance will infer this endpoint's
                // numeric kind from its peer before the selector is bound.
                relative = true;
                continue;
            }
            let schema = self.schema_draft_of(value)?;
            if !mech_core::is_positional_selector_schema(&schema.body) {
                return Ok(false);
            }
            if let Some(constant) = self.constant_value(value) {
                relative |=
                    signed_positional_ordinal(constant.data()).is_ok_and(|ordinal| ordinal < 0);
            } else {
                relative |= matches!(
                    schema.body,
                    SchemaBody::SignedInteger(_)
                        | SchemaBody::FloatingPoint(_)
                        | SchemaBody::IntegerInterval(_)
                );
            }
        }
        Ok(relative)
    }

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
