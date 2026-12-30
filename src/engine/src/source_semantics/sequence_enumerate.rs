//! One-based positions use the same order as ordinary generators and indexing.
use super::*;

fn row_schema(
    element: &SchemaDraft,
    length: Option<u64>,
    syntax: &SyntaxNode,
) -> Result<SchemaDraft, SourceSemanticError> {
    let mut parameters = element.dimension_parameters.to_vec();
    let length = if let Some(length) = length {
        DimensionExpr::Constant(length)
    } else {
        let id = DimensionParameterId::new(
            u32::try_from(parameters.len()).map_err(|_| unsupported(syntax, "too many axes"))?,
        );
        parameters.push(DimensionParameterDeclaration {
            id,
            origin: DimensionParameterOrigin::Inferred,
            lifetime: DimensionLifetime::Turn,
            lower_bound: DimensionExpr::Constant(0),
            upper_bound: None,
        });
        DimensionExpr::Parameter(id)
    };
    Ok(SchemaDraft {
        dimension_parameters: parameters.into_boxed_slice(),
        body: SchemaBody::Matrix {
            element: Box::new(element.body.clone()),
            dimensions: Box::new([DimensionExpr::Constant(1), length]),
        },
    })
}

impl SemanticBuilder {
    pub(in super::super) fn enumerate_value(
        &mut self,
        value: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (value, element, length) = self.enumerable_sequence(value, syntax)?;
        self.enumerated_row(value, element, length, syntax)
    }

    fn enumerable_sequence(
        &mut self,
        mut value: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<(PendingValue, SchemaDraft, Option<u64>), SourceSemanticError> {
        let schema = self.schema_draft_of(value)?;
        let (element, length) = match &schema.body {
            SchemaBody::Matrix {
                element,
                dimensions,
            } => {
                let fixed = dimensions.iter().try_fold(1_u64, |count, axis| match axis {
                    DimensionExpr::Constant(extent) => count.checked_mul(*extent),
                    _ => None,
                });
                (
                    canonical_component_schema_draft(&schema, element, syntax)?,
                    fixed,
                )
            }
            SchemaBody::String => {
                let element = schema.into_owned();
                // Collect graphemes once, so successive positions don't rescan
                // the prefix of a Unicode String.
                value = self.collection_identity_row(
                    value,
                    element.clone(),
                    row_schema(&element, None, syntax)?,
                    syntax,
                )?;
                (element, None)
            }
            _ => {
                return Err(SourceSemanticError {
                    code: "source-semantics/incompatible-enumerate-kind",
                    message: "enumerate requires a sequence or String".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        };
        Ok((value, element, length))
    }

    fn enumerate_positions(
        &mut self,
        source: PendingValue,
        position: &SchemaDraft,
        length: Option<u64>,
        syntax: &SyntaxNode,
    ) -> Result<(PendingValue, PendingValue), SourceSemanticError> {
        let zero = self.constant(BuiltinSchema::U64, ValueDataDraft::U64(0));
        let end = if let Some(length) = length {
            self.constant(BuiltinSchema::U64, ValueDataDraft::U64(length))
        } else {
            self.emit_enumerate_call("sequence/length", vec![source], syntax)?
        };
        let range_length = length.and_then(|length| length.checked_add(1));
        // Inclusive 0..=length always has a valid range, even for empty input.
        // Filter out zero before the first position can select from the source.
        let positions = self.emit_with_schema_draft(
            "range/inclusive",
            vec![zero, end],
            row_schema(position, range_length, syntax)?,
            syntax,
            "enumerate-positions",
            None,
        );
        Ok((positions, zero))
    }

    fn enumerated_row(
        &mut self,
        source: PendingValue,
        element: SchemaDraft,
        length: Option<u64>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let anchor = SourceSemanticAnchor::for_node(syntax);
        let position_schema = builtin_schema_draft(BuiltinSchema::U64);
        let pair = function_argument_shape::tuple([position_schema.clone(), element], anchor)?;
        let output = row_schema(&pair, length, syntax)?;
        let (positions, zero) =
            self.enumerate_positions(source, &position_schema, length, syntax)?;
        let id = self.collection_block_id(syntax)?;
        let start = self.nodes.len();
        let position = PendingValue::Node(start as u32);
        self.nodes.push(PendingNode {
            body: PendingNodeBody::CollectionBinding,
            inferable_projection: false,
            inputs: Vec::new(),
            schema: position_schema.into(),
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: String::new(),
                role: "enumerate-position",
                detail: None,
                anchor,
            },
        });
        let mut events = vec![(
            self.nodes.len(),
            Qualifier::Generator {
                source: positions,
                pattern: CollectionPattern::Bind {
                    local: 0,
                    schema: position,
                },
            },
        )];
        let candidate = (|| {
            let present = self.emit_enumerate_call("compare/gt", vec![position, zero], syntax)?;
            events.push((self.nodes.len(), Qualifier::Filter(present)));
            let item = self.select_values(source, vec![Some(position)], syntax)?;
            let pair = self.emit_with_schema_draft(
                "core/composite-pack",
                vec![position, item],
                pair,
                syntax,
                "enumerate-pair",
                None,
            );
            self.finish_collection(
                syntax,
                SourceSemanticNode::collection(syntax, "matrix/comprehension"),
                id,
                start,
                events,
                crate::ComprehensionKind::Matrix,
                output.into(),
                pair,
                None,
            )
        })();
        if candidate.is_err() {
            self.nodes.truncate(start);
        }
        candidate
    }

    fn emit_enumerate_call(
        &mut self,
        name: &str,
        inputs: Vec<PendingValue>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (inputs, output) = self
            .resolve_maintained_call(name, inputs, syntax)?
            .ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    format!("enumerate operation {name} is unavailable"),
                )
            })?;
        Ok(self.emit_with_schema_draft(name, inputs, output, syntax, "enumerate", None))
    }
}
