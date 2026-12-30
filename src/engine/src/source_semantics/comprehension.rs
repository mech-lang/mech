use super::*;
use crate::artifact::PatternComponent;
#[path = "sequence_enumerate.rs"]
mod sequence_enumerate;
use crate::{
    CollectionPattern, ComprehensionDeclaration, ComprehensionOperation, ComprehensionStep,
    ComprehensionValue,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PendingCollectionValue {
    Constant(usize),
    Input(u16),
    Local(u32),
}

/// The receiver either stores complete items or joins matrix-valued
/// yields side by side. A fixed outer extent constrains the completed value.
#[derive(Clone, Copy, Default)]
pub(super) struct CollectionShape {
    pub(super) blocks: bool,
    pub(super) rows: Option<u64>,
    pub(super) columns: Option<u64>,
}

pub(super) struct PendingComprehension {
    pub(super) id: crate::ControlBlockId,
    pub(super) kind: crate::ComprehensionKind,
    pub(super) steps: Box<[PendingComprehensionStep]>,
    pub(super) yield_value: PendingCollectionValue,
}

pub(super) enum PendingComprehensionStep {
    Generator {
        source: PendingCollectionValue,
        pattern: CollectionPattern<SchemaDraft, PendingCollectionValue>,
    },
    Operation(PendingComprehensionOperation),
    Filter(PendingCollectionValue),
}

pub(super) struct PendingComprehensionOperation {
    pub(super) local: u32,
    pub(super) body: PendingControlOperationBody,
    pub(super) inputs: Box<[PendingCollectionValue]>,
    pub(super) schema: SchemaDraft,
}

impl PendingComprehension {
    pub(super) fn visit_schemas(
        &self,
        constants: &[PendingConstant],
        visit: &mut impl FnMut(SourceSchemaRef<'_>),
    ) {
        for step in &self.steps {
            match step {
                PendingComprehensionStep::Generator { pattern, .. } => {
                    pattern.bindings(&mut |_, schema| visit(schema.into()));
                }
                PendingComprehensionStep::Filter(_) => {}
                PendingComprehensionStep::Operation(operation) => {
                    visit((&operation.schema).into());
                    match &operation.body {
                        PendingControlOperationBody::Operation { .. }
                        | PendingControlOperationBody::Recur(_)
                        | PendingControlOperationBody::Suspend
                        | PendingControlOperationBody::Assert
                        | PendingControlOperationBody::Publish => {}
                        PendingControlOperationBody::Match(nested) => {
                            nested.visit_schemas(constants, visit);
                        }
                        PendingControlOperationBody::Comprehension(nested) => {
                            nested.visit_schemas(constants, visit);
                        }
                        PendingControlOperationBody::Iteration(nested) => {
                            nested.visit_schemas(constants, visit)
                        }
                    }
                }
            }
        }
    }
}
pub(super) type SourcePattern = CollectionPattern<PendingValue, PendingValue>;

pub(super) enum CollectionYield {
    Expression(Option<ExpressionSyntax>),
    MapEntry(MapEntrySyntax),
}

impl SourceSemanticNode {
    fn collection(syntax: &SyntaxNode, operation: &str) -> Self {
        Self {
            operation: operation.to_owned(),
            role: "comprehension",
            detail: None,
            anchor: SourceSemanticAnchor::for_node(syntax),
        }
    }
}

// Retain the declaration environment's decisions when a pattern was
// checked in a linked module. The same lexical walk binds both cases.
struct PatternScope<'a> {
    names: &'a mut BTreeMap<String, PendingValue>,
    checked: Option<&'a BTreeMap<String, SchemaDraft>>,
    // A retained activation checks each comparison in the enclosing frame,
    // before any of this pattern's bindings become visible.
    samples: Option<&'a mut Vec<ExpressionSyntax>>,
}

impl PatternScope<'_> {
    fn annotation(
        &self,
        builder: &SemanticBuilder,
        name: &str,
        annotation: &KindAnnotationSyntax,
    ) -> Result<SchemaDraft, SourceSemanticError> {
        match self.checked {
            Some(fields) => fields.get(name).cloned().ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(annotation.syntax()),
                    format!("missing checked pattern annotation for {name}"),
                )
            }),
            None => builder.annotation_schema_draft(annotation),
        }
    }
}

pub(crate) fn generator_bindings(
    pattern: &PatternSyntax,
) -> Result<Vec<(String, Option<KindAnnotationSyntax>)>, SourceSemanticError> {
    let mut bindings = Vec::new();
    collect_pattern_bindings(pattern, &mut bindings)?;
    Ok(bindings
        .into_iter()
        .map(|b| (b.name, b.annotation))
        .collect())
}

/// Only an explicit annotation fixes the receiver's storage in advance.
/// Inferred bindings keep the dimensions of the actual producer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GeneratorAnnotation {
    pub(crate) kind: crate::draft16::Kind,
    schema: SchemaDraft,
}

/// A generator freezes lexical slots before the yield is checked.
/// Graph node indices only exist when the checked loop is emitted.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GeneratorLayout {
    anchor: SourceSemanticAnchor,
    subject: crate::draft16::Kind,
    pub(crate) slots: CollectionPattern<
        Option<Box<GeneratorAnnotation>>,
        crate::MatchPatternValue<Box<(SchemaDraft, ValueDataDraft)>>,
    >,
    pub(crate) names: Vec<String>,
    pub(crate) comparisons: Vec<(crate::draft16::Expr, crate::draft16::Kind)>,
}

impl GeneratorLayout {
    pub(crate) fn len(&self) -> usize {
        self.names.len()
    }

    pub(crate) fn resolve(
        module: Option<&crate::draft16::Module>,
        pattern: &crate::draft16::GeneratorPattern,
        subject: &crate::draft16::Kind,
    ) -> crate::draft16::CheckResult<Self> {
        Self::resolve_in(module, pattern, subject, &BTreeMap::new())
    }

    pub(crate) fn resolve_in(
        module: Option<&crate::draft16::Module>,
        pattern: &crate::draft16::GeneratorPattern,
        subject: &crate::draft16::Kind,
        preceding: &BTreeMap<String, crate::draft16::Kind>,
    ) -> crate::draft16::CheckResult<Self> {
        use crate::MatchPatternValue as Operand;
        let node = pattern.syntax.syntax();
        let anchor = SourceSemanticAnchor::for_node(node);
        let mut builder = SemanticBuilder::new(anchor);
        if let Some(module) = module {
            builder.types.clone_from(&module.types);
            builder
                .imported_enum_qualifiers
                .clone_from(&module.imported_enum_qualifiers);
        }
        let checked = pattern
            .annotations
            .iter()
            .map(|(name, kind)| {
                Ok((
                    name.clone(),
                    SemanticBuilder::checked_frame_schema(kind, node)?,
                ))
            })
            .collect::<Result<BTreeMap<_, _>, SourceSemanticError>>()?;
        let schema = SemanticBuilder::checked_frame_schema(subject, node)?;
        // Only bindings established by earlier qualifiers compare here.
        // An outer variable with the same spelling is shadowed as usual.
        let mut names = BTreeMap::new();
        let mut locals = Vec::new();
        let mut comparisons = Vec::new();
        for name in &pattern.names {
            if let Some(kind) = preceding.get(name) {
                let id = builder.inputs.len();
                builder.inputs.push(PendingInput {
                    name: name.clone(),
                    schema: SemanticBuilder::checked_frame_schema(kind, node)?.into(),
                    anchor,
                });
                names.insert(
                    name.clone(),
                    PendingValue::Input(
                        u32::try_from(id)
                            .map_err(|_| unsupported(node, "too many comparison inputs"))?,
                    ),
                );
                comparisons.push((crate::draft16::Expr::Name(name.clone()), kind.clone()));
            } else {
                locals.push(name.clone());
            }
        }
        let mut expressions = Vec::new();
        let layout = builder.collection_pattern_in(
            &pattern.syntax,
            &schema,
            0,
            &mut PatternScope {
                names: &mut names,
                checked: Some(&checked),
                samples: Some(&mut expressions),
            },
        )?;
        let invalid = || {
            unsupported(
                node,
                "a generator requires lexical bindings and local comparisons",
            )
        };
        if builder.inputs.len() != comparisons.len() + expressions.len()
            || names.len() != pattern.names.len()
            || builder.nodes.len() != locals.len()
        {
            return Err(invalid().into());
        }
        for ((_, kind), input) in comparisons.iter_mut().zip(&builder.inputs) {
            if *kind == crate::draft16::Kind::Dynamic {
                *kind = crate::draft16::payload_kind(
                    &input.schema.body,
                    &input.schema.dimension_parameters,
                )
                .map_err(|_| invalid())?;
            }
        }
        for expr in expressions {
            let schema = &builder.inputs[comparisons.len()].schema;
            let kind = crate::draft16::payload_kind(&schema.body, &schema.dimension_parameters)
                .map_err(|_| invalid())?;
            let operand = module.ok_or_else(invalid)?.resolve_operand(expr.syntax())?;
            comparisons.push((operand, kind));
        }
        let mut next = 0;
        let slots = layout.try_map(
            &mut |local, value| {
                let name = locals.get(local as usize).ok_or_else(invalid)?;
                if local != next || names.get(name) != Some(value) {
                    return Err(invalid());
                }
                next += 1;
                let binding = if let Some(kind) = pattern.annotations.get(name) {
                    Some(Box::new(GeneratorAnnotation {
                        kind: kind.clone(),
                        schema: builder.schema_draft_of(*value)?.into(),
                    }))
                } else {
                    None
                };
                Ok((local, binding))
            },
            &mut |value| match value {
                PendingValue::Node(index) if (*index as usize) < locals.len() => {
                    Ok(Operand::Binding(*index))
                }
                PendingValue::Input(index) if (*index as usize) < comparisons.len() => Ok(
                    Operand::Input(u16::try_from(*index).map_err(|_| invalid())?),
                ),
                PendingValue::Constant(index) => {
                    let literal = builder.constants.get(*index).ok_or_else(invalid)?;
                    if literal.embedded_constant.is_some() {
                        return Err(invalid());
                    }
                    Ok(Operand::Literal(Box::new((
                        literal.schema.as_ref().clone(),
                        literal.data.clone(),
                    ))))
                }
                _ => Err(invalid()),
            },
        )?;
        Ok(Self {
            anchor,
            subject: subject.clone(),
            names: locals,
            comparisons,
            slots,
        })
    }

    pub(crate) fn infer_element(
        &mut self,
        peer: &crate::draft16::Kind,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        if self.subject == crate::draft16::Kind::Dynamic
            && let CollectionPattern::Bind { schema, .. } = &mut self.slots
            && schema.is_none()
        {
            *schema = Some(Box::new(GeneratorAnnotation {
                kind: peer.clone(),
                schema: SemanticBuilder::checked_frame_schema(peer, syntax)?,
            }));
        }
        Ok(())
    }

    pub(crate) fn has_external_comparisons(&self) -> bool {
        let mut found = false;
        self.slots.visit_operands(&mut |_, _| {}, &mut |value| {
            found |= !matches!(value, crate::MatchPatternValue::Binding(_));
        });
        found
    }

    pub(crate) fn belongs_to(
        &self,
        pattern: &crate::draft16::GeneratorPattern,
        subject: &crate::draft16::Kind,
    ) -> bool {
        let mut used = BTreeSet::new();
        self.slots.visit_operands(&mut |_, _| {}, &mut |value| {
            if let crate::MatchPatternValue::Input(id) = value {
                used.insert(*id as usize);
            }
        });
        self.anchor == SourceSemanticAnchor::for_node(pattern.syntax.syntax())
            && self.subject == *subject
            && used.into_iter().eq(0..self.comparisons.len())
    }
}

/// Specializations may replace abstract dimensions with concrete widths.
/// Preserve the actual component schema including its parameter origins.
fn pattern_component(
    expected: &SchemaDraft,
    step: PatternComponent,
    node: &SyntaxNode,
) -> Result<SchemaDraft, SourceSemanticError> {
    if let (PatternComponent::Payload(_), SchemaBody::Option(body)) = (step, &expected.body) {
        let subject = canonical_component_schema_draft(expected, body, node)?;
        return pattern_component(&subject, step, node);
    }
    let child = step
        .body(&expected.body)
        .ok_or_else(|| unsupported(node, "pattern does not match its source schema"))?;
    let schema = canonical_component_schema_draft(expected, child, node)?;
    if matches!(step, PatternComponent::Rest) {
        dynamic_row_schema(&schema, node)
    } else {
        Ok(schema)
    }
}

pub(super) enum Qualifier {
    Generator {
        source: PendingValue,
        pattern: SourcePattern,
    },
    Filter(PendingValue),
}

fn assign_pattern_binding_locals(
    pattern: &SourcePattern,
    start: u32,
    next_local: &mut u32,
    local_ids: &mut BTreeMap<u32, u32>,
    syntax: &SyntaxNode,
) -> Result<(), SourceSemanticError> {
    let mut bindings = Vec::new();
    pattern.bindings(&mut |local, _| bindings.push(local));
    for local in bindings {
        let node = start
            .checked_add(local)
            .ok_or_else(|| unsupported(syntax, "collection local identity space was exhausted"))?;
        if local_ids.insert(node, *next_local).is_some() {
            return Err(internal(
                SourceSemanticAnchor::for_node(syntax),
                "collection binding received more than one local identity".to_owned(),
            ));
        }
        *next_local = next_local
            .checked_add(1)
            .ok_or_else(|| unsupported(syntax, "collection local identity space was exhausted"))?;
    }
    Ok(())
}

fn assign_qualifier_locals(
    qualifier: &Qualifier,
    start: u32,
    next_local: &mut u32,
    local_ids: &mut BTreeMap<u32, u32>,
    syntax: &SyntaxNode,
) -> Result<(), SourceSemanticError> {
    if let Qualifier::Generator { pattern, .. } = qualifier {
        assign_pattern_binding_locals(pattern, start, next_local, local_ids, syntax)?;
    }
    Ok(())
}

fn remap_pattern_binding_locals(
    pattern: &mut CollectionPattern<SchemaDraft, PendingCollectionValue>,
    start: u32,
    local_ids: &BTreeMap<u32, u32>,
    syntax: &SyntaxNode,
) -> Result<(), SourceSemanticError> {
    match pattern {
        CollectionPattern::Wildcard | CollectionPattern::Equal(_) => {}
        CollectionPattern::Bind { local, .. } => {
            let node = start.checked_add(*local).ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "collection binding identity overflowed during canonical remapping".to_owned(),
                )
            })?;
            *local = *local_ids.get(&node).ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "collection binding was absent from the canonical local schedule".to_owned(),
                )
            })?;
        }
        CollectionPattern::Enum { payload, .. } => {
            if let Some(payload) = payload {
                remap_pattern_binding_locals(payload, start, local_ids, syntax)?;
            }
        }
        CollectionPattern::Tuple(items) => {
            for item in items {
                remap_pattern_binding_locals(item, start, local_ids, syntax)?;
            }
        }
        CollectionPattern::Array {
            prefix,
            rest,
            suffix,
        } => {
            for item in prefix {
                remap_pattern_binding_locals(item, start, local_ids, syntax)?;
            }
            if let Some(rest) = rest {
                remap_pattern_binding_locals(rest, start, local_ids, syntax)?;
            }
            for item in suffix {
                remap_pattern_binding_locals(item, start, local_ids, syntax)?;
            }
        }
    }
    Ok(())
}

fn require_preceding_collection_inputs(
    inputs: Box<[PendingCollectionValue]>,
    local: u32,
    syntax: &SyntaxNode,
) -> Result<Box<[PendingCollectionValue]>, SourceSemanticError> {
    if inputs
        .iter()
        .any(|input| matches!(input, PendingCollectionValue::Local(input) if *input >= local))
    {
        return Err(unsupported(
            syntax,
            "computed pattern operations cannot depend on bindings declared by the same generator",
        ));
    }
    Ok(inputs)
}

fn lexical_variable_name(variable: &VariableSyntax) -> Option<String> {
    let VariableStemSyntax::Identifier(name) = variable.stem()? else {
        return None;
    };
    node_text(name.syntax()).ok()
}

fn comparison_factor(formula: &FormulaSyntax) -> Option<(&FactorSyntax, VariableSyntax)> {
    let FormulaSyntax::Factor(factor) = formula else {
        return None;
    };
    let FactorValueSyntax::Variable(variable) = factor.value()? else {
        return None;
    };
    (factor.transpose().is_none() && variable.annotation().is_none())
        .then_some((factor, variable))
}

/// Only a direct comparison in the following filter group can supply
/// a context for an unannotated bare range. Each caller supplies its
/// resolved binding environment. Never evaluate a filter to infer a type.
pub(crate) fn unsigned_range_filter<'a>(
    pattern: &PatternSyntax,
    qualifiers: impl Iterator<Item = &'a mech_syntax::document::ComprehensionQualifierSyntax>,
    shadowed: impl Fn(&str) -> bool,
    annotation: impl Fn(&KindAnnotationSyntax) -> bool,
    peer_is_unsigned: impl Fn(&str, &FactorSyntax) -> bool,
) -> Option<bool> {
    let PatternValueSyntax::Expression(expression) = pattern.value()? else {
        return None;
    };
    let variable = standalone_pattern_variable(&expression)?;
    let name = lexical_variable_name(&variable)?;
    if shadowed(&name) {
        return None;
    }
    if let Some(declared) = variable.annotation() {
        return Some(annotation(&declared));
    }
    Some(
        qualifiers
            .map_while(|qualifier| match qualifier.value()? {
                ComprehensionQualifierValueSyntax::Filter(filter) => Some(filter),
                _ => None,
            })
            .any(|filter| {
                let Some(ExpressionBodySyntax::Formula(FormulaSyntax::Comparison(comparison))) =
                    filter.body()
                else {
                    return false;
                };
                let operands = comparison.operands();
                let [left, right] = operands.as_slice() else {
                    return false;
                };
                if !matches!(comparison.operators().as_slice(), [operator] if
            matches!(OperatorSyntax::cast(operator.syntax().clone()).and_then(|op| op.semantic()),
                Some(CanonicalOperator::EqualTo | CanonicalOperator::NotEqual
                    | CanonicalOperator::LessThan | CanonicalOperator::LessThanEqual
                    | CanonicalOperator::GreaterThan | CanonicalOperator::GreaterThanEqual)))
                {
                    return false;
                }
                [(left, right), (right, left)]
                    .into_iter()
                    .any(|(binder, peer)| {
                        comparison_factor(binder).is_some_and(|(factor, variable)| {
                            factor.member_suffixes().next().is_none()
                                && lexical_variable_name(&variable).as_ref() == Some(&name)
                        }) && comparison_factor(peer).is_some_and(|(factor, variable)| {
                            lexical_variable_name(&variable).is_some_and(|other| {
                                other != name && peer_is_unsigned(&other, factor)
                            })
                        })
                    })
            }),
    )
}

/// Keep the location and meaning of a rest marker identical while
/// resolving lexical owners and while building the executable pattern.
fn array_pattern<S, V, E>(
    array: &mech_syntax::document::ArrayPatternSyntax,
    error: impl Fn(&SyntaxNode, &str) -> E,
    mut lower: impl FnMut(&PatternSyntax, bool) -> Result<CollectionPattern<S, V>, E>,
) -> Result<CollectionPattern<S, V>, E> {
    let mut prefix = Vec::new();
    let mut suffix = Vec::new();
    let mut rest = None;
    let mut bind_rest = false;
    for item in array.elements() {
        if item.spread().is_some() || item.rest().is_some() {
            if rest.is_some() || bind_rest {
                return Err(error(
                    item.syntax(),
                    "an array pattern has one rest position",
                ));
            }
            if let Some(pattern) = item.pattern() {
                rest = Some(Box::new(lower(&pattern, true)?));
            } else if item.rest().is_some() {
                bind_rest = true;
            } else {
                rest = Some(Box::new(CollectionPattern::Wildcard));
            }
        } else if let Some(pattern) = item.pattern() {
            if bind_rest {
                rest = Some(Box::new(lower(&pattern, true)?));
                bind_rest = false;
            } else {
                let pattern = lower(&pattern, false)?;
                if rest.is_some() {
                    suffix.push(pattern);
                } else {
                    prefix.push(pattern);
                }
            }
        }
    }
    if bind_rest {
        return Err(error(
            array.syntax(),
            "array rest marker requires a pattern",
        ));
    }
    Ok(CollectionPattern::Array {
        prefix: prefix.into_boxed_slice(),
        rest,
        suffix: suffix.into_boxed_slice(),
    })
}

fn unsupported(syntax: &SyntaxNode, message: &str) -> SourceSemanticError {
    SourceSemanticError {
        code: "source-semantics/unsupported-comprehension-control",
        message: message.to_owned(),
        anchor: SourceSemanticAnchor::for_node(syntax),
    }
}

pub(super) fn canonical_component_schema_draft(
    parent: &SchemaDraft,
    body: &SchemaBody,
    syntax: &SyntaxNode,
) -> Result<SchemaDraft, SourceSemanticError> {
    let component = parent.finalize_body(body.clone()).map_err(|error| {
        internal(
            SourceSemanticAnchor::for_node(syntax),
            format!("unable to canonicalize collection component schema: {error:?}"),
        )
    })?;
    Ok(SchemaDraft {
        body: component.body().clone(),
        dimension_parameters: component
            .dimension_parameters()
            .iter()
            .enumerate()
            .map(|(id, parameter)| DimensionParameterDeclaration {
                id: DimensionParameterId::new(id as u32),
                origin: DimensionParameterOrigin::Explicit,
                lifetime: parameter.lifetime(),
                lower_bound: parameter.lower_bound().clone(),
                upper_bound: parameter.upper_bound().cloned(),
            })
            .collect(),
    })
}

fn set_yield_schema(
    element: &SchemaDraft,
    syntax: &SyntaxNode,
) -> Result<SchemaDraft, SourceSemanticError> {
    // A selected scalar can still carry the axes of its source matrix.
    // Only parameters used by the actual set element matter here.
    let element = canonical_component_schema_draft(element, &element.body, syntax)?;
    if !element.dimension_parameters.is_empty()
        && !(crate::artifact::is_u64_row_key(&element.body)
            && element
                .dimension_parameters
                .iter()
                .all(|p| p.lifetime == DimensionLifetime::Turn))
    {
        return Err(unsupported(
            syntax,
            "collection elements require a closed shape",
        ));
    }
    if is_dynamic_schema_draft(&element) {
        return Ok(element);
    }
    require_keyable_set_element(&element.body, &element.dimension_parameters, syntax)?;
    Ok(SchemaDraft {
        dimension_parameters: element.dimension_parameters,
        body: SchemaBody::Set {
            element: Box::new(element.body),
            cardinality: CardinalitySpec::Dynamic { upper_bound: None },
        },
    })
}

pub(super) fn dynamic_row_schema(
    element: &SchemaDraft,
    syntax: &SyntaxNode,
) -> Result<SchemaDraft, SourceSemanticError> {
    matrix_schema(element, &[Some(1), None], syntax)
}

/// A free axis is a distinct component of the produced value's shape.
/// Its lower bound is only a planning seed. Keep any fixed neighboring
/// dimensions and parameters belonging to the element.
pub(super) fn matrix_schema(
    element: &SchemaDraft,
    axes: &[Option<u64>],
    syntax: &SyntaxNode,
) -> Result<SchemaDraft, SourceSemanticError> {
    let mut parameters = element.dimension_parameters.to_vec();
    let mut dimensions = Vec::with_capacity(axes.len());
    for axis in axes {
        if let Some(n) = axis {
            dimensions.push(DimensionExpr::Constant(*n));
            continue;
        }
        let index = u32::try_from(parameters.len()).map_err(|_| {
            internal(
                SourceSemanticAnchor::for_node(syntax),
                "matrix dimension identity space was exhausted".to_owned(),
            )
        })?;
        let extent = DimensionParameterId::new(index);
        parameters.push(DimensionParameterDeclaration {
            id: extent,
            origin: DimensionParameterOrigin::Inferred,
            lifetime: DimensionLifetime::Turn,
            lower_bound: DimensionExpr::Constant(0),
            upper_bound: None,
        });
        dimensions.push(DimensionExpr::Parameter(extent));
    }
    Ok(SchemaDraft {
        dimension_parameters: parameters.into_boxed_slice(),
        body: SchemaBody::Matrix {
            element: Box::new(element.body.clone()),
            dimensions: dimensions.into_boxed_slice(),
        },
    })
}

impl SemanticBuilder {
    pub(super) fn collection_block_id(
        &mut self,
        syntax: &SyntaxNode,
    ) -> Result<crate::ControlBlockId, SourceSemanticError> {
        self.check_control_depth(syntax)?;
        self.begin_control_tree();
        let id = self.next_control_block;
        self.next_control_block = id
            .checked_add(1)
            .filter(|id| *id as usize <= crate::MAX_CONTROL_BLOCKS)
            .ok_or_else(|| unsupported(syntax, "control block identity space was exhausted"))?;
        Ok(crate::ControlBlockId(id))
    }

    /// Materialize canonical Set iteration in a row; element conversions then
    /// follow the ordinary matrix annotation path.
    pub(super) fn set_row(
        &mut self,
        value: PendingValue,
        source: SchemaDraft,
        columns: &DimensionExpr,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let SchemaBody::Set {
            element,
            cardinality,
        } = &source.body
        else {
            unreachable!("set row requires a Set source")
        };
        let binding = canonical_component_schema_draft(&source, element, syntax)?;
        let mut parameters = binding.dimension_parameters.to_vec();
        let width = match (cardinality, columns) {
            (CardinalitySpec::Exact(DimensionExpr::Constant(width)), _)
            | (_, DimensionExpr::Constant(width)) => DimensionExpr::Constant(*width),
            (cardinality, _) => {
                // The row witnesses its own width through the number of yielded
                // elements. A bound that depends on the input set's shape has
                // no corresponding witness in the result schema.
                let upper_bound = match cardinality {
                    CardinalitySpec::Exact(width) => Some(width),
                    CardinalitySpec::Dynamic { upper_bound } => upper_bound.as_ref(),
                }
                .and_then(|bound| mech_core::normalize_dimension(bound, 0).ok());
                let id =
                    DimensionParameterId::new(u32::try_from(parameters.len()).map_err(|_| {
                        unsupported(syntax, "set row dimension identity space was exhausted")
                    })?);
                parameters.push(DimensionParameterDeclaration {
                    id,
                    origin: DimensionParameterOrigin::Inferred,
                    lifetime: DimensionLifetime::Turn,
                    lower_bound: DimensionExpr::Constant(0),
                    upper_bound,
                });
                DimensionExpr::Parameter(id)
            }
        };
        let output = SchemaDraft {
            dimension_parameters: parameters.into_boxed_slice(),
            body: SchemaBody::Matrix {
                element: Box::new(binding.body.clone()),
                dimensions: Box::new([DimensionExpr::Constant(1), width]),
            },
        };
        self.collection_identity_row(value, binding, output, syntax)
    }

    fn collection_identity_row(
        &mut self,
        value: PendingValue,
        element: SchemaDraft,
        output: SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let id = self.collection_block_id(syntax)?;
        Ok(self.emit_collection(
            SourceSemanticNode::collection(syntax, "matrix/comprehension"),
            vec![value],
            output.into(),
            PendingComprehension {
                id,
                kind: crate::ComprehensionKind::Matrix,
                steps: Box::new([PendingComprehensionStep::Generator {
                    source: PendingCollectionValue::Input(0),
                    pattern: CollectionPattern::Bind { local: 0, schema: element },
                }]),
                yield_value: PendingCollectionValue::Local(0),
            },
        ))
    }

    /// Table annotations name the fields of a tuple vector in positional order.
    /// Lower each field through the ordinary collection and table operations.
    pub(super) fn table_from_tuple_rows(
        &mut self,
        value: PendingValue,
        expected: &SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<Option<PendingValue>, SourceSemanticError> {
        let source = self.schema_draft_of(value)?.into_owned();
        let SchemaBody::Matrix { element, dimensions } = &source.body else {
            return Ok(None);
        };
        let SchemaBody::Tuple(items) = element.as_ref() else {
            return Ok(None);
        };
        let SchemaBody::Table { columns, rows } = &expected.body else {
            return Ok(None);
        };
        let anchor = SourceSemanticAnchor::for_node(syntax);
        let incompatible = |message| SourceSemanticError {
            code: "source-semantics/incompatible-table-row-kind",
            message,
            anchor,
        };
        let extent = mech_core::table_vector_axis(dimensions)
            .ok_or_else(|| incompatible("table rows require a vector of tuples".to_owned()))?;
        if items.len() != columns.len() {
            return Err(incompatible(format!(
                "table declares {} columns but each tuple has {} fields",
                columns.len(),
                items.len(),
            )));
        }
        let output_extent = match rows {
            CardinalitySpec::Dynamic { upper_bound: None } => extent.clone(),
            CardinalitySpec::Exact(DimensionExpr::Constant(expected)) => {
                if let DimensionExpr::Constant(actual) = extent
                    && actual != expected
                {
                    return Err(SourceSemanticError {
                        code: "source-semantics/incompatible-annotation-shape",
                        message: format!("table requires {expected} rows but the vector has {actual}"),
                        anchor,
                    });
                }
                DimensionExpr::Constant(*expected)
            }
            _ => return Ok(None),
        };
        let row = canonical_component_schema_draft(&source, element, syntax)?;
        let mut vectors = Vec::with_capacity(columns.len());
        for (index, column) in columns.iter().enumerate() {
            if !mech_core::is_table_vector_element(&column.schema) {
                return Err(incompatible(format!(
                    "table column {} requires a supported scalar kind",
                    column.name,
                )));
            }
            let ordinal = self.constant_exact(
                SchemaBody::Index,
                ValueDataDraft::Index(index as u64 + 1),
            );
            let (operation, selectors, field) =
                self.prepare_selection_schema(row.clone().into(), vec![Some(ordinal)], syntax)?;
            let (Some(operation), [PendingValue::Constant(selector)]) =
                (operation, selectors.as_slice())
            else {
                return Err(internal(anchor, "tuple column requires a constant field selection".to_owned()));
            };
            let contract = self.source_operation_contract(operation, 2, &field)
                .ok_or_else(|| internal(anchor, "tuple column selection has no contract".to_owned()))?;
            let mut steps = vec![
                PendingComprehensionStep::Generator {
                    source: PendingCollectionValue::Input(0),
                    pattern: CollectionPattern::Bind { local: 0, schema: row.clone() },
                },
                PendingComprehensionStep::Operation(PendingComprehensionOperation {
                    local: 1,
                    body: PendingControlOperationBody::Operation {
                        operation: operation_reference(operation),
                        contract,
                    },
                    inputs: Box::new([
                        PendingCollectionValue::Local(0),
                        PendingCollectionValue::Constant(*selector),
                    ]),
                    schema: field.clone(),
                }),
            ];
            let mut yield_value = PendingCollectionValue::Local(1);
            if field.body != column.schema {
                let target = canonical_component_schema_draft(expected, &column.schema, syntax)?;
                let source_type = ResolvedType::from_schema_body(&field.body, &field.dimension_parameters)
                    .map_err(|error| internal(anchor, error.to_string()))?;
                let target_type = ResolvedType::from_schema_body(&target.body, &target.dimension_parameters)
                    .map_err(|error| internal(anchor, error.to_string()))?;
                plan_explicit_cast(&source_type, &target_type).map_err(|_| {
                    incompatible(format!("tuple field {} cannot convert to column {}", index + 1, column.name))
                })?;
                let contract = self.source_operation_contract("convert/kind", 1, &target)
                    .ok_or_else(|| internal(anchor, "table field conversion has no contract".to_owned()))?;
                steps.push(PendingComprehensionStep::Operation(PendingComprehensionOperation {
                    local: 2,
                    body: PendingControlOperationBody::Operation {
                        operation: operation_reference("convert/kind"),
                        contract,
                    },
                    inputs: Box::new([yield_value]),
                    schema: target,
                }));
                yield_value = PendingCollectionValue::Local(2);
            }
            let vector = canonical_component_schema_draft(
                &source,
                &SchemaBody::Matrix {
                    element: Box::new(column.schema.clone()),
                    dimensions: Box::new([DimensionExpr::Constant(1), output_extent.clone()]),
                },
                syntax,
            )?;
            let id = self.collection_block_id(syntax)?;
            vectors.push(self.emit_collection(
                SourceSemanticNode::collection(syntax, "matrix/comprehension"),
                vec![value],
                vector.into(),
                PendingComprehension {
                    id,
                    kind: crate::ComprehensionKind::Matrix,
                    steps: steps.into_boxed_slice(),
                    yield_value,
                },
            ));
        }
        let table = canonical_component_schema_draft(
            &source,
            &SchemaBody::Table {
                columns: columns.clone(),
                rows: CardinalitySpec::Exact(output_extent),
            },
            syntax,
        )?;
        Ok(Some(self.emit_with_schema_draft(
            "core/composite-pack",
            vectors,
            table,
            syntax,
            "table",
            Some("column vectors from positional tuple fields".to_owned()),
        )))
    }

    pub(super) fn comprehension(
        &mut self,
        syntax: &SyntaxNode,
        result: CollectionYield,
        qualifiers: Vec<mech_syntax::document::ComprehensionQualifierSyntax>,
        operation: &'static str,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let id = self.collection_block_id(syntax)?;
        let saved = self.bindings.clone();
        let saved_definitions = core::mem::take(&mut self.scope_definitions);
        let start = self.nodes.len();
        self.control_depth += 1;
        self.comprehension_depth += 1;
        let compiled =
            self.collection_body(syntax, result, qualifiers, operation, id, start, expected);
        self.control_depth -= 1;
        self.comprehension_depth -= 1;
        self.bindings = saved;
        self.scope_definitions = saved_definitions;
        compiled
    }

    fn known_unsigned_comparison_peer(&self, name: &str, factor: &FactorSyntax) -> Option<bool> {
        let schema = match self.bindings.get(name) {
            Some(PendingBinding::Value(value) | PendingBinding::MutableLocal(value)) => {
                self.schema_draft_of(*value).ok()?
            }
            Some(PendingBinding::MutableState(state)) => self
                .schema_draft_of(self.current_state_value(*state))
                .ok()?,
            None => self
                .input_schema_overrides
                .get(name)
                .or_else(|| self.input_declarations.get(name))
                .cloned()
                .map(PendingSchema::from)
                .or_else(|| {
                    self.input_by_name
                        .get(name)
                        .map(|id| self.inputs[*id as usize].schema.clone())
                })?,
        };
        let mut suffixes = factor.member_suffixes();
        let Some(suffix) = suffixes.next() else {
            return Some(builtin_schema_for_body(&schema.body) == Some(BuiltinSchema::U64));
        };
        let MemberSuffixSyntax::Member(member) = suffix else {
            return None;
        };
        if member.arguments().is_some() || suffixes.next().is_some() {
            return None;
        }
        let name = node_text(member.name()?.syntax()).ok()?;
        let selected = self
            .select_receiver_member(&schema, &name, member.syntax(), None)
            .ok()?;
        Some(selected.unary_result() == Some(&BuiltinScalarKind::U64.kind_expr()))
    }

    /// A numeric binding over a String matrix tests the fallible cast.
    /// Reuse the optional matrix conversion and the existing refutable
    /// binding so parse failures never become numeric values.
    fn numeric_text_generator(
        &mut self,
        source: PendingValue,
        pattern: &PatternSyntax,
        names: &BTreeMap<String, PendingValue>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let schema = self.schema_draft_of(source)?;
        let SchemaBody::Matrix { element, dimensions } = &schema.body else {
            return Ok(source);
        };
        if element.as_ref() != &SchemaBody::String {
            return Ok(source);
        }
        let Some(PatternValueSyntax::Expression(expression)) = pattern.value() else {
            return Ok(source);
        };
        let Some(variable) = standalone_pattern_variable(&expression) else {
            return Ok(source);
        };
        let Some(name) = lexical_variable_name(&variable) else {
            return Ok(source);
        };
        let Some(annotation) = variable.annotation().filter(|_| !names.contains_key(&name)) else {
            return Ok(source);
        };
        let number = self.annotation_schema_draft(&annotation)?;
        if mech_core::TextNumberKind::from_schema(&number.body).is_none() {
            return Ok(source);
        }
        let target = SchemaDraft {
            body: SchemaBody::Matrix {
                dimensions: dimensions.clone(),
                element: Box::new(SchemaBody::Option(Box::new(number.body))),
            },
            dimension_parameters: schema.dimension_parameters.clone(),
        };
        Ok(self.emit_with_schema_draft(
            "convert/kind",
            vec![source],
            target,
            pattern.syntax(),
            "generator-conversion",
            None,
        ))
    }

    // A full 1..=length generator and a single mask read over the same
    // index expose the cardinality without evaluating the yield. Anything
    // else retains the ordinary executed-geometry check.
    fn indexed_mask_population(&self, events: &[(usize, Qualifier)]) -> Option<u64> {
        let [
            (
                _,
                Qualifier::Generator {
                    source,
                    pattern: CollectionPattern::Bind { schema: index, .. },
                },
            ),
            (_, Qualifier::Filter(test)),
        ] = events
        else {
            return None;
        };
        let inputs = |value: PendingValue, name: &str| {
            let PendingValue::Node(id) = value else {
                return None;
            };
            let node = self.nodes.get(id as usize)?;
            let PendingNodeBody::Operation { operation, .. } = &node.body else {
                return None;
            };
            (operation.canonical_name() == name).then_some(node.inputs.as_slice())
        };
        let [mask, selector] = inputs(*test, "access/scalar")? else {
            return None;
        };
        let [lo, end] = inputs(*source, "range/inclusive")? else {
            return None;
        };
        if index != selector || self.constant_selection_ordinal(*lo) != Some(1) {
            return None;
        }
        let [data] = inputs(*end, "sequence/length")? else {
            return None;
        };
        let count = fixed_matrix_element_count(&self.schema_draft_of(*data).ok()?.into())?;
        if fixed_matrix_element_count(&self.schema_draft_of(*mask).ok()?.into())? != count {
            return None;
        }
        self.mask_population(*mask)
    }

    fn constant_yields(&self, events: &[(usize, Qualifier)]) -> Option<u64> {
        // Bind/wildcard generators over statically sized matrices cannot
        // discard candidates. Preserve their exact Cartesian cardinality so
        // a comprehension can satisfy a closed function or FSM payload kind.
        // Filters and refutable patterns retain runtime-sized results.
        events.iter().try_fold(1_u64, |count, (_, qualifier)| {
            let Qualifier::Generator { source, pattern } = qualifier else {
                return None;
            };
            if !matches!(
                pattern,
                CollectionPattern::Bind { .. } | CollectionPattern::Wildcard
            ) {
                return None;
            }
            let schema = self.schema_draft_of(*source).ok()?;
            let SchemaBody::Matrix { element, dimensions } = &schema.body else {
                return None;
            };
            if let CollectionPattern::Bind { schema: binding, .. } = pattern
                && matches!(element.as_ref(), SchemaBody::Option(inner) if self.schema_draft_of(*binding).ok().is_some_and(|bound| bound.body == **inner)) {
                return None;
            }
            dimensions
                .iter()
                .try_fold(count, |count, dimension| match dimension {
                    DimensionExpr::Constant(extent) => count.checked_mul(*extent),
                    _ => None,
                })
        })
    }

    fn collection_body(
        &mut self,
        syntax: &SyntaxNode,
        result: CollectionYield,
        qualifiers: Vec<mech_syntax::document::ComprehensionQualifierSyntax>,
        operation: &'static str,
        id: crate::ControlBlockId,
        start: usize,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let qualifiers = comprehension_order::schedule(qualifiers, |name| {
            self.bindings.contains_key(name)
                || self.input_schema_overrides.contains_key(name)
                || self.input_declarations.contains_key(name)
                || self.input_by_name.contains_key(name)
        })?;
        let mut events = Vec::new();
        let mut names = BTreeMap::new();
        for (index, qualifier) in qualifiers.iter().enumerate() {
            match self.required(
                qualifier.value(),
                qualifier.syntax(),
                "a collection qualifier",
            )? {
                ComprehensionQualifierValueSyntax::Generator(generator) => {
                    let source = self.required(
                        generator.source(),
                        generator.syntax(),
                        "a generator source",
                    )?;
                    let pattern = self.required(
                        generator.pattern(),
                        generator.syntax(),
                        "a generator pattern",
                    )?;
                    if self.fuse_enumerate_generator(&source, &pattern, start, &mut names, &mut events)? {
                        continue;
                    }
                    let source = if let Some(ExpressionBodySyntax::Range(range)) = source.body()
                        && source.match_arms().is_empty()
                        && range.bounds().iter().all(|bound| bare_unsigned_decimal(bound.syntax()).is_some())
                        && unsigned_range_filter(
                            &pattern,
                            qualifiers[index + 1..].iter(),
                            |name| names.contains_key(name),
                            |annotation| self.annotation_schema_draft(annotation).is_ok_and(|schema|
                                builtin_schema_for_body(&schema.body) == Some(BuiltinSchema::U64)),
                            |name, factor| self.known_unsigned_comparison_peer(name, factor) == Some(true),
                        ) == Some(true)
                    {
                        self.range(&range, true)?
                    } else {
                        self.expression(&source)?.0
                    };
                    let source = self.numeric_text_generator(source, &pattern, &names)?;
                    let element = self.generator_element(source, generator.syntax())?;
                    let pattern = self.collection_pattern(&pattern, &element, start, &mut names)?;
                    // Pattern expressions are ordinary pure lexical operations. Place
                    // their executable steps before this generator so each value is
                    // evaluated in the current outer binding before candidate matching.
                    // Newly declared pattern bindings remain private to the generator
                    // and are omitted from the step stream below.
                    events.push((self.nodes.len(), Qualifier::Generator { source, pattern }));
                }
                ComprehensionQualifierValueSyntax::Definition(definition) => {
                    if definition.mutability_marker().is_some() {
                        return Err(unsupported(
                            definition.syntax(),
                            "collection definitions are immutable lexical values",
                        ));
                    }
                    let (value, _) = self.definition(&definition)?;
                    let variable = self.required(
                        definition.variable(),
                        definition.syntax(),
                        "a lexical definition",
                    )?;
                    let stem =
                        self.required(variable.stem(), variable.syntax(), "a lexical name")?;
                    names.insert(node_text(stem.syntax())?, value);
                }
                ComprehensionQualifierValueSyntax::Filter(filter) => {
                    let value = self.expression(&filter)?.0;
                    let value = self.require_boolean_operand(value, filter.syntax())?;
                    events.push((self.nodes.len(), Qualifier::Filter(value)));
                }
            }
        }
        let constant_yields = self.constant_yields(&events);
        let yield_context = expected
            .and_then(|context| match context {
                ExpectedSchema::MatrixElement(schema) => Some(Ok(schema.clone())),
                ExpectedSchema::Value(schema) | ExpectedSchema::CallArgument(schema) => {
                    match match &schema.body {
                        SchemaBody::Option(payload) => payload.as_ref(),
                        body => body,
                    } {
                        SchemaBody::Matrix { element, .. } => {
                            Some(canonical_component_schema_draft(schema, element, syntax))
                        }
                        _ => None,
                    }
                }
            })
            .transpose()?;
        let complete_context = matches!(
            expected,
            Some(ExpectedSchema::Value(_)) | Some(ExpectedSchema::CallArgument(_))
        );
        // A Matrix element context is ambiguous between complete nested value
        // and the leaf of a horizontal block. Infer that complete yield once
        // before using a genuine conversion plan to choose Elements.
        let inference_context = yield_context.as_ref().filter(|schema| {
            !(complete_context && matches!(schema.body, SchemaBody::Matrix { .. }))
        });
        let mut result = match result {
            CollectionYield::Expression(expression) => {
                let expression = self.required(expression, syntax, "a collection yield")?;
                self.expression_with_expected(
                    &expression,
                    inference_context.map(|schema| match expected {
                        Some(ExpectedSchema::MatrixElement(_)) => ExpectedSchema::MatrixElement(schema),
                        _ => ExpectedSchema::Value(schema),
                    }),
                )?.0
            }
            CollectionYield::MapEntry(entry) => {
                self.map_entry_yield(&entry, expected.and_then(|schema| match schema {
                    ExpectedSchema::Value(schema) | ExpectedSchema::CallArgument(schema) => Some(schema),
                    ExpectedSchema::MatrixElement(_) => None,
                }))?
            }
        };
        // An explicit nested result may independently constrain the complete
        // yielded Matrix (including its live axes). Use the normal checked
        // conversion; never cast a Matrix block to the outer scalar element.
        let inferred = self.schema_draft_of(result)?;
        let nested_target = complete_context
            .then(|| yield_context.as_ref())
            .flatten()
            .and_then(|schema| {
                if !matches!(inferred.body, SchemaBody::Matrix { .. })
                    || !matches!(schema.body, SchemaBody::Matrix { .. })
                {
                    return None;
                }
                // Match normal annotation conformance's dimension specialization
                // before asking whether this is a genuine complete-value cast.
                let target = if !schema.dimension_parameters.is_empty() {
                    specialize_annotation_dimensions(&inferred, schema, syntax).ok()?
                } else {
                    schema.clone()
                };
                let actual =
                    ResolvedType::from_schema_body(&inferred.body, &inferred.dimension_parameters)
                        .ok()?;
                let expected =
                    ResolvedType::from_schema_body(&target.body, &target.dimension_parameters)
                        .ok()?;
                let plan = plan_explicit_cast(&actual, &expected).ok()?;
                (!cast_requires_annotation(&plan.step)).then_some(target)
            });
        let explicit_nested = nested_target.is_some();
        if let Some(target) = nested_target {
            result = self.conform_schema_draft(
                result,
                &target,
                syntax,
                "source-semantics/incompatible-comprehension-element-kind",
                "yielded matrix does not satisfy the explicitly nested element kind",
            )?;
        }
        let element = self.schema_draft_of(result)?;
        let explicit_elements = explicit_nested
            || complete_context
                && yield_context.as_ref().is_some_and(|expected| {
                    expected
                        .finalize_ref()
                        .ok()
                        .zip(element.finalize_ref().ok())
                        .is_some_and(|(expected, actual)| expected.key() == actual.key())
                });
        let axes = expected.and_then(|context| {
            let schema = match context {
                ExpectedSchema::Value(schema) | ExpectedSchema::CallArgument(schema) => schema,
                ExpectedSchema::MatrixElement(_) => return None,
            };
            let body = match &schema.body {
                SchemaBody::Option(payload) => payload.as_ref(),
                body => body,
            };
            match body {
                SchemaBody::Matrix { dimensions, .. } => Some(dimensions.as_ref()),
                _ => None,
            }
        });
        let fixed = |axis: usize| match axes.and_then(|d| d.get(axis)) {
            Some(DimensionExpr::Constant(n)) => Some(*n),
            _ => None,
        };
        let shape = CollectionShape {
            blocks: operation != "set/comprehension"
                && !explicit_elements
                && matches!(element.body, SchemaBody::Matrix { .. }),
            rows: fixed(0),
            columns: axes.filter(|d| d.len() == 2).and_then(|_| fixed(1)),
        };
        self.assemble_collection(
            syntax,
            operation,
            id,
            start,
            events,
            result,
            shape,
            constant_yields,
        )
    }

    fn assemble_collection(
        &mut self,
        syntax: &SyntaxNode,
        operation: &'static str,
        id: crate::ControlBlockId,
        start: usize,
        events: Vec<(usize, Qualifier)>,
        result: PendingValue,
        shape: CollectionShape,
        constant_yields: Option<u64>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let element = self.schema_draft_of(result)?;
        let row_source = shape
            .blocks
            .then(|| self.horizontal_block_row_source(result, start))
            .flatten();
        let kind = if operation == "set/comprehension" {
            crate::ComprehensionKind::Set
        } else if shape.blocks {
            let fixed_context = shape.rows;
            let fixed_yield = match &element.body {
                SchemaBody::Matrix { dimensions, .. } => match dimensions.first() {
                    Some(DimensionExpr::Constant(rows)) => Some(*rows),
                    _ => None,
                },
                _ => None,
            };
            let fixed_source = row_source.and_then(|source| {
                let source = self.schema_draft_of(source).ok()?;
                let SchemaBody::Matrix { dimensions, .. } = &source.body else {
                    return None;
                };
                dimensions.iter().try_fold(1u64, |count, axis| match axis {
                    DimensionExpr::Constant(axis) => count.checked_mul(*axis),
                    _ => None,
                })
            });
            crate::ComprehensionKind::MatrixHorizontalBlocks {
                rows: fixed_context
                    .or(fixed_yield)
                    .or(fixed_source)
                    .map(crate::MatrixBlockRows::Fixed)
                    .unwrap_or(crate::MatrixBlockRows::InferOrZero),
            }
        } else {
            crate::ComprehensionKind::Matrix
        };
        let output = if kind == crate::ComprehensionKind::Set {
            set_yield_schema(&element, syntax)?
        } else if is_dynamic_schema_draft(&element) {
            element.into_owned()
        } else {
            let element = element.into_owned();
            let inferred_columns = constant_yields.and_then(|count| {
                if matches!(
                    kind,
                    crate::ComprehensionKind::MatrixHorizontalBlocks { .. }
                ) {
                    match &element.body {
                        SchemaBody::Matrix { dimensions, .. } => match dimensions.get(1) {
                            Some(DimensionExpr::Constant(width)) => count.checked_mul(*width),
                            _ => None,
                        },
                        _ => None,
                    }
                } else {
                    Some(count)
                }
            });
            let leaf = if let crate::ComprehensionKind::MatrixHorizontalBlocks { .. } = kind {
                let SchemaBody::Matrix {
                    element: leaf,
                    dimensions,
                } = &element.body
                else {
                    unreachable!()
                };
                if dimensions.len() != 2 {
                    return Err(unsupported(syntax, "matrix blocks require rank two"));
                }
                canonical_component_schema_draft(&element, leaf, syntax)?
            } else {
                element
            };
            let mut parameters = Vec::new();
            let leaf = embed_schema_draft(
                &leaf,
                &mut parameters,
                SourceSemanticAnchor::for_node(syntax),
            )?;
            let mut fresh_axis = || -> Result<DimensionExpr, SourceSemanticError> {
                let id =
                    DimensionParameterId::new(u32::try_from(parameters.len()).map_err(|_| {
                        unsupported(syntax, "collection dimension identity space was exhausted")
                    })?);
                parameters.push(DimensionParameterDeclaration {
                    id,
                    origin: DimensionParameterOrigin::Inferred,
                    lifetime: DimensionLifetime::Turn,
                    lower_bound: DimensionExpr::Constant(0),
                    upper_bound: None,
                });
                Ok(DimensionExpr::Parameter(id))
            };
            let rows = match kind {
                crate::ComprehensionKind::MatrixHorizontalBlocks {
                    rows: crate::MatrixBlockRows::Fixed(rows),
                } => DimensionExpr::Constant(rows),
                crate::ComprehensionKind::MatrixHorizontalBlocks { .. } => fresh_axis()?,
                _ => DimensionExpr::Constant(1),
            };
            // Only a complete result annotation constrains the constructor's
            // outer cardinality. Carry a declared constant directly in its
            // schema; completed_matrix_shape checks the executed geometry
            // after the ordered yields, before any result is published.
            let declared_columns = shape.columns;
            if !matches!(
                kind,
                crate::ComprehensionKind::MatrixHorizontalBlocks { .. }
            ) && let Some(expected) = declared_columns
                && let Some(actual) = self.indexed_mask_population(&events)
                && expected != actual
            {
                return Err(SourceSemanticError {
                    code: "source-semantics/shape-mismatch",
                    message: format!(
                        "matrix shape mismatch: expected {expected} columns, got {actual}"
                    ),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            let columns = match declared_columns.or(inferred_columns) {
                Some(columns) => DimensionExpr::Constant(columns),
                None => fresh_axis()?,
            };
            SchemaDraft {
                dimension_parameters: parameters.into_boxed_slice(),
                body: SchemaBody::Matrix {
                    element: Box::new(leaf),
                    dimensions: Box::new([rows, columns]),
                },
            }
        }
        .into();
        self.finish_collection(
            syntax,
            SourceSemanticNode::collection(syntax, operation),
            id,
            start,
            events,
            kind,
            output,
            result,
            row_source,
        )
    }

    /// A lexical edge is removed after its block has captured the binding
    /// as a parameter. Keep the semantic role of the originating pattern.
    pub(super) fn collection_binding(
        &mut self,
        schema: impl Into<PendingSchema>,
        inferable: bool,
        role: &'static str,
        syntax: &SyntaxNode,
    ) -> Result<u32, SourceSemanticError> {
        let node = u32::try_from(self.nodes.len()).map_err(|_| {
            internal(
                SourceSemanticAnchor::for_node(syntax),
                "too many pattern bindings".into(),
            )
        })?;
        self.nodes.push(PendingNode {
            body: PendingNodeBody::CollectionBinding,
            inferable_projection: inferable,
            inputs: Vec::new(),
            schema: schema.into(),
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: String::new(),
                role,
                detail: None,
                anchor: SourceSemanticAnchor::for_node(syntax),
            },
        });
        Ok(node)
    }

    pub(super) fn sequence_length(
        &mut self,
        source: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (args, schema) = self
            .resolve_maintained_call("sequence/length", vec![source], syntax)?
            .ok_or_else(|| unsupported(syntax, "missing sequence/length"))?;
        Ok(
            self.emit_with_schema_draft(
                "sequence/length",
                args,
                schema,
                syntax,
                "projection",
                None,
            ),
        )
    }

    /// Drop only a final pure integer multiply with a proven identity,
    /// identical input/output layout and no intervening consumers.
    pub(super) fn elide_integer_identity(&mut self, result: PendingValue) -> PendingValue {
        if let PendingValue::Node(id) = result
            && id as usize + 1 == self.nodes.len()
            && let Some(node) = self.nodes.last()
            && let PendingNodeBody::Operation {
                operation,
                requirement: None,
                contract: Some(contract),
                ..
            } = &node.body
            && contract.interaction == mech_core::ExternalInteraction::Pure
            && operation.canonical_name() == "math/mul"
            && let [left, right] = node.inputs.as_slice()
            && matches!(
                node.schema.as_ref().body,
                SchemaBody::UnsignedInteger(_) | SchemaBody::SignedInteger(_)
            )
            && self.constant_selection_ordinal(*right) == Some(1)
            && self
                .schema_draft_of(*left)
                .is_ok_and(|schema| schema.as_ref() == node.schema.as_ref())
        {
            let input = *left;
            self.nodes.pop();
            return input;
        }
        result
    }

    fn generator_element(
        &self,
        source: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<SchemaDraft, SourceSemanticError> {
        let schema = self.schema_draft_of(source)?;
        match &schema.body {
            SchemaBody::Matrix { element, .. } | SchemaBody::Set { element, .. } => {
                canonical_component_schema_draft(&schema, element, syntax)
            }
            SchemaBody::String | SchemaBody::Dynamic => Ok(schema.into()),
            _ => Err(unsupported(
                syntax,
                "a generator requires a String, matrix, or set",
            )),
        }
    }

    // Emit each source in the lexical region of the preceding qualifiers.
    pub(super) fn resolved_generator(
        &mut self,
        source: PendingValue,
        pattern: &PatternSyntax,
        layout: &GeneratorLayout,
        comparisons: &[PendingValue],
        start: usize,
        events: &mut Vec<(usize, Qualifier)>,
    ) -> Result<BTreeMap<String, PendingValue>, SourceSemanticError> {
        let node = pattern.syntax();
        let base = self.nodes.len() as u32;
        let mut names = BTreeMap::new();
        let element = self.generator_element(source, node)?;
        let literals =
            layout
                .slots
                .try_map(&mut |i, field| Ok((i, field.clone())), &mut |operand| {
                    Ok::<_, SourceSemanticError>(match operand {
                        crate::MatchPatternValue::Input(id) => {
                            *comparisons.get(*id as usize).ok_or_else(|| {
                                internal(layout.anchor, "missing generator comparison".into())
                            })?
                        }
                        crate::MatchPatternValue::Binding(index) => {
                            PendingValue::Node(base + *index)
                        }
                        crate::MatchPatternValue::Literal(value) => {
                            self.constant_draft(value.0.clone(), value.1.clone())
                        }
                    })
                })?;
        let pattern = literals.try_map_with(
            &element,
            &|parent, step| pattern_component(parent, step, node),
            &mut |local, annotation, actual| {
                let name = &layout.names[local as usize];
                let schema = annotation.as_ref().map_or(actual, |a| &a.schema);
                let index = self.collection_binding(
                    schema.clone(),
                    annotation.is_none(),
                    "collection-binding",
                    node,
                )?;
                let value = PendingValue::Node(index);
                names.insert(name.clone(), value);
                Ok::<_, SourceSemanticError>((index - start as u32, value))
            },
            &mut |value| Ok(*value),
        )?;
        events.push((self.nodes.len(), Qualifier::Generator { source, pattern }));
        Ok(names)
    }

    fn collection_bind_pattern(
        &mut self,
        schema: impl Into<PendingSchema>,
        inferable: bool,
        start: usize,
        syntax: &SyntaxNode,
    ) -> Result<(PendingValue, SourcePattern), SourceSemanticError> {
        let node = self.collection_binding(schema, inferable, "collection-binding", syntax)?;
        let value = PendingValue::Node(node);
        Ok((
            value,
            CollectionPattern::Bind {
                local: node - start as u32,
                schema: value,
            },
        ))
    }

    pub(super) fn resolved_collection(
        &mut self,
        syntax: &SyntaxNode,
        set: bool,
        mut shape: CollectionShape,
        build: impl FnOnce(
            &mut Self,
            usize,
            &mut Vec<(usize, Qualifier)>,
        ) -> Result<PendingValue, SourceSemanticError>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let id = self.collection_block_id(syntax)?;
        let start = self.nodes.len();
        let mut events = Vec::new();
        self.control_depth += 1;
        self.comprehension_depth += 1;
        let result = build(self, start, &mut events);
        self.comprehension_depth -= 1;
        self.control_depth -= 1;
        let value = result?;
        let count = self
            .constant_yields(&events)
            .or_else(|| self.indexed_mask_population(&events));
        if !shape.blocks {
            // Preserve a known physical count for static mismatch diagnostics.
            shape.columns = count.or(shape.columns);
        }
        self.assemble_collection(
            syntax,
            if set {
                "set/comprehension"
            } else {
                "matrix/comprehension"
            },
            id,
            start,
            events,
            value,
            shape,
            count,
        )
    }

    pub(super) fn finish_collection(
        &mut self,
        syntax: &SyntaxNode,
        semantic: SourceSemanticNode,
        id: crate::ControlBlockId,
        start: usize,
        events: Vec<(usize, Qualifier)>,
        mut kind: crate::ComprehensionKind,
        output: PendingSchema,
        result: PendingValue,
        row_source: Option<PendingValue>,
    ) -> Result<PendingValue, SourceSemanticError> {
        // Canonical local identities follow executable declaration order, not
        // raw semantic-node order. A computed pattern may create operations
        // after an earlier binder node, but those operations execute before
        // the generator declares its bindings.
        let start_node = u32::try_from(start)
            .map_err(|_| unsupported(syntax, "collection local identity space was exhausted"))?;
        // Qualifiers and yields leave the arithmetic expression. Protect
        // their uses before assigning canonical local identities.
        let mut boundaries = vec![result];
        boundaries.extend(row_source);
        if self.ieee_intermediates {
            for (_, event) in &events {
                match event {
                    Qualifier::Filter(value) => boundaries.push(*value),
                    Qualifier::Generator { source, pattern } => {
                        boundaries.push(*source);
                        collect_pattern_values(pattern, &mut boundaries);
                    }
                }
            }
        }
        let guards = self.ieee_guards(&self.nodes[start..], start, boundaries);
        let mut local_ids = BTreeMap::new();
        let mut next_local = 0_u32;
        let mut event_index = 0;
        for (offset, node) in self.nodes[start..].iter().enumerate() {
            while events
                .get(event_index)
                .is_some_and(|(position, _)| *position == start + offset)
            {
                assign_qualifier_locals(
                    &events[event_index].1,
                    start_node,
                    &mut next_local,
                    &mut local_ids,
                    syntax,
                )?;
                event_index += 1;
            }
            if !matches!(node.body, PendingNodeBody::CollectionBinding) {
                let node = start_node
                    .checked_add(u32::try_from(offset).map_err(|_| {
                        unsupported(syntax, "collection local identity space was exhausted")
                    })?)
                    .ok_or_else(|| {
                        unsupported(syntax, "collection local identity space was exhausted")
                    })?;
                if let Some(source) = guards.get(&node) {
                    local_ids.insert(node, local_ids[source]);
                    continue;
                }
                local_ids.insert(node, next_local);
                next_local = next_local.checked_add(1).ok_or_else(|| {
                    unsupported(syntax, "collection local identity space was exhausted")
                })?;
            }
        }
        while let Some((_, event)) = events.get(event_index) {
            assign_qualifier_locals(event, start_node, &mut next_local, &mut local_ids, syntax)?;
            event_index += 1;
        }

        let mut inputs = Vec::new();
        let mut capture =
            |value: PendingValue| -> Result<PendingCollectionValue, SourceSemanticError> {
                match value {
                    PendingValue::Constant(id) => Ok(PendingCollectionValue::Constant(id)),
                    PendingValue::Node(index) if index as usize >= start => Ok(
                        PendingCollectionValue::Local(*local_ids.get(&index).ok_or_else(|| {
                            internal(
                                SourceSemanticAnchor::for_node(syntax),
                                "collection value was absent from the canonical local schedule"
                                    .to_owned(),
                            )
                        })?),
                    ),
                    PendingValue::UnresolvedEmpty(anchor) => Err(unresolved_empty(anchor)),
                    _ => {
                        let ordinal = match inputs.iter().position(|existing| *existing == value) {
                            Some(ordinal) => ordinal,
                            None => {
                                inputs.push(value);
                                inputs.len() - 1
                            }
                        };
                        Ok(PendingCollectionValue::Input(
                            u16::try_from(ordinal)
                                .map_err(|_| unsupported(syntax, "too many collection captures"))?,
                        ))
                    }
                }
            };
        let mut converted_events = Vec::new();
        for (position, event) in events {
            let event = match event {
                Qualifier::Filter(value) => PendingComprehensionStep::Filter(capture(value)?),
                Qualifier::Generator { source, pattern } => {
                    // Resolve inferred binder schemas only after the entire
                    // lexical body has contributed its ordinary type constraints.
                    let mut values = Vec::new();
                    collect_pattern_values(&pattern, &mut values);
                    let converted = values
                        .iter()
                        .copied()
                        .map(&mut capture)
                        .collect::<Result<Vec<_>, _>>()?;
                    let mut pattern = pattern.map(
                        &|value| {
                            self.schema_draft_of(*value)
                                .expect("retained lexical binding")
                                .into_owned()
                        },
                        &|value| {
                            converted[values
                                .iter()
                                .position(|candidate| candidate == value)
                                .unwrap()]
                        },
                    );
                    remap_pattern_binding_locals(&mut pattern, start_node, &local_ids, syntax)?;
                    PendingComprehensionStep::Generator {
                        source: capture(source)?,
                        pattern,
                    }
                }
            };
            converted_events.push((position, event));
        }
        let yield_value = capture(result)?;
        if let Some(source) = row_source {
            if matches!(
                kind,
                crate::ComprehensionKind::MatrixHorizontalBlocks {
                    rows: crate::MatrixBlockRows::InferOrZero
                }
            ) {
                if let PendingCollectionValue::Input(input) = capture(source)? {
                    kind = crate::ComprehensionKind::MatrixHorizontalBlocks {
                        rows: crate::MatrixBlockRows::InputMatrixElements { input },
                    };
                }
            }
        }
        let mut steps = Vec::new();
        let nodes = self.nodes.split_off(start);
        let mut events = converted_events.into_iter().peekable();
        for (offset, node) in nodes.into_iter().enumerate() {
            while events
                .peek()
                .is_some_and(|(position, _)| *position == start + offset)
            {
                steps.push(events.next().unwrap().1);
            }
            let raw_node = start_node
                .checked_add(u32::try_from(offset).map_err(|_| {
                    unsupported(syntax, "collection local identity space was exhausted")
                })?)
                .ok_or_else(|| {
                    unsupported(syntax, "collection local identity space was exhausted")
                })?;
            if guards.contains_key(&raw_node) {
                continue;
            }
            let scheduled_local = *local_ids.get(&raw_node).ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "collection node was absent from the canonical local schedule".to_owned(),
                )
            })?;
            match node.body {
                PendingNodeBody::CollectionBinding => {}
                PendingNodeBody::LocalAssert if node.state.is_none() => {
                    let inputs = require_preceding_collection_inputs(
                        node.inputs
                            .into_iter()
                            .map(&mut capture)
                            .collect::<Result<Box<[_]>, _>>()?,
                        scheduled_local,
                        syntax,
                    )?;
                    steps.push(PendingComprehensionStep::Operation(
                        PendingComprehensionOperation {
                            local: scheduled_local,
                            body: PendingControlOperationBody::Assert,
                            schema: node.schema.into(),
                            inputs,
                        },
                    ));
                }
                PendingNodeBody::Operation {
                    operation,
                    contract: Some(contract),
                    requirement: None,
                    ..
                } if node.state.is_none()
                    && contract.interaction == mech_core::ExternalInteraction::Pure =>
                {
                    let inputs = require_preceding_collection_inputs(
                        node.inputs
                            .into_iter()
                            .map(&mut capture)
                            .collect::<Result<Box<[_]>, _>>()?,
                        scheduled_local,
                        syntax,
                    )?;
                    steps.push(PendingComprehensionStep::Operation(
                        PendingComprehensionOperation {
                            local: scheduled_local,
                            body: PendingControlOperationBody::Operation {
                                operation,
                                contract,
                            },
                            schema: node.schema.into(),
                            inputs,
                        },
                    ));
                }
                PendingNodeBody::Match(control) if node.state.is_none() => {
                    let inputs = require_preceding_collection_inputs(
                        node.inputs
                            .into_iter()
                            .map(&mut capture)
                            .collect::<Result<Box<[_]>, _>>()?,
                        scheduled_local,
                        syntax,
                    )?;
                    steps.push(PendingComprehensionStep::Operation(
                        PendingComprehensionOperation {
                            local: scheduled_local,
                            body: PendingControlOperationBody::Match(control),
                            schema: node.schema.into(),
                            inputs,
                        },
                    ));
                }
                PendingNodeBody::Comprehension(control) if node.state.is_none() => {
                    let inputs = require_preceding_collection_inputs(
                        node.inputs
                            .into_iter()
                            .map(&mut capture)
                            .collect::<Result<Box<[_]>, _>>()?,
                        scheduled_local,
                        syntax,
                    )?;
                    steps.push(PendingComprehensionStep::Operation(
                        PendingComprehensionOperation {
                            local: scheduled_local,
                            body: PendingControlOperationBody::Comprehension(control),
                            schema: node.schema.into(),
                            inputs,
                        },
                    ));
                }
                PendingNodeBody::Iteration(control) if node.state.is_none() => {
                    let inputs = require_preceding_collection_inputs(
                        node.inputs
                            .into_iter()
                            .map(&mut capture)
                            .collect::<Result<Box<[_]>, _>>()?,
                        scheduled_local,
                        syntax,
                    )?;
                    steps.push(PendingComprehensionStep::Operation(
                        PendingComprehensionOperation {
                            local: scheduled_local,
                            body: PendingControlOperationBody::Iteration(control),
                            schema: node.schema.into(),
                            inputs,
                        },
                    ));
                }
                _ => {
                    return Err(unsupported(
                        syntax,
                        "collection bodies require pure ordinary operations",
                    ));
                }
            }
        }
        steps.extend(events.map(|(_, event)| event));
        Ok(self.emit_collection(
            semantic,
            inputs,
            output,
            PendingComprehension {
                id,
                kind,
                steps: steps.into_boxed_slice(),
                yield_value,
            },
        ))
    }

    /// A definition has not exposed either initializer node yet. Keep the
    /// standard cast's resolved result schema and replace its private identity
    /// row with the original String operand.
    #[cfg(all(feature = "resident-artifact", feature = "convert", feature = "pure_text"))]
    pub(super) fn fuse_private_grapheme_set(
        &mut self,
        initializer_start: usize,
        row: PendingValue,
        set: PendingValue,
    ) -> PendingValue {
        if let Some((index, source)) = self.private_grapheme_set_source(initializer_start, row, set) {
            let mut conversion = self.nodes.pop().expect("private conversion at initializer end");
            conversion.inputs[0] = source;
            self.nodes[index] = conversion;
            row
        } else {
            set
        }
    }

    #[cfg(all(feature = "resident-artifact", feature = "convert", feature = "pure_text"))]
    fn private_grapheme_set_source(
        &self,
        initializer_start: usize,
        row: PendingValue,
        set: PendingValue,
    ) -> Option<(usize, PendingValue)> {
        use crate::resident::native_collection_semantics::{NativeCollectionPrimitive, primitive};

        let (PendingValue::Node(row_node), PendingValue::Node(set_node)) = (row, set) else {
            return None;
        };
        let index = row_node as usize;
        if index < initializer_start
            || set_node as usize != index + 1
            || self.nodes.len() != index + 2
        {
            return None;
        }
        let conversion = &self.nodes[index + 1];
        if conversion.semantic.operation != "convert/set" || conversion.inputs.as_slice() != [row] {
            return None;
        }
        let collected = &self.nodes[index];
        let PendingNodeBody::Comprehension(control) = &collected.body else {
            return None;
        };
        let [PendingComprehensionStep::Generator {
            source: PendingCollectionValue::Input(0),
            pattern: CollectionPattern::Bind { local, schema },
        }] = control.steps.as_ref()
        else {
            return None;
        };
        let [source] = collected.inputs.as_slice() else {
            return None;
        };
        if control.kind != crate::ComprehensionKind::Matrix
            || !matches!(control.yield_value, PendingCollectionValue::Local(yielded) if yielded == *local)
            || schema.body != SchemaBody::String
            || self.schema_draft(*source).ok()?.body != SchemaBody::String
        {
            return None;
        }
        let entry = self
            .function_catalog
            .as_ref()?
            .resident_factory(&["convert".to_owned()], "set")?;
        if primitive(entry) != Some(NativeCollectionPrimitive::MatrixToSetConversion)
            || !crate::resident::set_conversion::supports_grapheme_set_target(
                &conversion.schema.finalize_ref().ok()?,
            )
        {
            return None;
        }
        Some((index, *source))
    }

    fn emit_collection(
        &mut self,
        semantic: SourceSemanticNode,
        inputs: Vec<PendingValue>,
        output: PendingSchema,
        control: PendingComprehension,
    ) -> PendingValue {
        let node = self.nodes.len() as u32;
        self.nodes.push(PendingNode {
            body: PendingNodeBody::Comprehension(control),
            inferable_projection: false,
            inputs,
            schema: output,
            exposes_output: true,
            state: None,
            semantic,
        });
        PendingValue::Node(node)
    }

    fn horizontal_block_row_source(
        &self,
        result: PendingValue,
        start: usize,
    ) -> Option<PendingValue> {
        let PendingValue::Node(index) = result else {
            return None;
        };
        let transpose = self.nodes.get(index as usize)?;
        let PendingNodeBody::Operation {
            contract: Some(contract),
            requirement: None,
            ..
        } = &transpose.body
        else {
            return None;
        };
        // This relation belongs to the selected declaration, never a public
        // module/function spelling. Every successful execution must honor it.
        if contract.interaction != mech_core::ExternalInteraction::Pure
            || !contract.inputs.accepts_arity(1)
            || contract.outputs.len() != 1
            || contract.outputs[0].construction
                != (mech_core::OutputConstruction::FullWrite {
                    shape: mech_core::ShapeRule::TransposeOf { input: 0 },
                })
        {
            return None;
        }
        let [PendingValue::Node(inner)] = transpose.inputs.as_slice() else {
            return None;
        };
        let inner = self.nodes.get(*inner as usize)?;
        let PendingNodeBody::Comprehension(control) = &inner.body else {
            return None;
        };
        if control.kind != crate::ComprehensionKind::Matrix
            || !matches!(&inner.schema.body, SchemaBody::Matrix { element, .. } if builtin_schema_for_body(element).is_some())
        {
            return None;
        }
        let [
            PendingComprehensionStep::Generator { source, pattern },
            rest @ ..,
        ] = control.steps.as_ref()
        else {
            return None;
        };
        if !matches!(
            pattern,
            CollectionPattern::Bind { .. } | CollectionPattern::Wildcard
        ) || rest
            .iter()
            .any(|step| !matches!(step, PendingComprehensionStep::Operation(_)))
        {
            return None;
        }
        let source = match source {
            PendingCollectionValue::Input(input) => *inner.inputs.get(*input as usize)?,
            PendingCollectionValue::Constant(id) => PendingValue::Constant(*id),
            PendingCollectionValue::Local(_) => return None,
        };
        if matches!(source, PendingValue::Node(index) if index as usize >= start)
            || !matches!(
                self.schema_draft_of(source).ok()?.body,
                SchemaBody::Matrix { .. }
            )
        {
            return None;
        }
        if let CollectionPattern::Bind { schema: bound, .. } = pattern
            && matches!(&self.schema_draft_of(source).ok()?.body, SchemaBody::Matrix {element,..}
                if matches!(element.as_ref(), SchemaBody::Option(inner) if **inner == bound.body))
        {
            return None;
        }
        Some(source)
    }

    pub(super) fn collection_pattern(
        &mut self,
        pattern: &PatternSyntax,
        expected: &SchemaDraft,
        start: usize,
        names: &mut BTreeMap<String, PendingValue>,
    ) -> Result<SourcePattern, SourceSemanticError> {
        self.scoped_pattern(pattern, expected, start, names, None)
    }

    pub(super) fn scoped_pattern(
        &mut self,
        pattern: &PatternSyntax,
        expected: &SchemaDraft,
        start: usize,
        names: &mut BTreeMap<String, PendingValue>,
        samples: Option<&mut Vec<ExpressionSyntax>>,
    ) -> Result<SourcePattern, SourceSemanticError> {
        self.collection_pattern_in(
            pattern,
            expected,
            start,
            &mut PatternScope {
                names,
                checked: None,
                samples,
            },
        )
    }

    fn collection_pattern_in(
        &mut self,
        pattern: &PatternSyntax,
        expected: &SchemaDraft,
        start: usize,
        scope: &mut PatternScope<'_>,
    ) -> Result<SourcePattern, SourceSemanticError> {
        Ok(
            match self.required(pattern.value(), pattern.syntax(), "a collection pattern")? {
                PatternValueSyntax::Wildcard(_) => CollectionPattern::Wildcard,
                PatternValueSyntax::Expression(expression) => {
                    self.collection_expression_pattern(&expression, expected, start, scope)?
                }
                PatternValueSyntax::Tuple(tuple) => self.collection_tuple_pattern(
                    tuple.syntax(),
                    tuple.items(),
                    expected,
                    start,
                    scope,
                )?,
                PatternValueSyntax::AtomStruct(tuple) => {
                    let name = self.required(tuple.name(), tuple.syntax(), "a pattern tag")?;
                    self.collection_tag_pattern(
                        name.syntax(),
                        tuple.items(),
                        expected,
                        start,
                        scope,
                    )?
                }
                PatternValueSyntax::TupleStruct(tuple) => {
                    let name = self.required(tuple.name(), tuple.syntax(), "a pattern tag")?;
                    self.collection_tag_pattern(
                        name.syntax(),
                        tuple.items(),
                        expected,
                        start,
                        scope,
                    )?
                }
                PatternValueSyntax::Array(array) => {
                    if !matches!(
                        expected.body,
                        SchemaBody::Matrix { .. } | SchemaBody::Dynamic
                    ) {
                        return Err(unsupported(
                            pattern.syntax(),
                            "array pattern requires a matrix element",
                        ));
                    }
                    let element =
                        pattern_component(expected, PatternComponent::Element, pattern.syntax())?;
                    let rest_schema = dynamic_row_schema(&element, array.syntax())?;
                    array_pattern(&array, unsupported, |pattern, rest| {
                        let schema = if rest { &rest_schema } else { &element };
                        self.collection_pattern_in(pattern, schema, start, scope)
                    })?
                }
            },
        )
    }

    fn collection_expression_pattern(
        &mut self,
        expression: &ExpressionSyntax,
        expected: &SchemaDraft,
        start: usize,
        scope: &mut PatternScope<'_>,
    ) -> Result<SourcePattern, SourceSemanticError> {
        let syntax = expression.syntax();
        if let SchemaBody::Set { element, .. } = &expected.body
            && let Some(item) = singleton_set_item(expression)
        {
            let element = canonical_component_schema_draft(expected, element, syntax)?;
            let pattern = self.collection_expression_pattern(&item, &element, start, scope)?;
            // The owner schema distinguishes this exact one-element structural
            // pattern from an array. A singleton needs no set iteration order.
            return Ok(CollectionPattern::Array {
                prefix: Box::new([pattern]),
                rest: None,
                suffix: Box::new([]),
            });
        }
        Ok(
            if let Some(variable) = standalone_pattern_variable(expression)
                && let Some(VariableStemSyntax::Identifier(identifier)) = variable.stem()
            {
                let name = node_text(identifier.syntax())?;
                if let Some(value) = scope.names.get(&name).copied() {
                    if let Some(annotation) = variable.annotation() {
                        let mut annotation = scope.annotation(self, &name, &annotation)?;
                        let actual = self.schema_draft_of(value)?;
                        if !annotation.dimension_parameters.is_empty()
                            && !is_dynamic_schema_draft(&actual)
                        {
                            annotation = specialize_annotation_dimensions(
                                &actual,
                                &annotation,
                                syntax,
                            )?;
                        }
                        self.conform_dynamic_to_schema(
                            value,
                            &annotation,
                            syntax,
                        )?;
                        if self.schema_draft_of(value)? != annotation {
                            return Err(unsupported(
                                syntax,
                                "repeated binding annotation differs from its established kind",
                            ));
                        }
                    }
                    if !is_dynamic_schema_draft(expected) {
                        self.conform_dynamic_to_schema(value, expected, syntax)?;
                    }
                    let actual = self.schema_draft_of(value)?;
                    if !is_dynamic_schema_draft(expected) && actual != *expected {
                        return Err(unsupported(
                            syntax,
                            "repeated binding differs from the collection element kind",
                        ));
                    }
                    CollectionPattern::Equal(value)
                } else {
                    let mut schema = variable
                        .annotation()
                        .map(|annotation| scope.annotation(self, &name, &annotation))
                        .transpose()?
                        .unwrap_or_else(|| expected.clone());
                    // An unannotated binding already has the exact
                    // component schema. Re-solving that schema against
                    // itself can change parameter declaration origins
                    // and incorrectly reject a runtime-shaped field.
                    let payload = match &expected.body {
                        SchemaBody::Option(inner) if variable.annotation().is_some() && !matches!(schema.body, SchemaBody::Option(_)) =>
                            Some(canonical_component_schema_draft(expected, inner, syntax)?),
                        _ => None,
                    };
                    let expected = payload.as_ref().unwrap_or(expected);
                    if schema != *expected
                        && !schema.dimension_parameters.is_empty()
                        && !is_dynamic_schema_draft(expected)
                    {
                        schema = specialize_annotation_dimensions(
                            expected,
                            &schema,
                            syntax,
                        )?;
                    }
                    if !is_dynamic_schema_draft(expected) && schema != *expected {
                        return Err(unsupported(
                            syntax,
                            "pattern annotation differs from the collection element",
                        ));
                    }
                    let (value, pattern) = self.collection_bind_pattern(
                        schema,
                        variable.annotation().is_none(),
                        start,
                        syntax,
                    )?;
                    scope.names.insert(name.clone(), value);
                    self.bindings.insert(name, PendingBinding::Value(value));
                    pattern
                }
            } else if let Some(samples) = &mut scope.samples
                && standalone_literal(expression).is_none()
            {
                let index = u32::try_from(self.inputs.len())
                    .map_err(|_| unsupported(syntax, "too many activation samples"))?;
                samples.push(expression.clone());
                self.inputs.push(PendingInput {
                    name: node_text(syntax)?,
                    schema: expected.clone().into(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
                CollectionPattern::Equal(PendingValue::Input(index))
            } else {
                // Optional enum patterns inspect the present variant. Compare
                // a bare tag in the same nominal schema as a payload tag.
                let payload = match &expected.body {
                    SchemaBody::Option(body)
                        if matches!(body.as_ref(), SchemaBody::Enum { .. })
                            && is_tag_pattern(expression) =>
                    {
                        Some(canonical_component_schema_draft(expected, body, syntax)?)
                    }
                    _ => None,
                };
                let expected = payload.as_ref().unwrap_or(expected);
                let value = if matches!(expected.body, SchemaBody::Enum { .. }) {
                    self.expression_with_expected(
                        expression,
                        Some(ExpectedSchema::Value(expected)),
                    )?
                    .0
                } else {
                    self.expression(expression)?.0
                };
                if !is_dynamic_schema_draft(expected) {
                    self.conform_dynamic_to_schema(value, expected, syntax)?;
                    if self.schema_draft_of(value)? != *expected {
                        return Err(unsupported(
                            syntax,
                            "computed pattern differs from the collection element kind",
                        ));
                    }
                }
                if let PendingValue::Constant(index) = value
                    && matches!(expected.body, SchemaBody::Enum { .. })
                {
                    if let ValueDataDraft::Enum(EnumDraft {
                        ordinal,
                        payload: None,
                    }) = &self.constants[index].data
                    {
                        CollectionPattern::Enum {
                            ordinal: *ordinal,
                            payload: None,
                        }
                    } else {
                        CollectionPattern::Equal(value)
                    }
                } else {
                    CollectionPattern::Equal(value)
                }
            }
        )
    }

    fn collection_tuple_pattern(
        &mut self,
        syntax: &SyntaxNode,
        items: Vec<PatternSyntax>,
        expected: &SchemaDraft,
        start: usize,
        scope: &mut PatternScope<'_>,
    ) -> Result<SourcePattern, SourceSemanticError> {
        if !matches!(&expected.body, SchemaBody::Dynamic)
            && !matches!(&expected.body, SchemaBody::Tuple(fields) if fields.len() == items.len())
        {
            return Err(unsupported(
                syntax,
                "tuple pattern does not match the element schema",
            ));
        }
        Ok(CollectionPattern::Tuple(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    let schema =
                        pattern_component(expected, PatternComponent::Field(index), item.syntax())?;
                    self.collection_pattern_in(item, &schema, start, scope)
                })
                .collect::<Result<Box<[_]>, _>>()?,
        ))
    }

    fn collection_tag_pattern(
        &mut self,
        name: &SyntaxNode,
        items: Vec<PatternSyntax>,
        expected: &SchemaDraft,
        start: usize,
        scope: &mut PatternScope<'_>,
    ) -> Result<SourcePattern, SourceSemanticError> {
        let enum_expected = match &expected.body {
            SchemaBody::Enum { .. } => Some(expected.clone()),
            SchemaBody::Option(payload) if matches!(payload.as_ref(), SchemaBody::Enum { .. }) => {
                Some(canonical_component_schema_draft(expected, payload, name)?)
            }
            _ => None,
        };
        if let Some(enum_expected) = enum_expected {
            // The constructor and every pattern consume the same nominal
            // declaration, including its qualifier and payload requirement.
            let spelling = node_text(name)?;
            let ResolvedTag::Variant(variant) = self.types.resolve_tag(
                &self.imported_enum_qualifiers,
                spelling.trim_start_matches(':'),
                Some(&enum_expected),
                name,
                !items.is_empty(),
            )?
            else {
                return Err(unsupported(name, "expected an enum variant in pattern"));
            };
            let payload = match (&variant.payload, items.as_slice()) {
                (None, []) => None,
                (Some(payload), [pattern]) => Some(Box::new(self.collection_pattern_in(
                    pattern,
                    &canonical_component_schema_draft(&variant.schema, payload, name)?,
                    start,
                    scope,
                )?)),
                _ => {
                    return Err(unsupported(
                        name,
                        "enum variant pattern requires exactly one payload pattern",
                    ));
                }
            };
            return Ok(CollectionPattern::Enum {
                ordinal: variant.ordinal,
                payload,
            });
        }
        let path = CanonicalNominalPath::new(
            node_text(name)?
                .split('/')
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        )
        .map_err(|_| unsupported(name, "invalid collection pattern tag"))?;
        let tag = self.constant_exact(
            SchemaBody::Atom(NominalKey::from_path(NominalKind::Atom, &path)),
            ValueDataDraft::Atom,
        );
        let payload = match &expected.body {
            SchemaBody::Tuple(fields) if fields.len() == 2 => {
                canonical_component_schema_draft(expected, &fields[1], name)?
            }
            _ => builtin_schema_draft(BuiltinSchema::Dynamic),
        };
        Ok(CollectionPattern::Tuple(
            vec![
                CollectionPattern::Equal(tag),
                self.collection_tuple_pattern(name, items, &payload, start, scope)?,
            ]
            .into_boxed_slice(),
        ))
    }
}

fn collect_pattern_values(pattern: &SourcePattern, values: &mut Vec<PendingValue>) {
    match pattern {
        CollectionPattern::Equal(value) => values.push(*value),
        CollectionPattern::Enum { payload, .. } => {
            if let Some(payload) = payload {
                collect_pattern_values(payload, values);
            }
        }
        CollectionPattern::Tuple(items) => {
            for item in items {
                collect_pattern_values(item, values);
            }
        }
        CollectionPattern::Array {
            prefix,
            rest,
            suffix,
        } => {
            for item in prefix
                .iter()
                .chain(rest.iter().map(Box::as_ref))
                .chain(suffix.iter())
            {
                collect_pattern_values(item, values);
            }
        }
        _ => {}
    }
}

pub(super) fn resolve_comprehension(
    control: &PendingComprehension,
    schemas: &SchemaTable,
    constants: &[mech_core::ConstantId],
) -> ComprehensionDeclaration<OperationContractDeclaration> {
    let schema = |draft: &SchemaDraft| {
        schemas
            .find_by_key(
                draft
                    .finalize_ref()
                    .expect("validated collection schema")
                    .key(),
            )
            .expect("retained collection schema")
    };
    let value = |value: &PendingCollectionValue| match *value {
        PendingCollectionValue::Constant(index) => ComprehensionValue::Constant(constants[index]),
        PendingCollectionValue::Input(ordinal) => ComprehensionValue::Input(ordinal),
        PendingCollectionValue::Local(local) => ComprehensionValue::Local(local),
    };
    ComprehensionDeclaration {
        id: control.id,
        kind: control.kind,
        steps: control
            .steps
            .iter()
            .map(|step| match step {
                PendingComprehensionStep::Generator { source, pattern } => {
                    ComprehensionStep::Generator {
                        source: value(source),
                        pattern: pattern.map(&schema, &value),
                    }
                }
                PendingComprehensionStep::Filter(filter) => {
                    ComprehensionStep::Filter(value(filter))
                }
                PendingComprehensionStep::Operation(operation) => {
                    ComprehensionStep::Operation(ComprehensionOperation {
                        local: operation.local,
                        body: match &operation.body {
                            PendingControlOperationBody::Assert => {
                                crate::ControlOperationBody::Assert
                            }
                            PendingControlOperationBody::Operation {
                                operation,
                                contract,
                            } => crate::ControlOperationBody::Operation {
                                operation: operation.clone(),
                                contract: contract.clone(),
                            },
                            PendingControlOperationBody::Match(nested) => {
                                crate::ControlOperationBody::Match(resolve_pending_match(
                                    nested, schemas, constants,
                                ))
                            }
                            PendingControlOperationBody::Comprehension(nested) => {
                                crate::ControlOperationBody::Comprehension(resolve_comprehension(
                                    nested, schemas, constants,
                                ))
                            }
                            PendingControlOperationBody::Iteration(nested) => {
                                crate::ControlOperationBody::Iteration(resolve_iteration(
                                    nested, schemas, constants,
                                ))
                            }
                            PendingControlOperationBody::Recur(ancestor) => {
                                crate::ControlOperationBody::Recur(*ancestor)
                            }
                            PendingControlOperationBody::Suspend => {
                                crate::ControlOperationBody::Suspend
                            }
                            PendingControlOperationBody::Publish => {
                                crate::ControlOperationBody::Publish
                            }
                        },
                        inputs: operation.inputs.iter().map(value).collect(),
                        schema: schema(&operation.schema),
                    })
                }
            })
            .collect(),
        yield_value: value(&control.yield_value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use mech_syntax::document::{ParseConfig, TextSnapshot};

    fn expression(source: &str) -> ExpressionSyntax {
        fn find(node: SyntaxNode) -> Option<ExpressionSyntax> {
            ExpressionSyntax::cast(node.clone()).or_else(|| node.children().find_map(find))
        }
        let parsed = mech_syntax::document::parse_canonical_document(
            TextSnapshot::new(DocumentId(822), Revision(70), source).unwrap(),
            ParseConfig::default(),
        );
        assert!(
            parsed.is_strictly_clean(),
            "{source}: {:?}",
            parsed.diagnostics
        );
        assert_eq!(
            parsed.syntax().range().end.0 as usize,
            source.len(),
            "{source}"
        );
        let syntax = find(parsed.syntax()).unwrap();
        assert_eq!(syntax.syntax().range(), parsed.source.full_range());
        syntax
    }

    fn compile(source: &str) -> CanonicalSourceProgram {
        CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .unwrap_or_else(|error| panic!("{source}: {error:?}"))
    }

    #[cfg(all(feature = "resident-artifact", feature = "convert", feature = "u16"))]
    #[test]
    fn ordinary_filters_select_packed_loops_after_bytecode_decode() {
        use crate::resident::{
            ActivationFacts, CapturedSignalInput, activate, with_filter_options,
        };
        use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId, ResidentValueRef};

        let mut catalog = FunctionCatalogBuilder::new();
        crate::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let data = |xs: &[u16]| {
            ValueDataDraft::Matrix(xs.iter().copied().map(ValueDataDraft::U16).collect())
        };
        for (source, eligible, expected) in [
            ("[x | x <- signal<[u16]:1,4>, x <= 2u16]", true, [2, 0, 2]),
            (
                "[3u16 * x | x <- signal<[u16]:1,4>, 2u16 >= x]",
                true,
                [6, 0, 6],
            ),
            (
                "[x + 1u16 | x <- signal<[u16]:1,4>, x <= 2u16]",
                false,
                [3, 1, 3],
            ),
        ] {
            let artifact = compile(source).compile_artifact().unwrap();
            let bytes = crate::encode_program_artifact_bytecode_v1(&artifact).unwrap();
            let decoded = crate::decode_program_artifact_bytecode_v1(&bytes).unwrap();
            assert_eq!(artifact.revision(), decoded.revision());
            for graph in [&artifact, &decoded] {
                for packed in [false, true] {
                    let mut instance = activate(
                        ReactiveInstanceId::new(823, 12),
                        graph,
                        &catalog,
                        &ActivationFacts::default(),
                    )
                    .unwrap_or_else(|e| panic!("{source}: {e:?}"));
                    let slot = instance.plan.inputs[0].slot;
                    for (xs, result) in [
                        ([2, u16::MAX, 0, 2], expected.as_slice()),
                        ([8; 4], &[][..]),
                    ] {
                        let input = ValueDraft {
                            schema: graph.inputs()[0].schema,
                            shape_values: Box::new([]),
                            data: data(&xs),
                        }
                        .finalize(&SnapshotValidationContext::new(graph.schemas()))
                        .unwrap();
                        let (turn, stats) = with_filter_options(true, packed, || {
                            instance.turn(&[CapturedSignalInput {
                                slot,
                                value: ResidentValueRef::Snapshot(&[Some(input)]),
                            }])
                        });
                        turn.unwrap_or_else(|e| panic!("{source}: {e:?}"));
                        let out = instance.copied_output(0).unwrap();
                        assert_eq!(out.canonical_data_draft().unwrap(), data(result));
                        assert_eq!(out.shape().parameter_values(), &[result.len() as u64]);
                        assert_eq!(
                            stats.packed_filters,
                            u64::from(packed && eligible),
                            "{source}: {stats:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn lexical_collection_checks_repeated_annotations_and_pattern_scope() {
        for source in [
            "[x | x <- xs, x <- [1 2]]",
            "[x | x <- xs, x<f64> <- [1 2]]",
        ] {
            compile(source).compile_artifact().unwrap();
        }
        for source in ["[x | x <- [1 2], x<bool> <- [true false]]"] {
            let error = CanonicalSourceFrontend
                .compile_expression(&expression(source))
                .err()
                .expect("invalid or not yet executable pattern must fail at its source boundary");
            assert_eq!(
                error.code, "source-semantics/unsupported-comprehension-control",
                "{source}: {error:?}"
            );
        }
        let source = "{x | (x, x + 1) <- {(1, 2)}}";
        let error = CanonicalSourceFrontend
            .compile_expression(&expression(source))
            .err()
            .expect("a pre-generator expression cannot consume that generator's binding");
        assert_eq!(
            error.code, "source-semantics/unsupported-comprehension-control",
            "{source}: {error:?}"
        );
    }

    #[test]
    fn lexical_collection_artifacts_own_generators_patterns_filters_and_yields() {
        for source in [
            "[x | x <- xs]",
            "{x | x <- xs}",
            "[head | [head, ..., tail] <- xs]",
            "[x | [x] <- xs]",
            "[head | [head | tail] <- xs]",
            "[x | (x,y) <- xs]",
            "[x | :some(x) <- xs]",
            "[x | `some(x) <- xs]",
            "[item + 1 | item <- [1 2 3], item > 1]",
            "{item + 1 | item <- {1,2,3}, item > 1}",
            "[(x,y) | x <- [1 2], x <- [2 3], y <- [4 5]]",
            "[1 | 1 + 1 <- [2 3]]",
            "[x | x <- [1 2], x + 1 <- [2 4]]",
            "{x | (x, 1 + 1) <- {(1, 2)}}",
        ] {
            let mut compiled = compile(source);
            let artifact = compiled
                .compile_artifact()
                .unwrap_or_else(|error| panic!("{source}: {error:?}"));
            assert!(
                artifact
                    .nodes()
                    .iter()
                    .any(|node| matches!(node.body, crate::ExecutableNodeBody::Comprehension(_)))
            );
            let bytes = crate::encode_program_artifact_bytecode_v1(&artifact).unwrap();
            let decoded = crate::decode_program_artifact_bytecode_v1(&bytes).unwrap();
            assert_eq!(artifact.revision(), decoded.revision(), "{source}");
            compiled.source_map = SourceSemanticMap::default();
            assert_eq!(
                bytes,
                crate::encode_program_artifact_bytecode_v1(&compiled.compile_artifact().unwrap())
                    .unwrap(),
                "diagnostics cannot own execution: {source}"
            );
        }
    }
    #[test]
    fn lexical_collection_aggregate_step_limits_match_default_decode() {
        let artifact = compile("[1 | x <- signal<[f64]:1,1>, true]")
            .compile_artifact()
            .unwrap();
        for count in [
            crate::MAX_CONTROL_OPERATIONS,
            crate::MAX_CONTROL_OPERATIONS + 1,
        ] {
            let mut draft = crate::ProgramArtifactDraft {
                schemas: artifact.schemas().clone(),
                constants: artifact.constants().clone(),
                contracts: artifact.contracts().clone(),
                requirements: artifact.requirements().clone(),
                inputs: artifact.inputs().into(),
                slots: artifact.slots().into(),
                nodes: artifact.nodes().into(),
                bindings: artifact.bindings().into(),
                outputs: artifact.outputs().into(),
                constraints: artifact.constraints().into(),
                compute_regions: artifact.compute_regions().into(),
            };
            let crate::ExecutableNodeBody::Comprehension(control) = &mut draft.nodes[0].body else {
                panic!("collection")
            };
            let mut steps = control.steps.to_vec();
            steps.resize(count, steps.last().unwrap().clone());
            control.steps = steps.into_boxed_slice();
            if count > crate::MAX_CONTROL_OPERATIONS {
                assert!(matches!(
                    draft.finalize(),
                    Err(crate::ArtifactBuildError::ControlAdmissionLimit {
                        resource: "control operations",
                        required,
                        limit: crate::MAX_CONTROL_OPERATIONS,
                        ..
                    }) if required == count
                ));
            } else {
                let artifact = draft.finalize().unwrap();
                let bytes = crate::encode_program_artifact_bytecode_v1(&artifact).unwrap();
                assert_eq!(
                    artifact.revision(),
                    crate::decode_program_artifact_bytecode_v1(&bytes)
                        .unwrap()
                        .revision()
                );
            }
        }
    }

    #[test]
    fn lexical_collection_rejects_malformed_executable_declarations() {
        let artifact = compile("[x + 1 | x <- signal<[f64]:2,3>, x > 1]")
            .compile_artifact()
            .unwrap();
        for mutation in 0..10 {
            let mut draft = crate::ProgramArtifactDraft {
                schemas: artifact.schemas().clone(),
                constants: artifact.constants().clone(),
                contracts: artifact.contracts().clone(),
                requirements: artifact.requirements().clone(),
                inputs: artifact.inputs().into(),
                slots: artifact.slots().into(),
                nodes: artifact.nodes().into(),
                bindings: artifact.bindings().into(),
                outputs: artifact.outputs().into(),
                constraints: artifact.constraints().into(),
                compute_regions: artifact.compute_regions().into(),
            };
            let control = draft
                .nodes
                .iter_mut()
                .find_map(|node| match &mut node.body {
                    crate::ExecutableNodeBody::Comprehension(control) => Some(control),
                    _ => None,
                })
                .unwrap();
            match mutation {
                0 => control.yield_value = crate::ComprehensionValue::Local(u32::MAX),
                1 => {
                    let crate::ComprehensionStep::Generator { source, .. } = &mut control.steps[0]
                    else {
                        panic!("fixture generator")
                    };
                    *source = control.yield_value;
                }
                2 => {
                    let filter = control
                        .steps
                        .iter_mut()
                        .find(|step| matches!(step, crate::ComprehensionStep::Filter(_)))
                        .unwrap();
                    *filter = crate::ComprehensionStep::Filter(crate::ComprehensionValue::Local(0));
                }
                3 => {
                    let crate::ComprehensionStep::Generator { source, .. } = &mut control.steps[0]
                    else {
                        panic!("fixture generator")
                    };
                    *source = crate::ComprehensionValue::Input(u16::MAX);
                }
                4 => {
                    let crate::ComprehensionStep::Generator { pattern, .. } = &mut control.steps[0]
                    else {
                        panic!("fixture generator")
                    };
                    let crate::CollectionPattern::Bind { local, .. } = pattern else {
                        panic!("fixture binder")
                    };
                    *local = 1;
                }
                5 => control.kind = crate::ComprehensionKind::Set,
                6 => {
                    control.steps =
                        vec![control.steps[0].clone(); crate::MAX_COLLECTION_GENERATORS + 1]
                            .into_boxed_slice()
                }
                7 => {
                    let crate::ComprehensionStep::Generator { pattern, .. } = &mut control.steps[0]
                    else {
                        panic!("fixture generator")
                    };
                    for _ in 0..crate::MAX_COLLECTION_PATTERN_DEPTH {
                        *pattern = crate::CollectionPattern::Tuple(
                            vec![pattern.clone()].into_boxed_slice(),
                        );
                    }
                }
                8 => {
                    let operation = control
                        .steps
                        .iter_mut()
                        .find_map(|step| match step {
                            crate::ComprehensionStep::Operation(operation) => Some(operation),
                            _ => None,
                        })
                        .unwrap();
                    let crate::ControlOperationBody::Operation { contract, .. } =
                        &mut operation.body
                    else {
                        panic!("fixture ordinary operation")
                    };
                    *contract = mech_core::OperationContractId::new(u32::MAX);
                }
                9 => {
                    // A comprehension constructs one row even when its generator
                    // is a multi-row matrix. Reject a hand-built two-row result.
                    let source_schema = draft
                        .slots
                        .iter()
                        .find(|slot| slot.role == crate::SlotRole::Input)
                        .unwrap()
                        .schema;
                    for slot in draft.slots.iter_mut().filter(|slot| {
                        matches!(
                            slot.role,
                            crate::SlotRole::Derived | crate::SlotRole::Output
                        )
                    }) {
                        slot.schema = source_schema;
                    }
                }
                _ => unreachable!(),
            }
            assert!(
                matches!(
                    draft.finalize(),
                    Err(crate::ArtifactBuildError::InvalidControl { .. })
                ),
                "mutation {mutation}"
            );
        }
    }

    #[test]
    fn lexical_collection_codec_enforces_pattern_population_and_exact_depth() {
        let artifact = compile("[x | x <- xs]").compile_artifact().unwrap();
        let draft = |nodes| crate::ProgramArtifactDraft {
            schemas: artifact.schemas().clone(),
            constants: artifact.constants().clone(),
            contracts: artifact.contracts().clone(),
            requirements: artifact.requirements().clone(),
            inputs: artifact.inputs().into(),
            slots: artifact.slots().into(),
            nodes,
            bindings: artifact.bindings().into(),
            outputs: artifact.outputs().into(),
            constraints: artifact.constraints().into(),
            compute_regions: artifact.compute_regions().into(),
        };
        for depth in [1, crate::MAX_COLLECTION_PATTERN_DEPTH] {
            let mut nodes = artifact.nodes().to_vec().into_boxed_slice();
            let crate::ExecutableNodeBody::Comprehension(control) = &mut nodes[0].body else {
                panic!("collection")
            };
            let crate::ComprehensionStep::Generator { pattern, .. } = &mut control.steps[0] else {
                panic!("generator")
            };
            for _ in 1..depth {
                *pattern =
                    crate::CollectionPattern::Tuple(vec![pattern.clone()].into_boxed_slice());
            }
            let artifact = draft(nodes).finalize().unwrap();
            let sections = crate::encode_program_artifact_sections(&artifact).unwrap();
            let exact = crate::ArtifactDecodeLimits {
                max_control_operations: 1,
                max_control_operands: depth,
                ..crate::ArtifactDecodeLimits::default()
            };
            assert_eq!(
                crate::decode_program_artifact_sections_with_limits(&sections, exact)
                    .unwrap()
                    .revision(),
                artifact.revision()
            );
            let short = crate::ArtifactDecodeLimits {
                max_control_operands: depth - 1,
                ..exact
            };
            assert!(crate::decode_program_artifact_sections_with_limits(&sections, short).is_err());
        }
    }

    #[cfg(feature = "resident-artifact")]
    #[test]
    fn lexical_collection_executes_live_generators_filters_joins_and_normalization() {
        use crate::resident::{ActivationFacts, CapturedSignalInput, activate};
        use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId, ResidentValueRef};
        let mut catalog = FunctionCatalogBuilder::new();
        crate::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let data = |set, values: &[f64]| {
            let values = values
                .iter()
                .map(|number| ValueDataDraft::F64(F64Bits::from_f64(*number)))
                .collect();
            if set {
                ValueDataDraft::Set(values)
            } else {
                ValueDataDraft::Matrix(values)
            }
        };
        for (source, inputs, expected) in [
            (
                "[x | x := 1, x <- [1 2]]",
                vec![vec![], vec![]],
                vec![data(false, &[1.0]); 2],
            ),
            (
                "[x | x := signal<f64>, x <- [1 2]]",
                vec![vec![1.0], vec![2.0], vec![3.0]],
                vec![data(false, &[1.0]), data(false, &[2.0]), data(false, &[])],
            ),
            (
                "[item + 1 | item <- [1 2 3], item > 1]",
                vec![vec![], vec![]],
                vec![data(false, &[3.0, 4.0]); 2],
            ),
            (
                "{item + 1 | item <- {1,2,3}, item > 1}",
                vec![vec![], vec![]],
                vec![data(true, &[3.0, 4.0]); 2],
            ),
            (
                "[item + 1 | item <- signal<[f64]:1,3>, item > 1]",
                vec![
                    vec![1.0, 2.0, 3.0],
                    vec![5.0, 0.0, -1.0],
                    vec![0.0, 0.0, 0.0],
                ],
                vec![
                    data(false, &[3.0, 4.0]),
                    data(false, &[6.0]),
                    data(false, &[]),
                ],
            ),
            (
                "[x + y | x <- [1 2], x <- [2 3], y <- signal<[f64]:1,2>]",
                vec![vec![10.0, 20.0], vec![20.0, 40.0]],
                vec![data(false, &[12.0, 22.0]), data(false, &[22.0, 42.0])],
            ),
            (
                "{x | x <- signal<[f64]:1,3>}",
                vec![
                    vec![3.0, 3.0, 1.0],
                    vec![5.0, 5.0, 5.0],
                    vec![0.0, -0.0, f64::NAN],
                ],
                vec![
                    data(true, &[1.0, 3.0]),
                    data(true, &[5.0]),
                    data(true, &[0.0, f64::NAN]),
                ],
            ),
            (
                "[x | x <- signal<[f64]:2,3>]",
                vec![vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0]],
                vec![data(false, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0])],
            ),
            (
                "[1 | 2 <- signal<[f64]:1,3>]",
                vec![vec![2.0, 0.0, 2.0], vec![0.0, 0.0, 0.0]],
                vec![data(false, &[1.0, 1.0]), data(false, &[])],
            ),
            (
                "[7 | * <- signal<[f64]:1,2>]",
                vec![vec![1.0, 2.0]],
                vec![data(false, &[7.0, 7.0])],
            ),
            (
                "[y | x <- signal<[f64]:1,2>, y := x + 1]",
                vec![vec![1.0, 2.0]],
                vec![data(false, &[2.0, 3.0])],
            ),
        ] {
            let artifact = compile(source).compile_artifact().unwrap();
            let decoded = crate::decode_program_artifact_bytecode_v1(
                &crate::encode_program_artifact_bytecode_v1(&artifact).unwrap(),
            )
            .unwrap();
            let mut instance = activate(
                ReactiveInstanceId::new(822, 71),
                &decoded,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
            for (input, expected) in inputs.iter().zip(expected) {
                let inputs = instance
                    .plan
                    .inputs
                    .iter()
                    .map(|input_slot| CapturedSignalInput {
                        slot: input_slot.slot,
                        value: ResidentValueRef::F64(input),
                    })
                    .collect::<Vec<_>>();
                instance
                    .turn(&inputs)
                    .unwrap_or_else(|error| panic!("{source}: {error:?}"));
                assert_eq!(
                    instance
                        .copied_output(0)
                        .unwrap()
                        .canonical_data_draft()
                        .unwrap(),
                    expected,
                    "{source}"
                );
            }
        }
    }

    #[cfg(feature = "resident-artifact")]
    #[test]
    fn lexical_collection_set_sorting_admits_comparison_work_before_publication() {
        use crate::resident::{ActivationFacts, CapturedSignalInput, activate};
        use mech_core::{ReactiveInstanceId, ResidentValueRef};
        let artifact = compile("{x | x <- signal<[f64]:1,8192>, x > 0}")
            .compile_artifact()
            .unwrap();
        let mut catalog = mech_core::FunctionCatalogBuilder::new();
        crate::install_intrinsic_resident(&mut catalog).unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(822, 76),
            &artifact,
            &catalog.build().unwrap(),
            &ActivationFacts::default(),
        )
        .unwrap();
        let slot = instance.plan.inputs[0].slot;
        let mut values = vec![0.0; 8192];
        instance
            .turn(&[CapturedSignalInput {
                slot,
                value: ResidentValueRef::F64(&values),
            }])
            .unwrap();
        let before = instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap();
        let epoch = instance.published_epoch();
        for (index, value) in values.iter_mut().enumerate() {
            *value = (8192 - index) as f64;
        }
        assert!(
            instance
                .turn(&[CapturedSignalInput {
                    slot,
                    value: ResidentValueRef::F64(&values)
                }])
                .is_err()
        );
        assert_eq!(instance.published_epoch(), epoch);
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            before
        );
        values.fill(0.0);
        values[0] = 2.0;
        values[1] = 1.0;
        instance
            .turn(&[CapturedSignalInput {
                slot,
                value: ResidentValueRef::F64(&values),
            }])
            .unwrap();
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            ValueDataDraft::Set(
                vec![
                    ValueDataDraft::F64(F64Bits::from_f64(1.0)),
                    ValueDataDraft::F64(F64Bits::from_f64(2.0))
                ]
                .into_boxed_slice()
            )
        );
    }

    #[cfg(feature = "resident-artifact")]
    #[test]
    fn lexical_collection_projects_borrowed_structures_and_repeated_bindings() {
        use crate::resident::{ActivationFacts, CapturedSignalInput, activate};
        use mech_core::{ReactiveInstanceId, ResidentValueRef};
        let f = |value| ValueDataDraft::F64(F64Bits::from_f64(value));
        let tuple = |a, b| ValueDataDraft::Tuple(vec![f(a), f(b)].into_boxed_slice());
        let nested = |a, b, c| ValueDataDraft::Tuple(vec![tuple(a, b), f(c)].into_boxed_slice());
        let tagged = |a, b| {
            ValueDataDraft::Tuple(vec![ValueDataDraft::Atom, tuple(a, b)].into_boxed_slice())
        };
        let row =
            |values: &[f64]| ValueDataDraft::Matrix(values.iter().map(|value| f(*value)).collect());
        let mut catalog = mech_core::FunctionCatalogBuilder::new();
        crate::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        for (source, turns) in [
            (
                "[x + y | (x,y) <- signal<[(f64,f64)]:1,2>]",
                vec![
                    (vec![tuple(1.0, 2.0), tuple(3.0, 4.0)], vec![3.0, 7.0]),
                    (vec![tuple(5.0, 6.0), tuple(7.0, 8.0)], vec![11.0, 15.0]),
                ],
            ),
            (
                "[x | (x,x) <- signal<[(f64,f64)]:1,3>]",
                vec![
                    (
                        vec![tuple(1.0, 1.0), tuple(2.0, 3.0), tuple(4.0, 4.0)],
                        vec![1.0, 4.0],
                    ),
                    (
                        vec![tuple(6.0, 6.0), tuple(7.0, 8.0), tuple(9.0, 10.0)],
                        vec![6.0],
                    ),
                ],
            ),
            (
                "[head + tail | [head, ..., tail] <- signal<[[f64]:1,3]:1,2>]",
                vec![
                    (
                        vec![row(&[1.0, 2.0, 3.0]), row(&[4.0, 5.0, 6.0])],
                        vec![4.0, 10.0],
                    ),
                    (
                        vec![row(&[7.0, 8.0, 9.0]), row(&[10.0, 11.0, 12.0])],
                        vec![16.0, 22.0],
                    ),
                ],
            ),
            (
                "[rest[1] + rest[2] | [head | rest] <- signal<[[f64]:1,3]:1,2>]",
                vec![
                    (
                        vec![row(&[1.0, 2.0, 3.0]), row(&[4.0, 5.0, 6.0])],
                        vec![5.0, 11.0],
                    ),
                    (
                        vec![row(&[7.0, 8.0, 9.0]), row(&[10.0, 11.0, 12.0])],
                        vec![17.0, 23.0],
                    ),
                ],
            ),
            (
                "[x + y + z | ((x,y),z) <- signal<[((f64,f64),f64)]:1,2>]",
                vec![
                    (
                        vec![nested(1.0, 2.0, 3.0), nested(4.0, 5.0, 6.0)],
                        vec![6.0, 15.0],
                    ),
                    (
                        vec![nested(7.0, 8.0, 9.0), nested(10.0, 11.0, 12.0)],
                        vec![24.0, 33.0],
                    ),
                ],
            ),
            (
                "[x + y | :Point(x,y) <- signal<[(:Point,(f64,f64))]:1,2>]",
                vec![
                    (vec![tagged(1.0, 2.0), tagged(3.0, 4.0)], vec![3.0, 7.0]),
                    (vec![tagged(5.0, 6.0), tagged(7.0, 8.0)], vec![11.0, 15.0]),
                ],
            ),
            (
                "[x | `Point(x,x) <- signal<[(:Point,(f64,f64))]:1,2>]",
                vec![
                    (vec![tagged(1.0, 1.0), tagged(2.0, 3.0)], vec![1.0]),
                    (vec![tagged(7.0, 8.0), tagged(10.0, 10.0)], vec![10.0]),
                ],
            ),
            (
                "[x + y | (x,y) <- signal<{(f64,f64)}>]",
                vec![
                    (vec![tuple(3.0, 4.0), tuple(1.0, 2.0)], vec![3.0, 7.0]),
                    (vec![tuple(7.0, 8.0), tuple(5.0, 6.0)], vec![11.0, 15.0]),
                ],
            ),
            (
                "[1 | :Point <- signal<[:Point]:1,2>]",
                vec![(
                    vec![ValueDataDraft::Atom, ValueDataDraft::Atom],
                    vec![1.0, 1.0],
                )],
            ),
            (
                "[x | [x,x] <- signal<[[f64]:1,3]:1,2>]",
                vec![(vec![row(&[1.0, 1.0, 1.0]), row(&[2.0, 2.0, 2.0])], vec![])],
            ),
            (
                "[x | [x,x] <- signal<[[f64]:1,2]:1,2>]",
                vec![
                    (vec![row(&[1.0, 1.0]), row(&[2.0, 3.0])], vec![1.0]),
                    (vec![row(&[7.0, 8.0]), row(&[10.0, 10.0])], vec![10.0]),
                ],
            ),
        ] {
            let original = compile(source).compile_artifact().unwrap();
            let artifact = crate::decode_program_artifact_bytecode_v1(
                &crate::encode_program_artifact_bytecode_v1(&original).unwrap(),
            )
            .unwrap();
            let mut instance = activate(
                ReactiveInstanceId::new(822, 75),
                &artifact,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
            let slot = instance.plan.inputs[0].slot;
            for (items, expected) in turns {
                let input = ValueDraft {
                    schema: artifact.slots()[slot.get() as usize].schema,
                    shape_values: Box::new([]),
                    data: if source.contains("signal<{") {
                        ValueDataDraft::Set(items.into_boxed_slice())
                    } else {
                        ValueDataDraft::Matrix(items.into_boxed_slice())
                    },
                }
                .finalize(&SnapshotValidationContext::new(artifact.schemas()))
                .unwrap();
                instance
                    .turn(&[CapturedSignalInput {
                        slot,
                        value: ResidentValueRef::Snapshot(&[Some(input)]),
                    }])
                    .unwrap_or_else(|error| panic!("{source}: {error:?}"));
                assert_eq!(
                    instance
                        .copied_output(0)
                        .unwrap()
                        .canonical_data_draft()
                        .unwrap(),
                    row(&expected),
                    "{source}"
                );
            }
        }
    }

    #[cfg(feature = "resident-artifact")]
    #[test]
    fn lexical_collection_admission_failure_preserves_publication_and_recovers() {
        use crate::resident::{ActivationFacts, CapturedSignalInput, activate};
        use mech_core::{ReactiveInstanceId, ResidentValueRef};
        let artifact = compile("[x | x <- signal<[f64]:1,1024>, x > 0, y <- signal<[f64]:1,1024>]")
            .compile_artifact()
            .unwrap();
        let mut catalog = mech_core::FunctionCatalogBuilder::new();
        crate::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(822, 72),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        let slot = instance.plan.inputs[0].slot;
        let zeros = vec![0.0; 1024];
        instance
            .turn(&[CapturedSignalInput {
                slot,
                value: ResidentValueRef::F64(&zeros),
            }])
            .unwrap();
        let before = instance.copied_output(0).unwrap();
        let epoch = instance.published_epoch();
        let large = vec![1.0; 1024];
        assert!(
            instance
                .turn(&[CapturedSignalInput {
                    slot,
                    value: ResidentValueRef::F64(&large)
                }])
                .is_err()
        );
        assert_eq!(instance.published_epoch(), epoch);
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            before.canonical_data_draft().unwrap()
        );
        let mut small = zeros;
        small[0] = 1.0;
        instance
            .turn(&[CapturedSignalInput {
                slot,
                value: ResidentValueRef::F64(&small),
            }])
            .unwrap();
        let mech_core::ValueDataDraft::Matrix(values) = instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap()
        else {
            panic!("matrix output")
        };
        assert_eq!(values.len(), 1024);
        assert!(values.iter().all(|value| *value
            == mech_core::ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(1.0))));
    }
    #[cfg(feature = "resident-artifact")]
    #[test]
    fn lexical_collection_accumulates_inner_kernel_work_without_output_growth() {
        use crate::resident::{ActivationFacts, CapturedSignalInput, activate};
        use mech_core::{ReactiveInstanceId, ResidentValueRef};
        let artifact = compile("[x | x <- signal<[f64]:1,300>, x > 0, total := stats/sum/column(data<[f64]:1,65536>), total[1,1] > 0]").compile_artifact().unwrap();
        let mut catalog = mech_core::FunctionCatalogBuilder::new();
        crate::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(822, 73),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap();
        let slot = |name: &str| {
            let input = artifact
                .inputs()
                .iter()
                .find(|input| input.name == crate::encode_source_input_name(name))
                .unwrap();
            instance
                .plan
                .inputs
                .iter()
                .find(|slot| slot.artifact_slot == input.slot)
                .unwrap()
                .slot
        };
        let signal = slot("signal");
        let data = slot("data");
        let source = vec![0.0; 65536];
        let empty = vec![0.0; 300];
        let turns = |signal_values| {
            [
                CapturedSignalInput {
                    slot: signal,
                    value: ResidentValueRef::F64(signal_values),
                },
                CapturedSignalInput {
                    slot: data,
                    value: ResidentValueRef::F64(&source),
                },
            ]
        };
        instance.turn(&turns(&empty)).unwrap();
        let before = instance
            .copied_output(0)
            .unwrap()
            .canonical_data_draft()
            .unwrap();
        let epoch = instance.published_epoch();
        let large = vec![1.0; 300];
        assert!(
            instance.turn(&turns(&large)).is_err(),
            "individually admissible reductions must share the collection work allowance"
        );
        assert_eq!(instance.published_epoch(), epoch);
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            before
        );
        let mut small = vec![0.0; 300];
        small[0] = 1.0;
        instance.turn(&turns(&small)).unwrap();
        assert_eq!(
            instance
                .copied_output(0)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            before
        );
    }
}

#[cfg(all(
    test,
    feature = "resident-artifact",
    feature = "compiler",
    not(feature = "no_std")
))]
fn check_collection_outputs(source: &str, expected: ValueDataDraft) {
    use crate::draft16::{Optimizations, Program};
    use crate::resident::{ActivationFacts, activate};
    use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId};
    use std::sync::Arc;

    let frontend = CanonicalSourceFrontend::default();
    let mut catalog = FunctionCatalogBuilder::new();
    crate::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = Arc::new(catalog.build().unwrap());
    let tree = mech_syntax::draft16::parse_document(source).unwrap();
    let module = frontend.check_module(&tree, "app", &[], None).unwrap();
    let mut program = Program::default();
    program.link(module).unwrap();
    let checked = |options| {
        frontend
            .compile_resolved_sources(
                &[(0, "app", tree.clone())],
                1,
                &program,
                catalog.clone(),
                options,
            )
            .unwrap()
    };
    for graph in [
        frontend.compile_document(&tree).unwrap(),
        checked(Optimizations::NONE),
        checked(Optimizations::ALL),
    ] {
        let artifact = graph.compile_artifact().unwrap();
        let bytes = crate::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = crate::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for product in [&artifact, &decoded] {
            let mut instance = activate(
                ReactiveInstanceId::new(832, 902),
                product,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            instance.turn(&[]).unwrap();
            let value = instance.copied_output(0).unwrap();
            assert_eq!(value.canonical_data_draft().unwrap(), expected, "{source}");
        }
    }
}

#[cfg(all(
    test,
    feature = "resident-artifact",
    feature = "compiler",
    not(feature = "no_std")
))]
#[test]
fn checked_and_ordinary_collections_preserve_set_order_and_distinct_yields() {
    use mech_core::ValueDataDraft::U64;

    for (input, expression, expected) in [
        (
            "{2u64, 1u64}",
            "[item | item <- open]",
            ValueDataDraft::Matrix(Box::new([U64(1), U64(2)])),
        ),
        (
            "{1u64, 2u64}",
            "{item | item <- open, item == 1u64}",
            ValueDataDraft::Set(Box::new([U64(1)])),
        ),
        (
            "[2u64 1u64 2u64]",
            "{item | item <- open}",
            ValueDataDraft::Set(Box::new([U64(1), U64(2)])),
        ),
        (
            "[2u64 1u64]",
            "{item | item <- open, item == 3u64}",
            ValueDataDraft::Set(Box::new([])),
        ),
    ] {
        let source = format!("open := {input}\nanswer := {expression}\nanswer");
        check_collection_outputs(&source, expected);
    }
}

#[cfg(all(
    test,
    feature = "resident-artifact",
    feature = "compiler",
    not(feature = "no_std")
))]
#[test]
fn mixed_qualifiers_guard_local_definitions_and_dependent_sources() {
    use mech_core::ValueDataDraft::{Matrix, Set, U64};

    // positions[3] and the inner out-of-bounds lookup must never execute.
    let prefix = "ids := [2u64 1u64 3u64]\npositions := [1u64 2u64]\n";
    for clauses in [
        "i <- ids, i <= 2u64, width := positions[i], j <- 1u64..=width, j <= 1u64",
        "width := positions[i], j <- 1u64..=width, i <- ids, i <= 2u64, j <= 1u64",
    ] {
        check_collection_outputs(
            &format!("{prefix}answer := [width + j | {clauses}]\nanswer"),
            Matrix(Box::new([U64(3), U64(2)])),
        );
        check_collection_outputs(
            &format!("{prefix}answer := {{width + j | {clauses}}}\nanswer"),
            Set(Box::new([U64(2), U64(3)])),
        );
    }
    check_collection_outputs(
        "ids := [1u64 2u64]\nanswer := [x | i <- ids, i > 0u64, x := i + 3u64, x > 4u64, y := x + 1u64, y < 7u64]\nanswer",
        Matrix(Box::new([U64(5)])),
    );
}

#[cfg(all(
    test,
    feature = "resident-artifact",
    feature = "compiler",
    not(feature = "no_std")
))]
#[test]
fn inferred_generator_fields_keep_the_actual_row_width() {
    use crate::draft16::{GeneratorPattern, Kind, Size};

    fn binder(node: SyntaxNode) -> Option<PatternSyntax> {
        PatternSyntax::cast(node.clone()).or_else(|| node.children().find_map(binder))
    }
    let doc = mech_syntax::draft16::parse_document("[x | (x,*) <- sample]").unwrap();
    let pattern = binder(doc.syntax().clone()).unwrap();
    let node = pattern.syntax();
    let kind =
        crate::draft16::payload_kind(&builtin_schema_draft(BuiltinSchema::U64).body, &[]).unwrap();
    let row = |width| Kind::Matrix(Box::new(kind.clone()), vec![Size::Fixed(1), width]);
    let pair = |width| Kind::Tuple(vec![row(width), Kind::Bool]);
    let retained = GeneratorPattern {
        syntax: pattern.clone(),
        names: vec!["x".to_owned()],
        annotations: BTreeMap::new(),
        root: None,
    };
    let layout = GeneratorLayout::resolve(None, &retained, &pair(Size::Any)).unwrap();
    for width in [2, 4] {
        let mut builder = SemanticBuilder::new(SourceSemanticAnchor::for_node(node));
        let item = SemanticBuilder::checked_frame_schema(&pair(Size::Fixed(width)), node).unwrap();
        let expected =
            SemanticBuilder::checked_frame_schema(&row(Size::Fixed(width)), node).unwrap();
        let schema = dynamic_row_schema(&item, node).unwrap();
        let source = builder.constant_draft(schema, ValueDataDraft::Matrix(Box::new([])));
        let fields = builder
            .resolved_generator(source, &pattern, &layout, &[], 0, &mut Vec::new())
            .unwrap();
        assert_eq!(
            builder.schema_draft_of(fields["x"]).unwrap().as_ref(),
            &expected
        );
    }
}

#[cfg(all(
    test,
    feature = "resident-artifact",
    feature = "compiler",
    not(feature = "no_std")
))]
#[test]
fn shadowing_reads_the_outer_source_then_restores_its_binding() {
    use mech_core::ValueDataDraft::{Matrix, U64};

    for body in [
        "inner := [x | x <- x]",
        "inner := [x | i <- [1u64 2u64], x := x[i]]",
    ] {
        let source =
            format!("x := [3u64 4u64]\n{body}\nanswer := [inner[1] inner[2] x[1] x[2]]\nanswer");
        check_collection_outputs(&source, Matrix(Box::new([U64(3), U64(4), U64(3), U64(4)])));
    }
    check_collection_outputs(
        "pairs := [(1u64,2u64) (3u64,3u64)]\nanswer := [x | (x,x) <- pairs]\nanswer",
        Matrix(Box::new([U64(3)])),
    );
}

#[cfg(all(
    test,
    feature = "resident-artifact",
    feature = "compiler",
    not(feature = "no_std")
))]
#[test]
fn checked_tuple_generators_bind_fields_in_pattern_order() {
    use mech_core::ValueDataDraft::{Matrix, U64};

    check_collection_outputs(
        "open := {(2u64,1u64),(1u64,4u64),(1u64,3u64),(1u64,4u64)}\npriorities := [item.1 | item <- open]\npriority := priorities[1]\nbatch := {item | item <- open, item.1 == priority}\nanswer := [node | (cost,node) <- batch]\nanswer",
        Matrix(Box::new([U64(3), U64(4)])),
    );
    check_collection_outputs(
        "edges := [(1u64,2u64);(2u64,3u64)]\narcs := {(b,a) | (a,b) <- edges}\nanswer := [a | (a,b) <- arcs]\nanswer",
        Matrix(Box::new([U64(2), U64(3)])),
    );
    check_collection_outputs(
        "edges := [(4u64,true) (9u64,false)]\nanswer := [z | (z,a) <- edges, a]\nanswer",
        Matrix(Box::new([U64(4)])),
    );
}

#[cfg(all(
    test,
    feature = "resident-artifact",
    feature = "compiler",
    not(feature = "no_std")
))]
#[test]
fn typed_row_filter_rechecks_capacity_and_width_across_decoded_turns() {
    use crate::resident::{ActivationFacts, CapturedSignalInput, activate, with_filter_options};
    use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId, ResidentValueRef};

    let mut catalog = FunctionCatalogBuilder::new();
    crate::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let document = mech_syntax::draft16::parse_document("sample").unwrap();
    let syntax = document.syntax();
    fn binder(node: SyntaxNode) -> Option<PatternSyntax> {
        PatternSyntax::cast(node.clone()).or_else(|| node.children().find_map(binder))
    }
    let generator = mech_syntax::draft16::parse_document("[item | item <- sample]").unwrap();
    let pattern = binder(generator.syntax().clone()).unwrap();
    let data = |row: &[u16]| {
        ValueDataDraft::Matrix(row.iter().copied().map(ValueDataDraft::U16).collect())
    };
    for fold in [false, true] {
        let mut builder = SemanticBuilder::new(SourceSemanticAnchor::for_node(syntax));
        let schema = dynamic_row_schema(&builtin_schema_draft(BuiltinSchema::U16), syntax).unwrap();
        builder
            .input_schema_overrides
            .insert("sample".into(), schema.clone());
        let raw = builder.input_for_node(syntax).unwrap();
        let filtered = builder
            .resolved_collection(syntax, false, Default::default(), |b, start, events| {
                let retained = crate::draft16::GeneratorPattern {
                    syntax: pattern.clone(),
                    names: vec!["item".to_owned()],
                    annotations: BTreeMap::new(),
                    root: None,
                };
                let kind = crate::draft16::payload_kind(
                    &builtin_schema_draft(BuiltinSchema::U16).body,
                    &[],
                )
                .unwrap();
                let layout = GeneratorLayout::resolve(None, &retained, &kind).unwrap();
                let item =
                    b.resolved_generator(raw, &pattern, &layout, &[], start, events)?["item"];
                let limit = b.constant(BuiltinSchema::U16, ValueDataDraft::U16(30_000));
                let valid =
                    b.emit_operator(CanonicalOperator::LessThanEqual, item, limit, syntax)?;
                events.push((b.nodes.len(), Qualifier::Filter(valid)));
                let value = if fold {
                    item
                } else {
                    let factor = b.constant(BuiltinSchema::U16, ValueDataDraft::U16(1));
                    b.emit_operator(CanonicalOperator::Multiply, item, factor, syntax)?
                };
                Ok(value)
            })
            .unwrap();
        let initializer = builder.constant_draft(schema.clone(), data(&[]));
        builder.states.push(PendingState {
            initializer,
            producer_node: builder.nodes.len() as u32,
        });
        builder.emit_with_schema_draft(
            "core/assign",
            vec![filtered],
            schema,
            syntax,
            "state-definition",
            Some("kept".into()),
        );
        builder.nodes.last_mut().unwrap().state = Some(0);
        builder.publish("kept", None, PendingValue::State(0), syntax);

        let artifact = builder.finish().unwrap().compile_artifact().unwrap();
        let bytes = crate::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = crate::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        let crate::ExecutableNodeBody::Comprehension(control) = &decoded.nodes()[0].body else {
            panic!("expected ordinary collection control")
        };
        assert_eq!(control.steps.len(), if fold { 3 } else { 4 });
        for (reserve, packed) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut instance = activate(
                ReactiveInstanceId::new(832, 901),
                &decoded,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            let state = instance
                .plan
                .slots
                .iter()
                .find(|s| s.role == crate::SlotRole::State)
                .unwrap();
            assert!(!state.activation_fixed_shape);
            let slot = instance.plan.inputs[0].slot;
            // A compiler quota covers the lexical calls, even if activation
            // has certified a faster physical implementation.
            if packed {
                let input = ValueDraft {
                    schema: decoded.inputs()[0].schema,
                    shape_values: Box::new([2]),
                    data: data(&[1, 30_001]),
                }
                .finalize(&SnapshotValidationContext::new(decoded.schemas()))
                .unwrap();
                let (result, stats) = with_filter_options(reserve, true, || {
                    crate::resident::budget::with_planning_step_limit(1024, || {
                        instance.turn(&[CapturedSignalInput {
                            slot,
                            value: ResidentValueRef::Snapshot(&[Some(input)]),
                        }])
                    })
                });
                result.unwrap().unwrap();
                assert_eq!(stats.packed_filters, 0);
                assert_eq!(stats.visited, 2);
                assert_eq!(
                    instance
                        .copied_output(0)
                        .unwrap()
                        .canonical_data_draft()
                        .unwrap(),
                    data(&[1])
                );
            }
            for (row, expected) in [
                (&[0u16, 30_000, 30_001, 65_535][..], &[0u16, 30_000][..]),
                (&[30_001, 30_002][..], &[][..]),
                (&[][..], &[][..]),
                (&[1, 2, 3][..], &[1, 2, 3][..]),
            ] {
                let input = ValueDraft {
                    schema: decoded.inputs()[0].schema,
                    shape_values: Box::new([row.len() as u64]),
                    data: data(row),
                }
                .finalize(&SnapshotValidationContext::new(decoded.schemas()))
                .unwrap();
                let (result, stats) = with_filter_options(reserve, packed, || {
                    instance.turn(&[CapturedSignalInput {
                        slot,
                        value: ResidentValueRef::Snapshot(&[Some(input)]),
                    }])
                });
                result.unwrap();
                let output = instance.copied_output(0).unwrap();
                assert_eq!(output.shape().parameter_values(), &[expected.len() as u64]);
                assert_eq!(output.canonical_data_draft().unwrap(), data(expected));
                assert_eq!(
                    stats.packed_filters,
                    u64::from(packed && cfg!(feature = "convert"))
                );
                assert_eq!(stats.visited, row.len() as u64);
                assert_eq!(stats.emitted, expected.len() as u64);
                assert_eq!(
                    stats.reserved_elements,
                    if reserve { row.len() as u64 } else { 0 }
                );
                assert_eq!(stats.growths > 0, !reserve && !expected.is_empty());
                if reserve {
                    assert_eq!(stats.growth_slots, 0);
                }
            }
        }
    }
}
