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

pub(super) fn base(body: &SchemaBody) -> Option<SchemaBody> {
    match body {
        SchemaBody::SignedInteger(_) | SchemaBody::UnsignedInteger(_) => Some(body.clone()),
        SchemaBody::IntegerInterval(range) => Some(range.base_body()),
        _ => None,
    }
}

pub(super) fn repr(body: &SchemaBody) -> Option<Repr> {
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
    pub(super) fn resolve(
        self,
        repr: Repr,
        syntax: &SyntaxNode,
    ) -> Result<Bounds, SourceSemanticError> {
        self.left
            .binary(self.op, &self.right, repr)
            .map_err(|e| violation(syntax, e))
    }

    pub(in super::super) fn result(
        self,
        mut output: SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<SchemaDraft, SourceSemanticError> {
        if let Some(repr) = repr(&output.body) {
            let bounds = self.resolve(repr, syntax)?;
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
    /// Initializers and later writes must agree on the state schema. Keep a
    /// scalar integer's declared bounds at the slot, using its physical
    /// representation only at arithmetic operands.
    pub(in super::super) fn retained_storage(
        &mut self,
        edge: PendingValue,
        kind: &crate::draft16::Kind,
        state: Option<u32>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let crate::draft16::Kind::Numeric(k) = kind else {
            return Ok(edge);
        };
        let Some(bounds) = &k.interval else {
            return Ok(edge);
        };
        let base = crate::numeric_storage::schema(k.repr);
        if !k.unit.is_scalar() {
            return self.checked_numeric_edge(edge, k, syntax);
        }
        // Arithmetic closes the upper endpoint. Keep the declaration's
        // original spelling in the public schema and reuse that same schema
        // on every write, even when the new edge has a narrower domain.
        let declared = match state {
            Some(id) => match self.schema_draft(PendingValue::State(id))?.body {
                SchemaBody::IntegerInterval(interval) => Some(interval),
                _ => None,
            },
            None => VariableDefineSyntax::cast(syntax.clone())
                .and_then(|d| d.variable()?.annotation())
                .and_then(|a| self.types.literal_interval(&a, false)),
        };
        let Some(interval) = declared.or_else(|| bounds.as_interval(&base)) else {
            return self.checked_numeric_edge(edge, k, syntax);
        };
        if interval.base_body() != base
            || &mech_core::type_system::quantity::Bounds::from_interval(interval) != bounds
        {
            return Err(internal(
                SourceSemanticAnchor::for_node(syntax),
                "state interval differs from the checked receiver".to_owned(),
            ));
        }
        let body = SchemaBody::IntegerInterval(interval);
        if self.schema_draft(edge)?.body == body {
            return Ok(edge);
        }
        self.integer_view(
            edge,
            &SchemaDraft {
                body,
                dimension_parameters: Box::new([]),
            },
            syntax,
        )
    }

    pub(in super::super) fn same_integer_storage(a: &SchemaBody, b: &SchemaBody) -> bool {
        (matches!(a, SchemaBody::IntegerInterval(_)) || matches!(b, SchemaBody::IntegerInterval(_)))
            && base(a).is_some_and(|x| Some(x) == base(b))
    }

    pub(super) fn integer_domain(&self, edge: PendingValue) -> Option<Bounds> {
        let body = &self.schema_draft(edge).ok()?.body;
        if let SchemaBody::IntegerInterval(interval) = body {
            return Some(Bounds::from_interval(*interval));
        }
        let repr = repr(body)?;
        if let PendingValue::Node(index) = edge
            && let PendingNodeBody::Operation { facts, .. } = &self.nodes[index as usize].body
            && let Some(range) = &facts.range
        {
            return Some((**range).clone());
        }
        if let Some(data) = self.numeric_evidence(edge)
            && let Ok(number) = crate::numeric_storage::number(data)
        {
            return number.operand_bounds();
        }
        repr.domain()
    }

    pub(super) fn integer_domains(&self, name: &str, inputs: &[PendingValue]) -> Option<Domains> {
        let [left, right] = inputs else { return None };
        Some(Domains {
            op: symbol(name)?,
            left: self.integer_domain(*left)?,
            right: self.integer_domain(*right)?,
        })
    }

    pub(in super::super) fn arithmetic_inputs(
        &mut self,
        name: &str,
        inputs: &mut [PendingValue],
        syntax: &SyntaxNode,
    ) -> Result<Option<Domains>, SourceSemanticError> {
        let (Some(_), [left, right]) = (symbol(name), inputs) else {
            return Ok(None);
        };
        let a = &self.schema_draft(*left)?.body;
        let b = &self.schema_draft(*right)?.body;
        if !matches!(a, SchemaBody::IntegerInterval(_))
            && !matches!(b, SchemaBody::IntegerInterval(_))
        {
            return Ok(None);
        }
        let domains = self.integer_domains(name, &[*left, *right]);
        for value in [left, right] {
            *value = self.integer_storage(*value, syntax)?;
        }
        Ok(domains)
    }

    pub(in super::super) fn integer_storage(
        &mut self,
        value: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let SchemaBody::IntegerInterval(interval) = self.schema_draft(value)?.body else {
            return Ok(value);
        };
        let target = SchemaDraft {
            body: interval.base_body(),
            dimension_parameters: Box::new([]),
        };
        self.integer_view(value, &target, syntax)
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
        let source = self.integer_domain(value);
        let proven = source.as_ref().is_some_and(|s| s.is_subset_of(&bounds));
        let one = self.constant(BuiltinSchema::U64, ValueDataDraft::U64(1));
        let edge = self.checked_integer_edge(value, target.clone(), bounds, [one, one], syntax)?;
        if let PendingValue::Node(index) = edge
            && let PendingNodeBody::Operation { facts, .. } = &mut self.nodes[index as usize].body
        {
            facts.constant = evidence.map(Box::new);
            if proven {
                facts.proven_view = true;
                facts.range = source.map(Box::new);
            }
        }
        Ok(edge)
    }

    /// A plain integer receiver intentionally drops an inferred refinement.
    /// Keep the view separate because an earlier name can still expose
    /// the narrower kind. Resolution below coalesces unobserved copies.
    pub(in super::super) fn plain_integer_receiver(
        &mut self,
        value: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if self.control_depth != 0 || self.comprehension_depth != 0 {
            return Ok(value);
        }
        let PendingValue::Node(i) = value else {
            return Ok(value);
        };
        let producer = &self.nodes[i as usize];
        let PendingNodeBody::Operation { facts, .. } = &producer.body else {
            return Ok(value);
        };
        if facts.range.is_none() || facts.proven_view || producer.state.is_some() {
            return Ok(value);
        }
        let constant = facts.constant.clone();
        let schema = producer.schema.clone();
        let copy = self.emit_with_schema_draft(
            "core/assign",
            vec![value],
            schema,
            syntax,
            "conversion",
            None,
        );
        if let PendingValue::Node(id) = copy
            && let PendingNodeBody::Operation { facts, .. } = &mut self.nodes[id as usize].body
        {
            facts.proven_view = true;
            facts.constant = constant;
        }
        Ok(copy)
    }

    /// Keep logical interval schemas during type checking. At the graph
    /// boundary fuse a proven view with its unique producer. Preserve
    /// both the public schema and the independent semantic identity. A
    /// second consumer may need the original type or a different range.
    pub(in super::super) fn lower_integer_views(&mut self) {
        if !self.nodes.iter().any(|node| {
            matches!(
                &node.body, PendingNodeBody::Operation { facts, .. } if facts.proven_view
            )
        }) {
            return;
        }
        let mut uses = vec![0u8; self.nodes.len()];
        for edge in self
            .nodes
            .iter()
            .flat_map(|n| n.inputs.iter())
            .chain(self.states.iter().map(|s| &s.initializer))
            .chain(self.constraints.iter().map(|c| &c.value))
            .chain(self.outputs.iter().map(|o| &o.source))
        {
            if let PendingValue::Node(index) = *edge {
                let count = &mut uses[index as usize];
                *count = count.saturating_add(1);
            }
        }
        let mut replacements = BTreeMap::new();
        for view in 0..self.nodes.len() {
            let node = &self.nodes[view];
            if !matches!(&node.body, PendingNodeBody::Operation { facts, .. } if facts.proven_view)
                || node.state.is_some()
            {
                continue;
            }
            let Some(&PendingValue::Node(parent)) = node.inputs.first() else {
                continue;
            };
            if uses[parent as usize] != 1 {
                continue;
            }
            let producer = replacements
                .get(&parent)
                .copied()
                .flatten()
                .unwrap_or(PendingValue::Node(parent));
            let PendingValue::Node(index) = producer else {
                continue;
            };
            let schema = node.schema.clone();
            let root = &mut self.nodes[index as usize];
            if root.state.is_some()
                || !matches!(&root.body, PendingNodeBody::Operation{facts,..} if facts.range.is_some() && !facts.proven_view)
                || base(&root.schema.body) != base(&schema.body)
            {
                continue;
            }
            // Only arithmetic producers can write a refined result directly.
            // A narrowing guard, scale change or potential failure is never
            // a view and must stay at its original position.
            root.schema = schema;
            replacements.insert(view as u32, Some(producer));
        }
        if !replacements.is_empty() {
            self.replace_pending_nodes(replacements);
        }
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
        let target = self.numeric_output_shape([input], target, syntax)?;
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
