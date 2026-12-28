//! Bridge exact scalar refinements to the catalog's physical arithmetic.
//! The operation and the receiving store have independent result domains.
use super::*;
use mech_core::type_system::quantity::{Bounds, Repr};

pub(super) fn symbol(name: &str) -> Option<&'static str> {
    Some(match name {
        "math/add" => "+",
        "math/sub" => "-",
        "math/mul" => "*",
        "math/div" => "/",
        "math/mod" => "%",
        _ => return None,
    })
}

fn violation(syntax: &SyntaxNode, message: String) -> SourceSemanticError {
    SourceSemanticError {
        code: "source-semantics/integer-interval-violation",
        anchor: SourceSemanticAnchor::for_node(syntax),
        message,
    }
}

fn base(body: &SchemaBody) -> Option<SchemaBody> {
    match body {
        SchemaBody::SignedInteger(_) | SchemaBody::UnsignedInteger(_) => Some(body.clone()),
        SchemaBody::IntegerInterval(range) => Some(range.base_body()),
        _ => None,
    }
}

fn repr(body: &SchemaBody) -> Option<Repr> {
    Repr::from_builtin(builtin_kind(representation(&base(body)?)?)?)
}

fn domain(body: &SchemaBody) -> Option<Bounds> {
    match body {
        SchemaBody::IntegerInterval(range) => Some(Bounds::from_interval(*range)),
        _ => repr(body)?.domain(),
    }
}

pub(super) fn known_result(
    name: &str,
    output: &SchemaBody,
    left: &ValueDataDraft,
    right: &ValueDataDraft,
    syntax: &SyntaxNode,
) -> Result<Option<ValueDataDraft>, SourceSemanticError> {
    let Some(op) = symbol(name) else {
        return Ok(None);
    };
    let repr = match output {
        SchemaBody::Rational64 => Repr::R64,
        _ => match repr(output) {
            Some(repr) => repr,
            None => return Ok(None),
        },
    };
    // Catalog resolution already selected the arithmetic representation.
    // A constant can prove this edge safe or failing, never reselect it.
    let (Ok(x), Ok(y)) = (
        crate::numeric_storage::number(left),
        crate::numeric_storage::number(right),
    ) else {
        return Ok(None);
    };
    let exact = |kind: &mech_core::type_system::quantity::NumericKind| {
        kind.repr == repr || kind.repr.is_integer()
    };
    if !x.kind().is_some_and(exact) || !y.kind().is_some_and(exact) {
        return Ok(None);
    }
    let value = x
        .represented_binary(op, &y, repr, (1, 1))
        .map_err(|message| {
            if repr == Repr::R64 {
                SourceSemanticError {
                    code: "source-semantics/rational-arithmetic",
                    anchor: SourceSemanticAnchor::for_node(syntax),
                    message,
                }
            } else {
                violation(syntax, message)
            }
        })?;
    Ok(crate::numeric_storage::data(&value))
}

/// Preserve the two domains while catalog overload selection works on
/// storage representations. Intersect *after* promotion in the core planner.
pub(in super::super) struct Domains {
    op: &'static str,
    left: Bounds,
    right: Bounds,
}
impl Domains {
    pub(in super::super) fn result(
        self,
        mut output: SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<SchemaDraft, SourceSemanticError> {
        if let Some(repr) = repr(&output.body) {
            let bounds = self
                .left
                .binary(self.op, &self.right, repr)
                .map_err(|e| violation(syntax, e))?;
            let interval = bounds.as_interval(&output.body).ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "invalid arithmetic result interval".to_owned(),
                )
            })?;
            output.body = SchemaBody::IntegerInterval(interval);
        }
        Ok(output)
    }
}

impl SemanticBuilder {
    pub(in super::super) fn same_integer_storage(a: &SchemaBody, b: &SchemaBody) -> bool {
        (matches!(a, SchemaBody::IntegerInterval(_)) || matches!(b, SchemaBody::IntegerInterval(_)))
            && base(a).is_some_and(|x| Some(x) == base(b))
    }

    pub(in super::super) fn arithmetic_inputs(
        &mut self,
        name: &str,
        inputs: &mut [PendingValue],
        syntax: &SyntaxNode,
    ) -> Result<Option<Domains>, SourceSemanticError> {
        let (Some(op), [left, right]) = (symbol(name), inputs) else {
            return Ok(None);
        };
        let a = &self.schema_draft(*left)?.body;
        let b = &self.schema_draft(*right)?.body;
        if !matches!(a, SchemaBody::IntegerInterval(_))
            && !matches!(b, SchemaBody::IntegerInterval(_))
        {
            return Ok(None);
        }
        let domains = domain(a)
            .zip(domain(b))
            .map(|(left, right)| Domains { op, left, right });
        for value in [left, right] {
            if let SchemaBody::IntegerInterval(interval) = self.schema_draft(*value)?.body {
                let target = SchemaDraft {
                    body: interval.base_body(),
                    dimension_parameters: Box::new([]),
                };
                *value = self.integer_view(*value, &target, syntax)?;
            }
        }
        Ok(domains)
    }

    pub(in super::super) fn integer_view(
        &mut self,
        value: PendingValue,
        target: &SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let bounds = domain(&target.body).ok_or_else(|| {
            internal(
                SourceSemanticAnchor::for_node(syntax),
                "missing integer representation".to_owned(),
            )
        })?;
        let evidence = self.numeric_evidence(value).cloned();
        if let Some(data) = evidence.as_ref() {
            if let SchemaBody::IntegerInterval(range) = target.body
                && !integer_interval_contains_draft(range, data)
            {
                return Err(violation(
                    syntax,
                    format!("value outside interval {}..={}", bounds.lo, bounds.hi),
                ));
            }
            if matches!(value, PendingValue::Constant(_)) {
                return Ok(self.constant_draft(target.clone(), data.clone()));
            }
        }
        let one = self.constant(BuiltinSchema::U64, ValueDataDraft::U64(1));
        let edge = self.checked_integer_edge(value, target.clone(), bounds, [one, one], syntax)?;
        if let PendingValue::Node(index) = edge
            && let PendingNodeBody::Operation { known_scalar, .. } =
                &mut self.nodes[index as usize].body
        {
            *known_scalar = evidence.map(Box::new);
        }
        Ok(edge)
    }

    /// One operation for exact scaling, checked refinement and erasure.
    pub(in super::super) fn checked_integer_edge(
        &mut self,
        input: PendingValue,
        target: SchemaDraft,
        bounds: Bounds,
        ratio: [PendingValue; 2],
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let schema = representation(&target.body).ok_or_else(|| {
            internal(
                SourceSemanticAnchor::for_node(syntax),
                "invalid integer storage".to_owned(),
            )
        })?;
        let mut inputs = vec![input];
        for bound in [bounds.lo, bounds.hi] {
            let data = scalar_data(schema, &bound.to_string()).ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "invalid integer endpoint".to_owned(),
                )
            })?;
            inputs.push(self.constant_draft(target.clone(), data));
        }
        inputs.extend(ratio);
        Ok(self.emit_with_schema_draft(
            "core/quantity-integer",
            inputs,
            target,
            syntax,
            "conversion",
            None,
        ))
    }
}
