//! Freeze the ordinary lexical pattern at a checked match occurrence.
//! Its slots and literals are local to the arm, independent of graph indices.
use super::*;
use crate::draft16::{CheckError, CheckResult, Kind, Module};
use crate::{CollectionPattern, MatchPatternValue as Value};

type Layout = CollectionPattern<SchemaDraft, Value<Box<(SchemaDraft, ValueDataDraft)>>>;

impl ScalarLiteral {
    pub(crate) fn boolean(value: bool) -> Self {
        Self {
            value: LiteralPayload::Bool(value),
            actual: BuiltinSchema::Bool,
            storage: BuiltinSchema::Bool,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedPattern {
    anchor: SourceSemanticAnchor,
    subject: Kind,
    schema: SchemaDraft,
    layout: Layout,
    condition: Option<Box<crate::draft16::Expr>>,
    bindings: Vec<(String, Kind)>,
    samples: Vec<(crate::draft16::Expr, Kind)>,
}

impl CheckedPattern {
    /// The trigger checker and lexical patterns use exactly the same payload schemas.
    pub(crate) fn payload(kind: &Kind, node: &SyntaxNode) -> CheckResult<SchemaDraft> {
        Ok(SemanticBuilder::checked_payload_schema(kind, node)?)
    }

    /// Resolve the data projections of a successful structural binding.
    pub(crate) fn binding_path(&self, local: usize) -> Option<Vec<usize>> {
        fn path<S, V>(p: &CollectionPattern<S, V>, wanted: usize, out: &mut Vec<usize>) -> bool {
            use CollectionPattern::*;
            match p {
                Bind { local, .. } => *local as usize == wanted,
                Enum {
                    ordinal,
                    payload: Some(inner),
                } => {
                    out.push(*ordinal as usize);
                    if path(inner, wanted, out) {
                        return true;
                    }
                    out.pop();
                    false
                }
                Tuple(items) => items.iter().enumerate().any(|(i, p)| {
                    out.push(i);
                    if path(p, wanted, out) {
                        return true;
                    }
                    out.pop();
                    false
                }),
                _ => false,
            }
        }
        let mut out = Vec::new();
        path(&self.layout, local, &mut out).then_some(out)
    }

    pub(crate) fn resolve(
        module: &Module,
        node: &SyntaxNode,
        subject: &Kind,
        activation: bool,
        guard: Option<&crate::draft16::Expr>,
        mut sample: impl FnMut(&SyntaxNode, &Kind) -> CheckResult<crate::draft16::Expr>,
    ) -> CheckResult<Self> {
        let anchor = SourceSemanticAnchor::for_node(node);
        let syntax = PatternSyntax::cast(node.clone()).ok_or("missing match pattern")?;
        let schema = SemanticBuilder::checked_payload_schema(subject, node)?;
        let invalid = || {
            CheckError::new(
                "source-semantics/incompatible-match-pattern",
                "a structural pattern requires lexical bindings and constant comparisons",
            )
            .at(node)
        };
        // Give the ordinary pattern builder a private lexical scope with
        // the defining module's declarations. No graph inputs, operations
        // or provider captures can escape into the checked pattern.
        let mut builder = SemanticBuilder::new(anchor);
        builder.types.clone_from(&module.types);
        builder
            .imported_enum_qualifiers
            .clone_from(&module.imported_enum_qualifiers);
        let mut names = BTreeMap::new();
        let mut expressions = Vec::new();
        let mut inputs = Vec::new();
        let pattern = builder.lexical_match_pattern(
            &syntax,
            &schema,
            &mut names,
            &mut BTreeMap::new(),
            activation.then_some(&mut expressions),
            activation,
            &mut inputs,
            &mut Vec::new(),
        )?;
        if builder.inputs.len() != expressions.len() || builder.nodes.len() != names.len() {
            return Err(invalid());
        }
        let samples = inputs
            .iter()
            .map(|input| {
                let PendingValue::Input(index) = *input else {
                    return Err(invalid());
                };
                let expr = expressions.get(index as usize).ok_or_else(invalid)?;
                let schema = &builder.inputs[index as usize].schema;
                let kind = crate::draft16::payload_kind(&schema.body, &schema.dimension_parameters)
                    .map_err(|msg| CheckError::from(msg).at(expr.syntax()))?;
                Ok((sample(expr.syntax(), &kind)?, kind))
            })
            .collect::<CheckResult<Vec<_>>>()?;
        let mut slots = vec![None; names.len()];
        for (name, value) in names {
            let PendingValue::Node(index) = value else {
                return Err(invalid());
            };
            let slot = slots.get_mut(index as usize).ok_or_else(invalid)?;
            *slot = Some(name);
        }
        let mut bindings = Vec::with_capacity(slots.len());
        let layout = pattern.try_map(
            &mut |local, field| {
                if local as usize != bindings.len() {
                    return Err(invalid());
                }
                let name = slots
                    .get_mut(bindings.len())
                    .and_then(Option::take)
                    .ok_or_else(invalid)?;
                let kind = crate::draft16::payload_kind(&field.body, &field.dimension_parameters)
                    .map_err(|message| CheckError::from(message).at(node))?;
                bindings.push((name, kind));
                Ok::<_, CheckError>((local, field.clone()))
            },
            &mut |value| {
                Ok(match value {
                    Value::Binding(local) => Value::Binding(*local),
                    Value::Literal(index) => {
                        let constant = builder.constants.get(*index).ok_or_else(invalid)?;
                        if constant.embedded_constant.is_some() {
                            return Err(invalid());
                        }
                        Value::Literal(Box::new((
                            constant.schema.as_ref().clone(),
                            constant.data.clone(),
                        )))
                    }
                    Value::Input(i) if (*i as usize) < samples.len() => Value::Input(*i),
                    Value::Input(_) => return Err(invalid()),
                })
            },
        )?;
        if bindings.len() != slots.len() {
            return Err(invalid());
        }
        // Before erasure, visit comparisons as well as binders. Rebuild the
        // dense lexical indices in encounter order so an extra operand never
        // changes the meaning of a later backreference.
        let mut layout = layout;
        let mut projections = Projections {
            module,
            node,
            physical: bindings,
            slots: Vec::new(),
            bindings: Vec::new(),
            comparisons: Vec::new(),
        };
        projections.visit(&mut layout, Some(subject))?;
        let mut condition = None;
        for (left, right) in projections.comparisons.into_iter().rev() {
            condition = Some(Box::new(crate::draft16::Arm::equality_guard(
                node,
                &projections.bindings[left].0,
                &projections.bindings[right].0,
                condition
                    .map(|expr: Box<_>| *expr)
                    .or_else(|| guard.cloned()),
            )));
        }
        Ok(Self {
            anchor,
            subject: subject.clone(),
            schema,
            layout,
            bindings: projections.bindings,
            samples,
            condition,
        })
    }

    pub(crate) fn condition(&self) -> Option<&crate::draft16::Expr> {
        self.condition.as_deref()
    }

    pub(crate) fn samples(&self) -> &[(crate::draft16::Expr, Kind)] {
        &self.samples
    }

    pub(crate) fn bindings(&self) -> &[(String, Kind)] {
        &self.bindings
    }

    pub(crate) fn belongs_to(&self, source: &SyntaxNode, subject: &Kind) -> bool {
        self.anchor == SourceSemanticAnchor::for_node(source) && &self.subject == subject
    }

    pub(crate) fn space(&self) -> StructuralCoverageSpace {
        structural_coverage_space(&self.schema)
    }

    pub(crate) fn coverage(&self) -> StructuralCoveragePattern {
        structural_coverage_pattern(&self.layout, &self.schema, &|v| match v {
            Value::Literal(data) => coverage_literal(&data.1),
            _ => None,
        })
    }
}

struct Projections<'a> {
    module: &'a Module,
    node: &'a SyntaxNode,
    physical: Vec<(String, Kind)>,
    slots: Vec<usize>,
    bindings: Vec<(String, Kind)>,
    comparisons: Vec<(usize, usize)>,
}

impl Projections<'_> {
    fn visit(&mut self, pattern: &mut Layout, semantic: Option<&Kind>) -> CheckResult<()> {
        use CollectionPattern as P;
        let mut field = semantic;
        while let Some(Kind::Option(inner)) = field {
            field = Some(inner);
        }
        match pattern {
            P::Bind { local, .. } => {
                let (name, physical) = self
                    .physical
                    .get(*local as usize)
                    .ok_or("missing pattern binding")?;
                let kind = match semantic {
                    Some(Kind::Matrix(element, _)) if let Kind::Matrix(_, axes) = physical => {
                        Kind::Matrix(element.clone(), axes.clone())
                    }
                    Some(Kind::Option(_)) if !matches!(physical, Kind::Option(_)) => {
                        field.unwrap_or(physical).clone()
                    }
                    Some(Kind::Any | Kind::Dynamic) | None => physical.clone(),
                    Some(k) => k.clone(),
                };
                self.slots.push(self.bindings.len());
                *local = self.bindings.len() as u32;
                self.bindings.push((name.clone(), kind));
            }
            P::Equal(Value::Binding(index)) => {
                let left = *self
                    .slots
                    .get(*index as usize)
                    .ok_or("missing repeated pattern binding")?;
                *index = left as u32;
                if let Some(right) = semantic {
                    let prior = &self.bindings[left].1;
                    if let (Kind::Numeric(a), Kind::Numeric(b)) = (prior, right) {
                        if a.unit != b.unit {
                            // A comparison may require unit scaling. Use the same
                            // checked comparison as an explicit equality guard.
                            let local = self.bindings.len();
                            self.comparisons.push((left, local));
                            self.bindings
                                .push((format!("$pattern-{local}"), right.clone()));
                            *pattern = P::Bind {
                                local: local as u32,
                                schema: CheckedPattern::payload(right, self.node)?,
                            };
                        }
                    } else if prior != right && !matches!(right, Kind::Any | Kind::Dynamic) {
                        return Err(CheckError::new(
                            "source-semantics/incompatible-match-pattern",
                            "repeated binding has incompatible semantic kinds or units",
                        )
                        .at(self.node));
                    }
                }
            }
            P::Enum {
                ordinal,
                payload: Some(child),
            } => {
                let inner = match field {
                    Some(Kind::Enum { key, .. }) => self
                        .module
                        .types
                        .enum_fields
                        .get(key)
                        .and_then(|fields| fields.get(*ordinal as usize))
                        .and_then(Option::as_ref),
                    _ => None,
                };
                self.visit(child, inner)?;
            }
            P::Tuple(items) => {
                for (i, p) in items.iter_mut().enumerate() {
                    let inner = match field {
                        Some(Kind::Tuple(items)) => items.get(i),
                        _ => None,
                    };
                    self.visit(p, inner)?;
                }
            }
            P::Array {
                prefix,
                rest,
                suffix,
            } => {
                let inner = match field {
                    Some(Kind::Matrix(element, _)) => Some(element.as_ref()),
                    _ => None,
                };
                for p in prefix.iter_mut() {
                    self.visit(p, inner)?;
                }
                if let Some(p) = rest {
                    self.visit(p, field)?;
                }
                for p in suffix.iter_mut() {
                    self.visit(p, inner)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl SemanticBuilder {
    pub(super) fn emit_checked_pattern(
        &mut self,
        pattern: &CheckedPattern,
        subject: PendingValue,
        samples: &[PendingValue],
        inputs: &mut ordered_effects::MatchInputs,
    ) -> Result<crate::MatchPattern<usize, SchemaDraft>, SourceSemanticError> {
        let actual = self.schema_draft_of(subject)?;
        // A call can preserve the exact size of an argument accepted by
        // an open set parameter. The pattern still tests the live count.
        if !matches!((actual.finalize_ref(), pattern.schema.finalize_ref()),
            (Ok(source), Ok(expected)) if source == expected || can_widen_set_result(&actual, &pattern.schema))
        {
            return Err(internal(
                pattern.anchor,
                "mismatched structural match schema".into(),
            ));
        }
        let layout = pattern.layout.try_map(
            &mut |local, schema| Ok((local, schema.clone())),
            &mut |value| {
                Ok(match value {
                    Value::Binding(local) => Value::Binding(*local),
                    Value::Literal(data) => {
                        let PendingValue::Constant(index) =
                            self.constant_draft(data.0.clone(), data.1.clone())
                        else {
                            unreachable!()
                        };
                        Value::Literal(index)
                    }
                    Value::Input(index) => {
                        let edge = samples
                            .get(*index as usize)
                            .filter(|_| inputs.event.is_some())
                            .ok_or_else(|| {
                                internal(pattern.anchor, "missing activation sample".into())
                            })?;
                        Value::Input(self.pattern_input(
                            *edge,
                            &mut inputs.values,
                            &mut inputs.captures,
                        )?)
                    }
                })
            },
        )?;
        Ok(crate::MatchPattern::Structural(layout))
    }
}
