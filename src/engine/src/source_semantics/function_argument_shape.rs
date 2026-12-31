//! Checked payloads and function frames embed child axes in field order.
//! A call frame gives unresolved axes local identities on each visit.
use super::*;
use crate::draft16::Kind;

pub(super) fn embed(
    draft: &SchemaDraft,
    output: &mut Vec<DimensionParameterDeclaration>,
    anchor: SourceSemanticAnchor,
) -> Result<SchemaBody, SourceSemanticError> {
    // Fresh embedding keeps a per-use parameter map; only free Turn axes
    // receive first-use ordering. Bounded/persistent axes keep their policy.
    let local = draft
        .clone()
        .with_dimension_origin_policy(mech_core::DimensionOriginPolicy::InferFreeTurnAxes);
    embed_schema_draft(&local, output, anchor)
}

/// A recursive statement body keeps its declared varying shape across visits.
/// The seed's row extent or set cardinality must not become the frame's kind.
pub(super) fn keeps_recursive_declaration(schema: &SchemaDraft) -> bool {
    schema
        .dimension_parameters
        .iter()
        .any(|axis| axis.lifetime == DimensionLifetime::Turn)
        || matches!(
            schema.body,
            SchemaBody::Set {
                cardinality: CardinalitySpec::Dynamic { upper_bound: None },
                ..
            }
        )
}

pub(super) fn tuple(
    fields: impl IntoIterator<Item = SchemaDraft>,
    anchor: SourceSemanticAnchor,
) -> Result<SchemaDraft, SourceSemanticError> {
    let mut dimensions = Vec::new();
    let fields = fields
        .into_iter()
        .map(|schema| embed(&schema, &mut dimensions, anchor))
        .collect::<Result<Box<[_]>, _>>()?;
    Ok(SchemaDraft {
        dimension_parameters: dimensions.into_boxed_slice(),
        body: SchemaBody::Tuple(fields),
    })
}

use crate::draft16::{CheckedOperation, Extent, MatrixAxis, Size, SizeChecks};

type ShapeResult<T> = Result<T, SourceSemanticError>;

fn shape_error(syntax: &SyntaxNode, message: impl Into<String>) -> SourceSemanticError {
    SourceSemanticError {
        code: "source-semantics/shape-mismatch",
        message: message.into(),
        anchor: SourceSemanticAnchor::for_node(syntax),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SchemaSite {
    Payload,
    Declaration,
    Frame,
}

fn checked_matrix_schema(
    cell: &SchemaDraft,
    axes: &[Size],
    rank: usize,
    site: SchemaSite,
    syntax: &SyntaxNode,
) -> ShapeResult<SchemaDraft> {
    let extents = if axes.is_empty() {
        vec![None; rank]
    } else {
        axes.iter()
            .map(|axis| match axis {
                Size::Fixed(n) => Ok(Some(*n)),
                Size::Any => Ok(None),
                _ if site == SchemaSite::Frame => Ok(None),
                _ => Err(SourceSemanticError {
                    code: "source-semantics/missing-size-witness",
                    message: format!("unresolved matrix dimension {axis:?}"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                }),
            })
            .collect::<ShapeResult<Vec<_>>>()?
    };
    comprehension::matrix_schema(cell, &extents, syntax)
}

impl SemanticBuilder {
    pub(super) fn checked_payload_schema(
        k: &Kind,
        syntax: &SyntaxNode,
    ) -> ShapeResult<SchemaDraft> {
        Self::checked_schema(k, syntax, SchemaSite::Payload)
    }

    /// A source alias has the storage of its expansion. The catalog's
    /// free cardinality parameters describe calls, not extra input axes.
    pub(super) fn checked_declaration_schema(
        kind: &Kind,
        syntax: &SyntaxNode,
    ) -> ShapeResult<SchemaDraft> {
        Self::checked_schema(kind, syntax, SchemaSite::Declaration)
    }

    pub(super) fn checked_frame_schema(
        kind: &Kind,
        syntax: &SyntaxNode,
    ) -> ShapeResult<SchemaDraft> {
        Self::checked_schema(kind, syntax, SchemaSite::Frame)
    }

    /// Only tuple members and transparent representations are separate
    /// frame slots. A nested payload must already carry its shape evidence.
    fn checked_schema(k: &Kind, syntax: &SyntaxNode, site: SchemaSite) -> ShapeResult<SchemaDraft> {
        if site == SchemaSite::Frame
            && let Kind::Nominal { repr, .. } = k
        {
            return Self::checked_frame_schema(repr, syntax);
        }
        if let Some(schema) = k.tag_schema() {
            return Ok(schema);
        }
        let child = |kind| {
            if site == SchemaSite::Declaration {
                Self::checked_declaration_schema(kind, syntax)
            } else {
                Self::checked_payload_schema(kind, syntax)
            }
        };
        let schema = match k {
            Kind::Option(payload) => {
                let mut schema = child(payload)?;
                schema.body = SchemaBody::Option(Box::new(schema.body));
                return Ok(schema);
            }
            Kind::Matrix(element, axes) => {
                return checked_matrix_schema(&child(element)?, axes, 2, site, syntax);
            }
            Kind::Record(fields) | Kind::Table(fields, _) => {
                let members = fields
                    .iter()
                    .map(|(name, kind)| Ok((name.clone(), child(kind)?.into())));
                let rows = match k {
                    Kind::Table(_, Size::Fixed(n)) => {
                        CardinalitySpec::Exact(DimensionExpr::Constant(*n))
                    }
                    Kind::Table(_, Size::Any) => CardinalitySpec::Dynamic { upper_bound: None },
                    Kind::Table(_, size) => {
                        return Err(SourceSemanticError {
                            code: "source-semantics/missing-size-witness",
                            message: format!("unresolved table row count {size:?}"),
                            anchor: SourceSemanticAnchor::for_node(syntax),
                        });
                    }
                    _ => return Self::record_schema(members, syntax),
                };
                return Self::named_schema(members, Some(rows), syntax);
            }
            Kind::Tuple(fields) => {
                return tuple(
                    fields
                        .iter()
                        .map(|field| Self::checked_schema(field, syntax, site))
                        .collect::<ShapeResult<Vec<_>>>()?,
                    SourceSemanticAnchor::for_node(syntax),
                );
            }
            Kind::Map(key, value) => {
                let mut parameters = Vec::new();
                let mut field = |kind| {
                    embed(
                        &child(kind)?,
                        &mut parameters,
                        SourceSemanticAnchor::for_node(syntax),
                    )
                    .map(Box::new)
                };
                return Ok(SchemaDraft {
                    body: SchemaBody::Map {
                        key: field(key)?,
                        value: field(value)?,
                        cardinality: CardinalitySpec::Dynamic { upper_bound: None },
                    },
                    dimension_parameters: parameters.into_boxed_slice(),
                });
            }
            Kind::Set(element) | Kind::ExactSet(element, _) => {
                let mut schema = child(element)?;
                schema.body = SchemaBody::Set {
                    element: Box::new(schema.body),
                    cardinality: match k {
                        Kind::ExactSet(_, n) => CardinalitySpec::Exact(DimensionExpr::Constant(*n)),
                        _ => CardinalitySpec::Dynamic { upper_bound: None },
                    },
                };
                return Ok(schema);
            }
            // Retain intervals on declared leaves and reject scalar
            // projections that would erase a unit or private identity.
            _ if site == SchemaSite::Declaration => {
                let ty =
                    crate::draft16::declared_type(k).map_err(|error| shape_error(syntax, error))?;
                return schema_draft_from_resolved::<SchemaDraft>(
                    &ty,
                    SourceSemanticAnchor::for_node(syntax),
                    &[],
                );
            }
            Kind::String => BuiltinSchema::String,
            Kind::Bool => BuiltinSchema::Bool,
            Kind::Index => BuiltinSchema::Index,
            Kind::Dynamic => BuiltinSchema::Dynamic,
            Kind::Id => {
                return Ok(SchemaDraft {
                    body: SchemaBody::Id,
                    dimension_parameters: Box::new([]),
                });
            }
            Kind::Numeric(number) => return Ok(Self::numeric_schema(number.repr)),
            Kind::QuantityKey(_) => {
                return Ok(SchemaDraft {
                    body: crate::numeric_storage::quantity_key_schema(),
                    dimension_parameters: Box::new([]),
                });
            }
            Kind::Meta(_) => {
                return Ok(SchemaDraft {
                    body: SchemaBody::ReifiedType,
                    dimension_parameters: Box::new([]),
                });
            }
            _ => {
                return Err(SourceSemanticError {
                    code: "source-semantics/unsupported-checked-call",
                    message: format!("unsupported payload kind {k:?}"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        };
        Ok(builtin_schema_draft(schema))
    }

    /// Keep the initializer's actual extents in its value and the declared
    /// axes in the retained slot. The seed never binds a turn-scoped axis.
    pub(super) fn declare_checked_state(
        &mut self,
        name: &str,
        mut value: PendingValue,
        kind: &Kind,
        declaration: &SyntaxNode,
        syntax: &SyntaxNode,
    ) -> ShapeResult<PendingValue> {
        if let Kind::Matrix(_, axes) = kind
            && (axes.is_empty() || axes.contains(&Size::Any))
        {
            let source = self.schema_draft_of(value)?;
            let SchemaBody::Matrix {
                element,
                dimensions,
            } = &source.body
            else {
                return Err(shape_error(declaration, "missing matrix initializer"));
            };
            let cell = comprehension::canonical_component_schema_draft(&source, element, syntax)?;
            let target =
                checked_matrix_schema(&cell, axes, dimensions.len(), SchemaSite::Payload, syntax)?;
            if source.as_ref() != &target {
                value = self.emit_with_schema_draft(
                    "core/assign",
                    vec![value],
                    target,
                    syntax,
                    "state-seed",
                    Some(name.into()),
                );
            }
        }
        let value = self.retained_storage(value, kind, None, declaration)?;
        self.declare_state(name, value, syntax)
    }

    pub(super) fn matrix_axes(
        &self,
        edge: PendingValue,
        syntax: &SyntaxNode,
    ) -> ShapeResult<Vec<Size>> {
        let schema = self.schema_draft_of(edge)?;
        let SchemaBody::Matrix { dimensions, .. } = &schema.body else {
            return Err(shape_error(syntax, "missing matrix extent"));
        };
        Ok(dimensions
            .iter()
            .map(|d| {
                numeric_emission::fixed_axis(d, schema.dimension_parameters.len())
                    .map_or(Size::Any, Size::Fixed)
            })
            .collect())
    }

    /// Read an axis from its producer. A sequence length is an axis only
    /// when every other dimension is one.
    fn axis_extent(
        &mut self,
        mut row: PendingValue,
        position: &MatrixAxis,
        syntax: &SyntaxNode,
    ) -> ShapeResult<PendingValue> {
        for &member in &position.members {
            row = self.tuple_member(row, member, syntax)?;
        }
        let axis = position.axis;
        let axes = self.matrix_axes(row, syntax)?;
        let n = axes
            .get(axis)
            .ok_or_else(|| shape_error(syntax, "missing matrix axis"))?;
        if let Size::Fixed(n) = n {
            return Ok(self.constant(BuiltinSchema::U64, ValueDataDraft::U64(*n)));
        }
        if axes
            .iter()
            .enumerate()
            .any(|(i, n)| i != axis && *n != Size::Fixed(1))
        {
            let ordinal = self.constant(BuiltinSchema::U64, ValueDataDraft::U64(axis as u64 + 1));
            return self.emit_checked_operation(
                "core/matrix-extent",
                vec![row, ordinal],
                builtin_schema_draft(BuiltinSchema::U64),
                syntax,
                "extent",
                None,
            );
        }
        self.sequence_length(row, syntax)
    }

    fn extent_value(
        &mut self,
        extent: &Extent,
        get: &impl Fn(usize) -> ShapeResult<PendingValue>,
        result: Option<PendingValue>,
        syntax: &SyntaxNode,
    ) -> ShapeResult<PendingValue> {
        match extent {
            Extent::Scalar(i) => get(*i),
            Extent::InputAxis(i, axis) => self.axis_extent(get(*i)?, axis, syntax),
            Extent::ResultAxis(axis) => self.axis_extent(
                result.ok_or_else(|| shape_error(syntax, "missing result extent"))?,
                axis,
                syntax,
            ),
            Extent::Constant(n) => Ok(self.constant(BuiltinSchema::U64, ValueDataDraft::U64(*n))),
            Extent::Computed(operation, terms) => {
                let operation = operation.name();
                let left = self.extent_value(&terms[0], get, result, syntax)?;
                let right = self.extent_value(&terms[1], get, result, syntax)?;
                let (args, schema) = self
                    .resolve_maintained_call(operation, vec![left, right], syntax)?
                    .ok_or_else(|| {
                        shape_error(syntax, format!("missing extent operation {operation}"))
                    })?;
                self.emit_checked_operation(operation, args, schema, syntax, "extent", None)
            }
        }
    }

    /// Resolve each witness against the values at this one call, store
    /// or scatter. Identity is local to a control block and occurrence,
    /// never to an axis spelling, a sample value, or the previous turn.
    pub(super) fn require_extents(
        &mut self,
        checks: &SizeChecks,
        input: impl Fn(usize) -> Option<PendingValue>,
        result: Option<PendingValue>,
        syntax: &SyntaxNode,
    ) -> ShapeResult<Option<PendingValue>> {
        let get = |i| input(i).ok_or_else(|| shape_error(syntax, "missing size witness edge"));
        for (a, b) in checks.pairs().map_err(|e| shape_error(syntax, e))? {
            // Compare the original edges before materializing a length
            // or tuple projection. A new node would hide this identity.
            // Computed sizes can overflow and always need evaluation.
            if let (Extent::InputAxis(i, x), Extent::InputAxis(j, y)) = (a, b)
                && x == y
                && get(*i)? == get(*j)?
            {
                continue;
            }
            let left = self.extent_value(a, &get, result, syntax)?;
            let right = self.extent_value(b, &get, result, syntax)?;
            if left != right {
                let equal = self.emit_resolved_comparison(
                    CanonicalOperator::EqualTo,
                    [left, right],
                    syntax,
                )?;
                self.lexical_assertion(equal, "row-width".to_owned(), syntax)?;
            }
        }
        let mut predicate = None;
        if let Some(plan) = &checks.interval {
            let edge =
                result.ok_or_else(|| shape_error(syntax, "missing checked interval value"))?;
            for (extent, check) in &plan.bounds {
                let CheckedOperation::Comparison(op, decision) = check else {
                    return Err(shape_error(syntax, "missing interval comparison plan"));
                };
                let bound = self.extent_value(extent, &get, None, syntax)?;
                let valid =
                    self.numeric_comparison(*op, [Some(edge), Some(bound)], decision, syntax)?;
                self.lexical_assertion(valid, "integer-interval".into(), syntax)?;
                predicate = Some(valid);
            }
        }
        // The last predicate can only be returned after every preceding
        // lexical assertion has succeeded, including the other endpoint.
        Ok(predicate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anchor() -> SourceSemanticAnchor {
        SourceSemanticAnchor {
            document: DocumentId(1),
            revision: Revision(1),
            range: TextRange::empty(mech_syntax::document::TextSize::ZERO),
        }
    }
    #[test]
    fn aliases_keep_dynamic_collection_sizes_separate_from_matrix_axes() {
        let doc = mech_syntax::draft16::parse_document("sample").unwrap();
        let syntax = doc.syntax();
        let row = Kind::Matrix(Box::new(Kind::Bool), vec![Size::Fixed(1), Size::Any]);
        let index = Kind::Map(Box::new(Kind::String), Box::new(Kind::Bool));
        let kind = Kind::Record(vec![
            ("index".into(), index),
            ("row".into(), row),
            ("keys".into(), Kind::Set(Box::new(Kind::String))),
            ("pair".into(), Kind::ExactSet(Box::new(Kind::String), 2)),
        ]);
        let alias = SemanticBuilder::checked_declaration_schema(&kind, syntax).unwrap();
        let inline = SemanticBuilder::checked_payload_schema(&kind, syntax).unwrap();
        assert_eq!(alias, inline);
        assert_eq!(alias.dimension_parameters.len(), 1);
        assert!(alias.finalize().is_ok());
    }

    #[test]
    fn frame_axes_are_local_and_cannot_authorize_unresolved_storage() {
        let doc = mech_syntax::draft16::parse_document("sample").unwrap();
        let syntax = doc.syntax();
        let row = Kind::Matrix(
            Box::new(Kind::Bool),
            vec![Size::Fixed(1), Size::Name("n".into())],
        );
        let pair = Kind::Tuple(vec![row.clone(), row.clone()]);
        let frame = SemanticBuilder::checked_frame_schema(&pair, syntax).unwrap();
        assert_eq!(frame.dimension_parameters.len(), 2);
        let SchemaBody::Tuple(fields) = &frame.body else {
            panic!("expected a tuple")
        };
        assert_ne!(fields[0], fields[1]);
        for kind in [
            pair,
            Kind::Table(vec![("samples".into(), row)], Size::Fixed(1)),
            Kind::Table(vec![("flag".into(), Kind::Bool)], Size::Name("n".into())),
        ] {
            let error = SemanticBuilder::checked_payload_schema(&kind, syntax).unwrap_err();
            assert_eq!(error.code, "source-semantics/missing-size-witness");
            assert_eq!(error.anchor, SourceSemanticAnchor::for_node(syntax));
        }
    }

    fn buffer(origin: DimensionParameterOrigin, repeated: bool) -> SchemaDraft {
        SchemaDraft {
            dimension_parameters: (0..2)
                .map(|id| DimensionParameterDeclaration {
                    id: DimensionParameterId::new(id),
                    origin,
                    lifetime: DimensionLifetime::Turn,
                    lower_bound: DimensionExpr::Constant(0),
                    upper_bound: None,
                })
                .collect(),
            body: SchemaBody::Matrix {
                element: Box::new(SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W8)),
                dimensions: Box::new([
                    DimensionExpr::Parameter(DimensionParameterId::new(0)),
                    DimensionExpr::Parameter(DimensionParameterId::new(if repeated {
                        0
                    } else {
                        1
                    })),
                ]),
            },
        }
    }
    fn carrier(
        second: DimensionParameterOrigin,
        repeated: bool,
        normalized: bool,
    ) -> mech_core::Schema {
        let mut dimensions = Vec::new();
        let fields = [
            buffer(DimensionParameterOrigin::Inferred, false),
            buffer(second, repeated),
        ]
        .iter()
        .map(|schema| {
            if normalized {
                embed(schema, &mut dimensions, anchor()).unwrap()
            } else {
                embed_schema_draft(schema, &mut dimensions, anchor()).unwrap()
            }
        })
        .collect();
        SchemaDraft {
            dimension_parameters: dimensions.into_boxed_slice(),
            body: SchemaBody::Tuple(fields),
        }
        .finalize()
        .unwrap()
    }
    #[test]
    fn fresh_and_projected_arguments_have_the_same_free_axis_order() {
        use DimensionParameterOrigin::{Explicit, Inferred};
        assert_ne!(
            carrier(Inferred, false, false),
            carrier(Explicit, false, false)
        );
        assert_eq!(
            carrier(Inferred, false, true),
            carrier(Explicit, false, true)
        );
        assert_eq!(carrier(Inferred, true, true), carrier(Explicit, true, true));
        assert_ne!(
            carrier(Explicit, true, true),
            carrier(Explicit, false, true)
        );
    }
    #[test]
    fn constrained_or_persistent_arguments_keep_their_declarations() {
        for kind in 0..3 {
            let mut schema = buffer(DimensionParameterOrigin::Explicit, false);
            match kind {
                0 => schema.dimension_parameters[0].lower_bound = DimensionExpr::Constant(1),
                1 => {
                    schema.dimension_parameters[1].upper_bound = Some(DimensionExpr::Constant(320))
                }
                _ => schema.dimension_parameters[1].lifetime = DimensionLifetime::Activation,
            }
            let mut dimensions = Vec::new();
            assert_eq!(
                embed(&schema, &mut dimensions, anchor()).unwrap(),
                schema.body
            );
            assert_eq!(dimensions.as_slice(), schema.dimension_parameters.as_ref());
        }
    }
}
