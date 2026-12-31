//! Freeze the ordinary lexical pattern at a checked match occurrence.
//! Its slots and literals are local to the arm, independent of graph indices.
use super::*;
use crate::draft16::{CheckError, CheckResult, Kind, Module};
use crate::{CollectionPattern, MatchPatternValue as Value};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedPattern {
    anchor: SourceSemanticAnchor,
    subject: Kind,
    schema: SchemaDraft,
    layout: CollectionPattern<SchemaDraft, Value<Box<(SchemaDraft, ValueDataDraft)>>>,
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
        let mut checked = Self {
            anchor,
            subject: subject.clone(),
            schema,
            layout,
            bindings,
            samples,
        };
        // A physical schema does not encode the unit of a numeric lane.
        // Follow the checked ordinal path through tuples and sum types.
        // The physical binding remains authoritative for graph layout.
        for i in 0..checked.bindings.len() {
            if let Some(path) = checked.binding_path(i)
                // Direct binders include the implicit present case of an
                // option. Keep their checked, already unwrapped subject.
                && !path.is_empty()
                && let Some(field) = path
                    .into_iter()
                    .try_fold(subject, |mut kind, index| {
                        // Presence is transparent in the pattern layout.
                        // A tuple field or enum ordinal consumes a path step.
                        while let Kind::Option(inner) = kind {
                            kind = inner.as_ref();
                        }
                        match kind {
                            Kind::Tuple(items) => items.get(index),
                            Kind::Enum { key, .. } => module.types.enum_fields.get(key)?.get(index)?.as_ref(),
                            _ => None,
                        }
                    })
                // A typed pattern can narrow a dynamic payload. Its checked
                // projection is stronger than the declared wildcard.
                && !matches!(field, Kind::Any)
            {
                checked.bindings[i].1.clone_from(field);
            }
        }
        Ok(checked)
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
