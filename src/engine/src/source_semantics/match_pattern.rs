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
}

impl CheckedPattern {
    pub(crate) fn resolve(module: &Module, node: &SyntaxNode, subject: &Kind) -> CheckResult<Self> {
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
        let pattern = builder.lexical_match_pattern(
            &syntax,
            &schema,
            &mut names,
            false,
            &mut Vec::new(),
            &mut Vec::new(),
        )?;
        if !builder.inputs.is_empty() || builder.nodes.len() != names.len() {
            return Err(invalid());
        }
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
            &mut |field| {
                let name = slots
                    .get_mut(bindings.len())
                    .and_then(Option::take)
                    .ok_or_else(invalid)?;
                let kind = crate::draft16::payload_kind(&field.body, &field.dimension_parameters)
                    .map_err(|message| CheckError::from(message).at(node))?;
                bindings.push((name, kind));
                Ok::<_, CheckError>(field.clone())
            },
            &mut |value| {
                Ok(match value {
                    Value::Binding(local) => Value::Binding(*local),
                    Value::Literal(index) => {
                        let constant = builder.constants.get(*index).ok_or_else(invalid)?;
                        if constant.dynamic_payload.is_some()
                            || constant.embedded_constant.is_some()
                        {
                            return Err(invalid());
                        }
                        Value::Literal(Box::new((
                            constant.schema.as_ref().clone(),
                            constant.data.clone(),
                        )))
                    }
                    Value::Input(_) => return Err(invalid()),
                })
            },
        )?;
        if bindings.len() != slots.len() {
            return Err(invalid());
        }
        Ok(Self {
            anchor,
            subject: subject.clone(),
            schema,
            layout,
            bindings,
        })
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
            Value::Literal(data) if let ValueDataDraft::Bool(b) = data.1 => Some(b),
            _ => None,
        })
    }
}

impl SemanticBuilder {
    pub(super) fn emit_checked_pattern(
        &mut self,
        pattern: &CheckedPattern,
        subject: PendingValue,
    ) -> Result<crate::MatchPattern<usize, SchemaDraft>, SourceSemanticError> {
        let actual = self.schema_draft_of(subject)?;
        if !matches!((actual.finalize_ref(), pattern.schema.finalize_ref()),
            (Ok(actual), Ok(expected)) if actual == expected)
        {
            return Err(internal(
                pattern.anchor,
                "mismatched structural match schema".into(),
            ));
        }
        let layout = pattern
            .layout
            .try_map(&mut |schema| Ok(schema.clone()), &mut |value| {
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
                    Value::Input(_) => {
                        return Err(internal(
                            pattern.anchor,
                            "unexpected pattern capture".into(),
                        ));
                    }
                })
            })?;
        Ok(crate::MatchPattern::Structural(layout))
    }
}
