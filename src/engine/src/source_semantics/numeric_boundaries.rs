//! A checked operation keeps its finite-domain obligation even when a call,
//! a compound store or a selected read-modify-write bypasses operator syntax.
use super::*;
use crate::draft16::Kind;
use mech_core::type_system::quantity::{Number, NumericKind, Repr};
#[path = "integer_boundaries.rs"]
mod integer;

impl crate::source_semantics::CheckedOperation {
    /// Report a failed numeric operation at the point where its two
    /// operands are still available, including a failed matrix lane.
    pub(crate) fn failure(
        operator: CanonicalOperator,
        a: &Number,
        b: &Number,
        message: String,
    ) -> (&'static str, String) {
        let code = match message.as_str() {
            "division by zero" | "remainder by zero" => "source-semantics/zero-divisor",
            "floating overflow" => "source-semantics/non-finite-result",
            "reduced rational exceeds r64" => "source-semantics/rational-arithmetic",
            _ if operator == CanonicalOperator::Modulus => "source-semantics/invalid-modulus-kind",
            _ if operator_name(operator).1 == Some(BuiltinSchema::Bool) => {
                "source-semantics/incompatible-comparison-kinds"
            }
            _ if matches!(
                operator,
                CanonicalOperator::Add
                    | CanonicalOperator::Subtract
                    | CanonicalOperator::Multiply
                    | CanonicalOperator::Divide
            ) && [a, b]
                .into_iter()
                // An open fraction cannot inhabit an integer peer. That
                // fails at operand selection, before any interval check.
                .all(|n| match n.kind() {
                    Some(k) => k.repr.is_integer(),
                    None => n.as_integer().is_some(),
                })
                && (a.kind().is_some() || b.kind().is_some()) =>
            {
                "source-semantics/integer-interval-violation"
            }
            _ => "source-semantics/non-numeric-arithmetic-kind",
        };
        let message = if code == "source-semantics/zero-divisor" {
            format!(
                "{} requires a nonzero divisor ({message})",
                operator_name(operator).0
            )
        } else {
            message
        };
        (code, message)
    }
}

/// The same semantic identity guards host inputs, captures, result
/// publication and state migration. Each child contributes at most once.
pub(super) fn storage_key(kind: &Kind) -> Option<[u8; 32]> {
    use sha2::{Digest, Sha256};
    if kind.has_nominal_payload() {
        // Include enclosing structure, type arguments and declaration origin.
        // A list of tickets and a ticket must never share a public key.
        let mut hash = Sha256::new();
        hash.update(b"mech-nominal-state-v1");
        hash.update(serde_json::to_vec(kind).expect("serializable checked nominal identity"));
        return Some(hash.finalize().into());
    }
    match kind {
        Kind::Meta(_) => {
            // All reified kinds use the same physical schema. A retained
            // slot must still reject migration between different witnesses.
            let mut hash = Sha256::new();
            hash.update(b"mech-kind-state-v1");
            hash.update(serde_json::to_vec(kind).expect("serializable checked kind"));
            Some(hash.finalize().into())
        }
        Kind::QuantityKey(k) => {
            let mut hash = Sha256::new();
            hash.update(b"mech-quantity-key-v1");
            hash.update(unit_key(k));
            hash.update(k.repr.name().as_bytes());
            Some(hash.finalize().into())
        }
        Kind::Numeric(k) if k.repr == Repr::Cr64 => Some(complex_key(k)),
        Kind::Numeric(k) if !k.unit.is_scalar() || k.interval.is_some() => Some(unit_key(k)),
        Kind::Matrix(element, _)
        | Kind::Option(element)
        | Kind::Set(element)
        | Kind::ExactSet(element, _) => storage_key(element),
        Kind::Map(k, v) => {
            let (key, value) = (storage_key(k), storage_key(v));
            if key.is_none() && value.is_none() {
                return None;
            }
            let mut hash = Sha256::new();
            hash.update(b"mech-map-state-v1");
            hash.update(key.unwrap_or_default());
            hash.update(value.unwrap_or_default());
            Some(hash.finalize().into())
        }
        Kind::Tuple(fields) => {
            let mut hash = Sha256::new();
            hash.update(b"mech-tuple-state-v1");
            let mut semantic = false;
            for field in fields {
                let key = storage_key(field);
                semantic |= key.is_some();
                hash.update(key.unwrap_or_default());
            }
            semantic.then(|| hash.finalize().into())
        }
        Kind::Table(columns, _) | Kind::Record(columns) => {
            let mut semantic = false;
            let mut hash = Sha256::new();
            hash.update(if matches!(kind, Kind::Record(_)) {
                &b"mech-record-state-v1"[..]
            } else {
                &b"mech-table-state-v1"[..]
            });
            for (name, column) in columns {
                hash.update((name.len() as u64).to_le_bytes());
                hash.update(name.as_bytes());
                let key = storage_key(column);
                semantic |= key.is_some();
                hash.update(key.unwrap_or_default());
            }
            semantic.then(|| hash.finalize().into())
        }
        _ => None,
    }
}

// Hash declaration identities in canonical order with length-delimited names
// and the reduced exact scale. Equivalent aliases have identical keys.
fn unit_key(kind: &mech_core::type_system::quantity::NumericKind) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let unit = &kind.unit;
    let mut hash = Sha256::new();
    hash.update(b"mech-state-unit-v1");
    hash.update((unit.dimensions().len() as u64).to_le_bytes());
    for (name, exponent) in unit.dimensions() {
        hash.update((name.len() as u64).to_le_bytes());
        hash.update(name.as_bytes());
        hash.update(exponent.to_le_bytes());
    }
    for n in [unit.scale().numer(), unit.scale().denom()] {
        let bytes = n.to_signed_bytes_le();
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    if let Some(bounds) = &kind.interval {
        hash.update(b"integer-refinement-v1");
        for endpoint in [&bounds.lo, &bounds.hi] {
            let bytes = endpoint.to_signed_bytes_le();
            hash.update((bytes.len() as u64).to_le_bytes());
            hash.update(bytes);
        }
    }
    hash.finalize().into()
}

// A rational pair and a complex rational have the same physical schema.
// Bind the public identity to the checked representation before erasure.
fn complex_key(kind: &NumericKind) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(b"mech-complex-rational-v1");
    hash.update(unit_key(kind));
    hash.finalize().into()
}

#[derive(Default, PartialEq, Eq)]
enum FloatEdge {
    #[default]
    Checked,
    Ieee,
    ImplicitGuard,
}

#[derive(Default)]
pub(super) struct ScalarFacts {
    float_edge: FloatEdge,
    pub(super) constant: Option<Box<ValueDataDraft>>,
    // A known initial value can diagnose a bad activation. It must never
    // contribute to a range, remove a live check or fold a future value.
    initial: Option<Box<ValueDataDraft>>,
    pub(super) range: Option<Box<mech_core::type_system::quantity::Bounds>>,
    pub(super) proven_view: bool,
    complex_rational: bool,
}

/// Only a literal (possibly parenthesized or negated) is still open to
/// peer typing. A folded constant, a suffix and an expression are fixed.
fn open_literal(node: &SyntaxNode) -> Option<(mech_syntax::document::NumberSyntax, bool)> {
    use mech_syntax::document::{NegateFactorSyntax, ParentheticalExpressionSyntax};
    if let Some(literal) = LiteralSyntax::cast(node.clone()) {
        if let Some(LiteralValueSyntax::Number(n)) = literal.value()
            && literal.annotation().is_none()
            && selected_integer_suffix(&n).is_ok_and(|s| s.is_none())
        {
            return Some((n, false));
        }
        return None;
    }
    if let Some(group) = ParentheticalExpressionSyntax::cast(node.clone()) {
        return open_literal(group.expression()?.syntax());
    }
    if let Some(negate) = NegateFactorSyntax::cast(node.clone()) {
        let (number, negative) = open_literal(negate.operand()?.syntax())?;
        return Some((number, !negative));
    }
    node.children().find_map(|child| {
        (child.range() == node.range())
            .then(|| open_literal(&child))
            .flatten()
    })
}

pub(super) fn open_number(node: &SyntaxNode) -> bool {
    open_literal(node).is_some()
}

fn literal_source(node: &SyntaxNode) -> Option<String> {
    let (number, negative) = open_literal(node)?;
    let source = canonical_number_source(&number).ok()?;
    Some(if negative {
        format!("-{source}")
    } else {
        source
    })
}

pub(super) fn is_ordering(op: CanonicalOperator) -> bool {
    use CanonicalOperator::*;
    matches!(
        op,
        LessThan | LessThanEqual | GreaterThan | GreaterThanEqual
    )
}

/// A peer contributes just its base representation, never a refinement or shape.
pub(super) fn representation(body: &SchemaBody) -> Option<BuiltinSchema> {
    match body {
        SchemaBody::Matrix { element, .. } => representation(element),
        SchemaBody::IntegerInterval(interval) => representation(&interval.base_body()),
        _ => builtin_schema_for_body(body).filter(|b| builtin_kind(*b).is_some_and(is_numeric)),
    }
}

/// Only a direct literal can be deferred while evaluating the other
/// operand. Expressions, including folded values, already have an edge.
#[derive(Clone, Copy)]
pub(super) enum Operand<'a> {
    Edge {
        value: PendingValue,
        source: Option<&'a FormulaSyntax>,
    },
    Literal(&'a FormulaSyntax),
}

impl Operand<'_> {
    /// Accumulated operations and synthesized reads have no single source operand.
    pub(super) fn derived(value: PendingValue) -> Self {
        Self::Edge {
            value,
            source: None,
        }
    }

    fn edge(self) -> Option<PendingValue> {
        match self {
            Self::Edge { value, .. } => Some(value),
            Self::Literal(_) => None,
        }
    }
}

impl SemanticBuilder {
    fn numeric_facts(&self, edge: PendingValue) -> Option<&ScalarFacts> {
        if let PendingValue::Node(index) = edge
            && let PendingNodeBody::Operation { facts, .. } = &self.nodes[index as usize].body
        {
            return Some(facts);
        }
        None
    }

    /// Preserve representation and refinements before fusing graph views.
    /// Do not expose a constant's current magnitude as a permanent range.
    pub(super) fn numeric_output_keys(
        &self,
    ) -> Result<BTreeMap<u32, SemanticIdentity>, SourceSemanticError> {
        use mech_core::type_system::quantity::Bounds;
        let mut keys = BTreeMap::new();
        for (i, output) in self.outputs.iter().enumerate() {
            let body = &self.schema_draft(output.source)?.body;
            let facts = self.numeric_facts(output.source);
            let key = if facts.is_some_and(|f| f.complex_rational) {
                complex_key(&NumericKind::scalar(Repr::Cr64))
            } else {
                let range = match body {
                    SchemaBody::IntegerInterval(interval) => Some(Bounds::from_interval(*interval)),
                    _ => facts
                        .filter(|f| !f.proven_view)
                        .and_then(|f| f.range.as_deref())
                        .cloned(),
                };
                let Some(range) = range else { continue };
                let repr = integer::repr(body).ok_or_else(|| {
                    internal(
                        output.anchor,
                        "invalid refinement representation".to_owned(),
                    )
                })?;
                let mut k = NumericKind::scalar(repr);
                k.interval = Some(range);
                unit_key(&k)
            };
            keys.insert(i as u32, SemanticIdentity::Public(key));
        }
        Ok(keys)
    }

    /// A represented edge carries the current version's evidence. Its
    /// initializer is never a substitute for the magnitude of a live input.
    fn numeric_input(
        &self,
        edge: PendingValue,
        operator: Option<CanonicalOperator>,
    ) -> Result<Option<Number>, SourceSemanticError> {
        let schema = self.schema_draft_of(edge)?;
        // Only a scalar element defines a lane. Nested collections and
        // structural operators continue through their catalog contracts.
        if let SchemaBody::Matrix { element, .. } = &schema.body {
            if let SchemaBody::IntegerInterval(interval) = element.as_ref()
                && operator.is_some_and(is_ordering)
            {
                let mut kind = NumericKind::scalar(
                    integer::repr(element).expect("a validated interval has integer storage"),
                );
                kind.interval = Some(mech_core::type_system::quantity::Bounds::from_interval(
                    *interval,
                ));
                return Ok(Some(Number::unknown(kind)));
            }
            let Some(repr) = builtin_schema_for_body(element)
                .and_then(builtin_kind)
                .and_then(Repr::from_builtin)
            else {
                return Ok(None);
            };
            return Ok(Some(Number::unknown(NumericKind::scalar(repr))));
        }
        let repr = match representation(&schema.body)
            .and_then(builtin_kind)
            .and_then(Repr::from_builtin)
        {
            Some(repr) => repr,
            None if self.numeric_facts(edge).is_some_and(|f| f.complex_rational) => Repr::Cr64,
            None => return Ok(None),
        };
        let mut k = NumericKind::scalar(repr);
        k.interval = self.integer_domain(edge);
        if let Some(n) = self
            .numeric_evidence(edge)
            .and_then(|v| crate::numeric_storage::number(v).ok())
            && n.kind().is_some_and(|kind| kind.repr == repr)
        {
            // A declared interval still determines the operation domain
            // even when a constant proves the particular result.
            let n = if k.interval.is_some() {
                n.convert(&k, mech_core::type_system::quantity::Destination::Operand)
                    .map_err(|e| internal(self.anchor, e))?
            } else {
                n
            };
            return Ok(Some(n));
        }
        Ok(Some(Number::unknown(k)))
    }

    pub(super) fn negate_operand(
        &mut self,
        operand: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if let Some(base) = integer::base(&self.schema_draft(operand)?.body)
            && let Some(input) = self.numeric_input(operand, None)?
        {
            let result = input.negate().map_err(|message| SourceSemanticError {
                code: if matches!(base, SchemaBody::UnsignedInteger(_)) {
                    "source-semantics/non-negatable-kind"
                } else {
                    "source-semantics/integer-interval-violation"
                },
                anchor: SourceSemanticAnchor::for_node(syntax),
                message,
            })?;
            let kind = result.kind().ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "missing negation result kind".into(),
                )
            })?;
            let edge = self.emit_resolved_negation(operand, kind, syntax)?;
            return self.refine_numeric_result(edge, &result, [Some(operand)], syntax);
        }
        self.emit_negation(operand, syntax)
    }

    /// Checked integer arguments retain their refinements up to the physical
    /// kernel. The negated domain describes only successful executions.
    pub(super) fn emit_resolved_negation(
        &mut self,
        operand: PendingValue,
        result: &NumericKind,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let operand = self.checked_numeric_edge(operand, result, syntax)?;
        let edge = self.emit_negation(operand, syntax)?;
        self.record_result_domain(edge, result);
        Ok(edge)
    }

    fn record_result_domain(&mut self, edge: PendingValue, result: &NumericKind) {
        if let Some(bounds) = &result.interval
            && let PendingValue::Node(index) = edge
            && let PendingNodeBody::Operation { facts, .. } = &mut self.nodes[index as usize].body
        {
            facts.range = Some(Box::new(bounds.clone()));
        }
    }

    fn refine_numeric_result<const N: usize>(
        &mut self,
        edge: PendingValue,
        result: &Number,
        edges: [Option<PendingValue>; N],
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if matches!(self.schema_draft_of(edge)?.body, SchemaBody::Matrix { .. }) {
            return Ok(edge);
        }
        if let Some(value) = crate::numeric_storage::data(result) {
            self.record_numeric_evidence(edge, value);
        }
        // Interval arguments expose the successful domain in the
        // public schema. The physical kernel consumes base integers.
        if let Some(bounds) = result.kind().and_then(|kind| kind.interval.as_ref())
            && edges.into_iter().flatten().any(|input| {
                self.schema_draft(input)
                    .is_ok_and(|s| matches!(s.body, SchemaBody::IntegerInterval(_)))
            })
        {
            let base = self.schema_draft_of(edge)?;
            let interval = bounds.as_interval(&base.body).ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "invalid operation interval".to_owned(),
                )
            })?;
            self.integer_view(
                edge,
                &SchemaDraft {
                    body: SchemaBody::IntegerInterval(interval),
                    dimension_parameters: Box::new([]),
                },
                syntax,
            )
        } else {
            Ok(edge)
        }
    }

    fn numeric_pair(
        &mut self,
        operator: CanonicalOperator,
        operands: [Operand<'_>; 2],
        a: &Number,
        b: &Number,
        expected: Option<ExpectedSchema<'_>>,
        syntax: &SyntaxNode,
    ) -> Result<Option<PendingValue>, SourceSemanticError> {
        use crate::source_semantics::CheckedOperation;
        let receiver = literal_numeric_context(expected)
            .and_then(builtin_kind)
            .and_then(Repr::from_builtin)
            .map(NumericKind::scalar);
        let Some(decision) =
            CheckedOperation::resolve(operator, a, b, receiver.as_ref(), self.ieee_intermediates)
        else {
            return Ok(None);
        };
        let edges = operands.map(Operand::edge);
        let checked = decision.map_err(|error| {
            let message = CheckedOperation::diagnostic(error, |index| {
                let Operand::Edge {
                    source: Some(expression),
                    ..
                } = operands[index]
                else {
                    return None;
                };
                node_text(expression.syntax())
                    .ok()
                    .map(|s| s.trim().to_owned())
            });
            let (code, message) = CheckedOperation::failure(operator, a, b, message);
            SourceSemanticError {
                code,
                message,
                anchor: SourceSemanticAnchor::for_node(syntax),
            }
        })?;
        self.emit_numeric_pair(&checked, edges, syntax).map(Some)
    }

    /// Both source formulas and linked specializations carry the core plan.
    /// An absent edge is an immediate. Preserve the position of every live
    /// operand, including an edge with known compile-time evidence.
    pub(super) fn emit_numeric_pair(
        &mut self,
        checked: &crate::source_semantics::CheckedOperation,
        edges: [Option<PendingValue>; 2],
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        use crate::source_semantics::CheckedOperation;
        match checked {
            CheckedOperation::Comparison(op, plan) => {
                self.numeric_comparison(*op, edges, plan, syntax)
            }
            CheckedOperation::Arithmetic(op, plan) => {
                let edge = self.numeric_arithmetic(*op, edges, plan, syntax)?;
                self.refine_numeric_result(edge, &plan.result, edges, syntax)
            }
            CheckedOperation::DirectComparison(_)
            | CheckedOperation::WholeEquality(..)
            | CheckedOperation::Concatenate => Err(internal(
                SourceSemanticAnchor::for_node(syntax),
                "expected a checked numeric operation".into(),
            )),
        }
    }

    pub(super) fn operand<'a>(
        &mut self,
        expression: &'a FormulaSyntax,
    ) -> Result<Operand<'a>, SourceSemanticError> {
        if open_number(expression.syntax()) {
            Ok(Operand::Literal(expression))
        } else {
            self.formula(expression).map(|value| Operand::Edge {
                value,
                source: Some(expression),
            })
        }
    }

    /// Preserve source order for represented operands. Only bit operators,
    /// structural operands and unresolved dynamic schemas need catalog selection.
    pub(super) fn infix_operands(
        &mut self,
        operator: CanonicalOperator,
        inputs: [Operand<'_>; 2],
        expected: Option<ExpectedSchema<'_>>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let [a, b] = inputs;
        {
            let input = |operand| match operand {
                Operand::Edge { value, .. } => self.numeric_input(value, Some(operator)),
                Operand::Literal(node) => {
                    Ok(literal_source(node.syntax()).and_then(|s| Number::literal(&s, None).ok()))
                }
            };
            if let (Some(left), Some(right)) = (input(a)?, input(b)?)
                && let Some(result) =
                    self.numeric_pair(operator, inputs, &left, &right, expected, syntax)?
            {
                return Ok(result);
            }
        }
        let mut materialize = |operand, other: Operand<'_>| -> Result<_, SourceSemanticError> {
            match operand {
                Operand::Edge { value, .. } => Ok(value),
                Operand::Literal(node) => {
                    let repr = match other.edge() {
                        Some(peer) => representation(&self.schema_draft_of(peer)?.body),
                        None => literal_numeric_context(expected),
                    };
                    let hint = repr.map(builtin_schema_draft);
                    self.formula_with_expected(node, hint.as_ref().map(ExpectedSchema::Value))
                }
            }
        };
        let left = materialize(a, b)?;
        let right = materialize(b, a)?;
        self.emit_catalog_operator(operator, left, right, syntax)
    }

    /// Compound updates consume the same checked pair as the infix form.
    /// The receiver is applied separately, after the operation completes.
    pub(super) fn place_expression(
        &mut self,
        current: PendingValue,
        expression: &ExpressionSyntax,
        target: &SchemaDraft,
        operation: Option<CanonicalOperator>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let Some(op) = operation else {
            return self.store_input(expression, target, false);
        };
        if expression.match_arms().is_empty()
            && let Some(ExpressionBodySyntax::Formula(rhs)) = expression.body()
        {
            let operand = self.operand(&rhs)?;
            return self.infix_operands(op, [Operand::derived(current), operand], None, syntax);
        }
        let rhs = self.store_input(expression, target, true)?;
        self.emit_operator(op, current, rhs, syntax)
    }

    /// A scatter receives its replacement in the selected element domain.
    /// A plain store, including a structural expression, sees its receiver.
    pub(super) fn store_input(
        &mut self,
        expression: &ExpressionSyntax,
        target: &SchemaDraft,
        compound: bool,
    ) -> Result<PendingValue, SourceSemanticError> {
        if (compound || matches!(target.body, SchemaBody::Matrix { .. }))
            && open_number(expression.syntax())
            && let Some(schema) = representation(&target.body)
        {
            let element = builtin_schema_draft(schema);
            return Ok(self
                .expression_with_expected(expression, Some(ExpectedSchema::Value(&element)))?
                .0);
        }
        let expected = (!compound).then_some(ExpectedSchema::Value(target));
        Ok(self.expression_with_expected(expression, expected)?.0)
    }

    /// The check follows the element conversion. Scalar and matrix storage
    /// have the same obligations regardless of how their extents were found.
    pub(super) fn require_whole_store(
        &mut self,
        value: PendingValue,
        destination: &SchemaBody,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let source = self.schema_draft_of(value)?;
        if !crate::numeric_store::requires_whole(&source.body, destination) {
            return Ok(value);
        }
        if let Some(data) = self.numeric_evidence(value) {
            if !crate::numeric_store::whole(data) {
                return Err(SourceSemanticError {
                    code: "source-semantics/fractional-integer-store",
                    message: "integer storage requires a whole value. Round explicitly first"
                        .to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            if matches!(value, PendingValue::Constant(_)) {
                return Ok(value);
            }
        }
        Ok(self.emit_with_schema_draft(
            "core/require-whole",
            vec![value],
            source,
            syntax,
            "check",
            None,
        ))
    }

    pub(super) fn check_finite_literal(
        &self,
        data: &ValueDataDraft,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        let data = match data {
            ValueDataDraft::Option(OptionDraft {
                value: Some(inner), ..
            }) => inner.as_ref(),
            _ => data,
        };
        let finite = match data {
            ValueDataDraft::F32(n) => n.to_f32().is_finite(),
            ValueDataDraft::F64(n) => n.to_f64().is_finite(),
            ValueDataDraft::Complex32(n) => {
                n.real().to_f32().is_finite() && n.imaginary().to_f32().is_finite()
            }
            ValueDataDraft::Complex64(n) => {
                n.real().to_f64().is_finite() && n.imaginary().to_f64().is_finite()
            }
            _ => true,
        };
        if !finite {
            return Err(SourceSemanticError {
                code: "source-semantics/non-finite-result",
                message: "a non-finite value cannot be stored".to_string(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        Ok(())
    }

    pub(super) fn numeric_evidence(&self, source: PendingValue) -> Option<&ValueDataDraft> {
        // Constants from the caller still supply the actual operand edges,
        // but cannot establish an unconditional failure in a selected body.
        if self.conditional_inputs.contains(&source) {
            return None;
        }
        match source {
            PendingValue::Constant(mut id) => {
                // An embedded payload is stored by index until the constant
                // pool is finalized. Its empty field is not proof of absence.
                while let Some((inner, dynamic)) = self.constants[id].embedded_constant {
                    if dynamic || inner >= id {
                        return None;
                    }
                    id = inner;
                }
                Some(&self.constants[id].data)
            }
            PendingValue::Node(index) => match &self.nodes.get(index as usize)?.body {
                PendingNodeBody::Operation { facts, .. } => facts.constant.as_deref(),
                _ => None,
            },
            _ => None,
        }
    }

    /// Evidence for a computation that must run on initial activation.
    /// A control block can be skipped or first entered on a later turn.
    fn initial_operand(&self, value: PendingValue) -> Option<&ValueDataDraft> {
        if let Some(c) = self.numeric_evidence(value) {
            return Some(c);
        }
        if self.control_depth != 0 || self.match_depth != 0 || self.comprehension_depth != 0 {
            return None;
        }
        let PendingValue::Node(i) = value else {
            return None;
        };
        let PendingNodeBody::Operation { facts, .. } = &self.nodes.get(i as usize)?.body else {
            return None;
        };
        facts.initial.as_deref()
    }

    pub(super) fn record_initial_read(&mut self, read: PendingValue, state: u32) {
        let initializer = self.states[state as usize].initializer;
        let Some(value) = self.initial_operand(initializer) else {
            return;
        };
        // Large aggregates stay in the existing constant pool. The numeric
        // planner only needs direct scalar operands.
        if !matches!(
            self.schema_draft(initializer).map(|s| &s.body),
            Ok(SchemaBody::SignedInteger(_)
                | SchemaBody::UnsignedInteger(_)
                | SchemaBody::IntegerInterval(_)
                | SchemaBody::Rational64
                | SchemaBody::FloatingPoint(_))
        ) {
            return;
        }
        self.record_initial_result(read, value.clone());
    }

    fn record_initial_result(&mut self, edge: PendingValue, value: ValueDataDraft) {
        if let PendingValue::Node(i) = edge
            && let PendingNodeBody::Operation { facts, .. } = &mut self.nodes[i as usize].body
        {
            facts.initial = Some(Box::new(value));
        }
    }

    // An operator can be intrinsic to the language even when no named
    // functions are exported. After lookup, both paths must agree with
    // the overloads the checker used for this occurrence.
    pub(super) fn verify_checked_declaration(
        &self,
        name: &str,
        declared: &mech_core::FunctionTypeDeclaration,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        let canonical = mech_core::maintained_source_type_declaration(name)
            .map_err(|_| Self::missing_export(name, syntax))?;
        if declared.overloads != canonical.overloads {
            return Err(SourceSemanticError {
                code: "source-semantics/incompatible-catalog-declaration",
                message: format!("incompatible catalog declaration for {name}"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        Ok(())
    }

    pub(super) fn verify_resolved_operator(
        &self,
        name: &str,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        let declared = self
            .source_type_declaration(name)
            .map_err(|_| Self::missing_export(name, syntax))?;
        self.verify_checked_declaration(name, &declared, syntax)?;
        // Scalar and array kernels for a checked binary operator must keep
        // the source operation pure. A catalog can provide an implementation,
        // but cannot silently add an observation or effect to its signature.
        if let Some(catalog) = &self.function_catalog {
            for matrix in [false, true] {
                if let Some(contract) = catalog.source_operation_contract(name, 2, matrix)
                    && contract.interaction != mech_core::ExternalInteraction::Pure
                {
                    return Err(SourceSemanticError {
                        code: "source-semantics/incompatible-operator-contract",
                        message: format!("checked operator {name} must be pure"),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    });
                }
            }
        }
        Ok(())
    }

    /// A checked comparison of equal physical scalar representations needs
    /// no additional promotion. Intervals retain their source evidence.
    pub(super) fn emit_resolved_comparison(
        &mut self,
        operator: CanonicalOperator,
        inputs: [PendingValue; 2],
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (name, result) = operator_name(operator);
        let [a, b] = inputs;
        let physical = |v| {
            let schema = self.schema_draft_of(v)?;
            let cell = match &schema.body {
                SchemaBody::Matrix { element, .. } => element.as_ref(),
                body => body,
            };
            Ok::<_, SourceSemanticError>(match cell {
                SchemaBody::IntegerInterval(interval) => {
                    builtin_schema_for_body(&interval.base_body())
                }
                body => builtin_schema_for_body(body),
            })
        };
        let left = physical(a)?;
        if left.is_none()
            || left != physical(b)?
            || result != Some(BuiltinSchema::Bool)
            || !matches!(
                operator,
                CanonicalOperator::EqualTo
                    | CanonicalOperator::NotEqual
                    | CanonicalOperator::LessThan
                    | CanonicalOperator::LessThanEqual
                    | CanonicalOperator::GreaterThan
                    | CanonicalOperator::GreaterThanEqual
            )
        {
            return Err(internal(
                SourceSemanticAnchor::for_node(syntax),
                format!("inconsistent checked comparison {name}"),
            ));
        }
        self.verify_resolved_operator(name, syntax)?;
        let output =
            self.numeric_output_shape(inputs, builtin_schema_draft(BuiltinSchema::Bool), syntax)?;
        Ok(self.emit_with_schema_draft(name, inputs.to_vec(), output, syntax, "operator", None))
    }

    /// The semantic planner supplied the operation and both converted
    /// operands. Preserve the producer axes, never the receiving annotation.
    /// Catalog and runtime shape checks still apply to the emitted node.
    pub(super) fn emit_resolved_arithmetic(
        &mut self,
        operator: CanonicalOperator,
        inputs: [PendingValue; 2],
        result: &mech_core::type_system::quantity::NumericKind,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let element = result
            .repr
            .builtin()
            .and_then(builtin_schema)
            .ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "invalid numeric result kind".to_owned(),
                )
            })?;
        let name = operator_name(operator).0;
        self.verify_resolved_operator(name, syntax)?;
        let output = self.numeric_output_shape(inputs, builtin_schema_draft(element), syntax)?;
        for input in inputs {
            let schema = self.schema_draft_of(input)?;
            let body = match &schema.body {
                SchemaBody::Matrix { element, .. } => element.as_ref(),
                other => other,
            };
            if representation(body) != Some(element) {
                return Err(internal(
                    SourceSemanticAnchor::for_node(syntax),
                    format!("checked operand of {name} has incompatible storage"),
                ));
            }
        }
        let scalar = !matches!(output.body, SchemaBody::Matrix { .. });
        let edge = self.emit_numeric_operation(
            name,
            inputs.to_vec(),
            output.into(),
            syntax,
            "operator",
            None,
        )?;
        if scalar {
            self.record_result_domain(edge, result);
        }
        Ok(edge)
    }

    pub(super) fn emit_checked_operation(
        &mut self,
        name: &str,
        inputs: Vec<PendingValue>,
        output: impl Into<PendingSchema>,
        syntax: &SyntaxNode,
        role: &'static str,
        detail: Option<String>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let output = output.into();
        if let Some(repr) = integer::repr(&output.body)
            && integer::symbol(name).is_some()
        {
            // A refinement from catalog resolution is already the successful
            // operation domain. Otherwise recover it from the represented
            // inputs, including literal singletons and prior arithmetic.
            let mut physical = output.clone();
            let inferred = match output.body {
                SchemaBody::IntegerInterval(range) => {
                    physical.body = range.base_body();
                    Some(mech_core::type_system::quantity::Bounds::from_interval(
                        range,
                    ))
                }
                _ => None,
            };
            let domains = if inferred.is_none() {
                self.integer_domains(name, &inputs)
            } else {
                None
            };
            let edge = self.emit_numeric_operation(name, inputs, physical, syntax, role, detail)?;
            let bounds = match domains {
                Some(d) => Some(d.resolve(repr, syntax)?),
                _ => inferred,
            };
            if let Some(bounds) = bounds
                && let PendingValue::Node(index) = edge
                && let PendingNodeBody::Operation { facts, .. } =
                    &mut self.nodes[index as usize].body
            {
                facts.range = Some(Box::new(bounds));
            }
            return if matches!(output.body, SchemaBody::IntegerInterval(_)) {
                self.integer_view(edge, &output, syntax)
            } else {
                Ok(edge)
            };
        }
        self.emit_numeric_operation(name, inputs, output, syntax, role, detail)
    }

    pub(super) fn emit_component(
        &mut self,
        op: crate::numeric_storage::Component,
        inputs: Vec<PendingValue>,
        checked: Option<PendingSchema>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        use mech_core::type_system::quantity::{Number, NumericKind, Repr};
        let error = |message| SourceSemanticError {
            code: "source-semantics/component",
            message,
            anchor: SourceSemanticAnchor::for_node(syntax),
        };
        let [input] = inputs.as_slice() else {
            return Err(error("expected one numeric argument".to_string()));
        };
        let known = self
            .numeric_evidence(*input)
            .and_then(|data| crate::numeric_storage::number(data).ok());
        let result = match checked {
            Some(output) => output,
            None => {
                let input_kind = self.schema_draft_of(*input)?;
                let repr = BuiltinScalarKind::from_schema_body(&input_kind.body)
                    .and_then(Repr::from_builtin)
                    .ok_or_else(|| error("expected a numeric argument".to_string()))?;
                let value = op
                    .apply(&Number::unknown(NumericKind::scalar(repr)))
                    .map_err(error)?;
                let scalar = value
                    .kind()
                    .and_then(|k| k.repr.builtin())
                    .and_then(builtin_schema)
                    .ok_or_else(|| error("invalid component result".to_string()))?;
                builtin_schema_draft(scalar).into()
            }
        };
        let fact = known.map(|n| op.apply(&n)).transpose().map_err(error)?;
        let edge =
            self.emit_with_schema_draft(op.operation(), inputs, result, syntax, "call", None);
        if let Some(data) = fact.as_ref().and_then(crate::numeric_storage::data) {
            self.record_numeric_evidence(edge, data);
        }
        Ok(edge)
    }

    // Both catalog expressions and unit-aware calls arrive here after
    // promotion. Only the latter can leave a non-identity scale to apply.
    pub(super) fn emit_complex_operation(
        &mut self,
        name: &str,
        [left, right]: [PendingValue; 2],
        scale: Option<[PendingValue; 2]>,
        output: PendingSchema,
        syntax: &SyntaxNode,
        role: &'static str,
        detail: Option<String>,
    ) -> Result<PendingValue, SourceSemanticError> {
        use mech_core::type_system::quantity::Repr;
        let (op, symbol) = match name {
            "math/add" => ("core/complex-add", "+"),
            "math/sub" => ("core/complex-subtract", "-"),
            "math/mul" => ("core/complex-product", "*"),
            "math/div" => ("core/complex-ratio", "/"),
            _ => {
                return Err(internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "invalid complex arithmetic plan".to_owned(),
                ));
            }
        };
        let [n, d] =
            scale.unwrap_or_else(|| [self.constant(BuiltinSchema::U64, ValueDataDraft::U64(1)); 2]);
        let known = |edge| {
            self.numeric_evidence(edge)
                .and_then(|v| crate::numeric_storage::number(v).ok())
        };
        let error = |message| SourceSemanticError {
            code: "source-semantics/complex-arithmetic",
            message,
            anchor: SourceSemanticAnchor::for_node(syntax),
        };
        let rhs = known(right);
        if symbol == "/" && rhs.as_ref().is_some_and(|v| v.is_zero()) {
            return Err(error("division by zero".to_owned()));
        }
        let fact = if let (
            Some(x),
            Some(y),
            Some(ValueDataDraft::U64(n)),
            Some(ValueDataDraft::U64(d)),
        ) = (
            known(left),
            rhs,
            self.numeric_evidence(n),
            self.numeric_evidence(d),
        ) {
            let repr = match &output.body {
                SchemaBody::Complex(FloatWidth::W32) => Repr::C32,
                SchemaBody::Complex(FloatWidth::W64) => Repr::C64,
                SchemaBody::Tuple(_) => Repr::Cr64,
                _ => return Err(error("invalid complex output".to_owned())),
            };
            let z = x
                .represented_binary(symbol, &y, repr, (*n, *d))
                .map_err(error)?;
            crate::numeric_storage::data(&z)
        } else {
            None
        };
        let exact = matches!(output.body, SchemaBody::Tuple(_));
        let edge =
            self.emit_with_schema_draft(op, vec![left, right, n, d], output, syntax, role, detail);
        if let PendingValue::Node(i) = edge
            && let PendingNodeBody::Operation { facts, .. } = &mut self.nodes[i as usize].body
        {
            facts.complex_rational = exact;
        }
        if let Some(number) = fact {
            self.record_numeric_evidence(edge, number);
        }
        Ok(edge)
    }

    fn record_numeric_evidence(&mut self, value: PendingValue, number: ValueDataDraft) {
        let PendingValue::Node(index) = value else {
            unreachable!()
        };
        let PendingNodeBody::Operation { facts, .. } = &mut self.nodes[index as usize].body else {
            unreachable!()
        };
        facts.constant = Some(Box::new(number));
    }

    /// The operation has already selected its domain. A complete immutable
    /// result can prove a later conversion (or reject it) but must not remove
    /// the graph edge or turn a mutable initializer into a permanent fact.
    fn matrix_evidence(
        &self,
        name: &str,
        output: &SchemaBody,
        inputs: [PendingValue; 2],
        syntax: &SyntaxNode,
    ) -> Result<Option<ValueDataDraft>, SourceSemanticError> {
        let SchemaBody::Matrix {
            element,
            dimensions,
        } = output
        else {
            return Ok(None);
        };
        let Some(result) = numeric_emission::lanes(dimensions) else {
            return Ok(None);
        };
        let Some(n) = result
            .count()
            .filter(|&n| n <= numeric_emission::SPECIALIZATION_BUDGET)
        else {
            return Ok(None);
        };
        let [Some(a), Some(b)] = inputs.map(|v| self.numeric_evidence(v)) else {
            return Ok(None);
        };
        let mut layout = [None; 2];
        for ((shape, edge), value) in layout.iter_mut().zip(inputs).zip([a, b]) {
            if let ValueDataDraft::Matrix(cells) = value {
                let schema = self.schema_draft_of(edge)?;
                let SchemaBody::Matrix { dimensions, .. } = &schema.body else {
                    return Ok(None);
                };
                let Some(src) = numeric_emission::lanes(dimensions) else {
                    return Ok(None);
                };
                if src.count() != Some(cells.len()) || src.broadcast(result) != Some(result) {
                    return Ok(None);
                }
                *shape = Some(src);
            }
        }
        // Select in language order. The canonical snapshot stores rows
        // contiguously, regardless of the resident kernel's physical layout.
        let mut values = vec![ValueDataDraft::Bool(false); n];
        fn lane(
            value: &ValueDataDraft,
            shape: Option<crate::source_semantics::MatrixLanes>,
            result: crate::source_semantics::MatrixLanes,
            i: usize,
        ) -> &ValueDataDraft {
            match (value, shape) {
                (ValueDataDraft::Matrix(cells), Some(src)) => {
                    &cells[src.snapshot_offset(src.offset(result, i))]
                }
                _ => value,
            }
        }
        for i in 0..n {
            let (x, y) = (lane(a, layout[0], result, i), lane(b, layout[1], result, i));
            let scalar = scalar(name, x, y).map_err(|_| SourceSemanticError {
                code: "source-semantics/non-finite-result",
                message: format!("{name} produces a non-finite result at element {}", i + 1),
                anchor: SourceSemanticAnchor::for_node(syntax),
            })?;
            let value = match scalar {
                Some(value) => value,
                None => match integer::known_result(name, element, x, y, syntax)? {
                    Some(value) => value,
                    None => return Ok(None),
                },
            };
            values[result.snapshot_offset(i)] = value;
        }
        Ok(Some(ValueDataDraft::Matrix(values.into_boxed_slice())))
    }

    /// Only erase a compiler-inserted finite check if every use stays in the
    /// same IEEE expression. Named outputs, stores, user checks, conversions
    /// and other operations are checked boundaries, including on shared edges.
    pub(super) fn ieee_guards(
        &self,
        nodes: &[PendingNode],
        start: usize,
        boundaries: impl IntoIterator<Item = PendingValue>,
    ) -> BTreeMap<u32, u32> {
        let mut replacements = BTreeMap::new();
        if !self.ieee_intermediates {
            return replacements;
        }
        let mut internal = vec![false; nodes.len()];
        let mut checked = vec![false; nodes.len()];
        let mark = |used: &mut [bool], value: PendingValue| {
            if let PendingValue::Node(index) = value
                && let Some(local) = (index as usize).checked_sub(start)
                && let Some(slot) = used.get_mut(local)
            {
                *slot = true;
            }
        };
        for node in nodes {
            let ieee = matches!(&node.body, PendingNodeBody::Operation { facts, .. }
                if facts.float_edge == FloatEdge::Ieee);
            let used = if ieee { &mut internal } else { &mut checked };
            for input in &node.inputs {
                mark(used, *input);
            }
        }
        for value in boundaries {
            mark(&mut checked, value);
        }
        for (index, node) in nodes.iter().enumerate() {
            if internal[index]
                && !checked[index]
                && node.state.is_none()
                && let PendingNodeBody::Operation { facts, .. } = &node.body
                && facts.float_edge == FloatEdge::ImplicitGuard
                && let [PendingValue::Node(source)] = node.inputs.as_slice()
                && (*source as usize) >= start
            {
                replacements.insert((start + index) as u32, *source);
            }
        }
        replacements
    }

    pub(super) fn lower_ieee_intermediates(&mut self) {
        let boundaries = self
            .outputs
            .iter()
            .map(|o| o.source)
            .chain(self.constraints.iter().map(|c| c.value))
            .chain(
                self.states
                    .iter()
                    .flat_map(|s| [s.initializer, PendingValue::Node(s.producer_node)]),
            );
        let guards = self.ieee_guards(&self.nodes, 0, boundaries);
        if !guards.is_empty() {
            self.replace_pending_nodes(
                guards
                    .into_iter()
                    .map(|(check, source)| (check, Some(PendingValue::Node(source))))
                    .collect(),
            );
        }
    }

    /// A lexical block has its own numbering and an explicit checked yield.
    /// Captured slots precede the block and must retain their outer identity.
    pub(super) fn lower_ieee_block(
        &self,
        start: usize,
        nodes: &mut Vec<PendingNode>,
        result: &mut PendingValue,
    ) {
        let guards = self.ieee_guards(nodes, start, [*result]);
        if guards.is_empty() {
            return;
        }
        let mut remap = Vec::with_capacity(nodes.len());
        let mut next = start as u32;
        for index in start..start + nodes.len() {
            if let Some(source) = guards.get(&(index as u32)) {
                remap.push(remap[*source as usize - start]);
            } else {
                remap.push(next);
                next += 1;
            }
        }
        let rewrite = |value: &mut PendingValue| {
            if let PendingValue::Node(index) = value
                && let Some(local) = (*index as usize).checked_sub(start)
            {
                *index = remap[local];
            }
        };
        let mut index = start as u32;
        nodes.retain_mut(|node| {
            let keep = !guards.contains_key(&index);
            index += 1;
            if keep {
                node.inputs.iter_mut().for_each(rewrite);
            }
            keep
        });
        rewrite(result);
    }

    fn proven_finite_input(&self, edge: PendingValue, lane: &SchemaBody) -> bool {
        let Ok(schema) = self.schema_draft_of(edge) else {
            return false;
        };
        let actual = match &schema.body {
            SchemaBody::Matrix { element, .. } => element.as_ref(),
            body => body,
        };
        if lane != actual {
            return false;
        }
        if self.numeric_evidence(edge).is_some() {
            return true;
        }
        let PendingValue::Node(index) = edge else {
            return false;
        };
        let Some(node) = self.nodes.get(index as usize) else {
            return false;
        };
        let PendingNodeBody::Operation { operation, .. } = &node.body else {
            return false;
        };
        match operation.canonical_name().as_str() {
            "core/require-finite" => true,
            HORIZONTAL_CONCAT | VERTICAL_CONCAT | "range/inclusive" | "range/exclusive" => node
                .inputs
                .iter()
                .all(|v| self.numeric_evidence(*v).is_some()),
            _ => false,
        }
    }

    fn emit_numeric_operation(
        &mut self,
        name: &str,
        inputs: Vec<PendingValue>,
        output: PendingSchema,
        syntax: &SyntaxNode,
        role: &'static str,
        detail: Option<String>,
    ) -> Result<PendingValue, SourceSemanticError> {
        // These identities belong to the sealed graph. Never let a source
        // call opt into a different contract by naming an internal primitive.
        if matches!(
            name,
            "core/ieee-add" | "core/ieee-sub" | "core/ieee-mul" | "core/ieee-div"
        ) {
            return Err(SourceSemanticError {
                code: "source-semantics/internal-operation",
                message: "IEEE primitives are private compiler operations".to_string(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        if self.ieee_intermediates {
            let ieee = match (name, inputs.len()) {
                ("math/add", 2) => Some("core/ieee-add"),
                ("math/sub", 2) => Some("core/ieee-sub"),
                ("math/mul", 2) => Some("core/ieee-mul"),
                ("math/div", 2) => Some("core/ieee-div"),
                ("math/exp" | "math/sqrt" | "math/neg", 1) => Some(name),
                _ => None,
            };
            let binary64 = |body: &SchemaBody| {
                let scalar = match body {
                    SchemaBody::Matrix {
                        element,
                        dimensions,
                    } if dimensions.len() == 2 => element.as_ref(),
                    other => other,
                };
                matches!(scalar, SchemaBody::FloatingPoint(FloatWidth::W64))
            };
            if let Some(ieee) = ieee
                && binary64(&output.body)
                && inputs
                    .iter()
                    .all(|edge| self.schema_draft_of(*edge).is_ok_and(|s| binary64(&s.body)))
            {
                // Even a constant exceptional intermediate stays a live
                // operation. A stored artifact constant must remain finite.
                let value = self.emit_with_schema_draft(ieee, inputs, output, syntax, role, detail);
                let guard = self.require_finite(value, syntax)?;
                for (edge, kind) in [(value, FloatEdge::Ieee), (guard, FloatEdge::ImplicitGuard)] {
                    if let PendingValue::Node(index) = edge
                        && let PendingNodeBody::Operation { facts, .. } =
                            &mut self.nodes[index as usize].body
                    {
                        facts.float_edge = kind;
                    }
                }
                return Ok(guard);
            }
        }
        let operation = name.rsplit_once('/').map(|(_, op)| op);
        let arithmetic = matches!(
            name,
            "math/add" | "math/sub" | "math/mul" | "math/div" | "math/mod" | "math/pow"
        );
        if matches!(output.body, SchemaBody::Complex(_))
            && matches!(name, "math/add" | "math/sub" | "math/mul" | "math/div")
            && let [left, right] = inputs.as_slice()
        {
            return self.emit_complex_operation(
                name,
                [*left, *right],
                None,
                output,
                syntax,
                role,
                detail,
            );
        }
        let selected = name.starts_with("core/assign/")
            && matches!(
                operation,
                Some("add" | "sub" | "mul" | "div" | "mod" | "pow")
            );
        if (arithmetic || selected)
            && matches!(operation, Some("div" | "mod"))
            && let Some(divisor) = inputs.get(1).and_then(|p| self.numeric_evidence(*p))
        {
            let zero = match divisor {
                ValueDataDraft::F32(x) => x.to_f32() == 0.0,
                ValueDataDraft::F64(x) => x.to_f64() == 0.0,
                ValueDataDraft::Rational64 { numerator: 0, .. } => true,
                ValueDataDraft::U8(0)
                | ValueDataDraft::U16(0)
                | ValueDataDraft::U32(0)
                | ValueDataDraft::U64(0)
                | ValueDataDraft::U128(0)
                | ValueDataDraft::I8(0)
                | ValueDataDraft::I16(0)
                | ValueDataDraft::I32(0)
                | ValueDataDraft::I64(0)
                | ValueDataDraft::I128(0) => true,
                _ => false,
            };
            if zero {
                return Err(SourceSemanticError {
                    code: "source-semantics/zero-divisor",
                    message: format!("{name} requires a nonzero divisor"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        }
        // A catalog name is not evidence of finiteness. Every call or
        // operator producing floating storage needs a checked edge unless
        // all results were proved finite at the operation's precision.
        let error = || SourceSemanticError {
            code: "source-semantics/non-finite-result",
            message: format!("{name} produces a non-finite result"),
            anchor: SourceSemanticAnchor::for_node(syntax),
        };
        if name == "math/sqrt"
            && let [input] = inputs.as_slice()
            && let Some(input) = self.numeric_evidence(*input)
        {
            let cells = match input {
                ValueDataDraft::Matrix(cells) => cells.as_ref(),
                cell => core::slice::from_ref(cell),
            };
            if cells.iter().any(|cell| match cell {
                ValueDataDraft::F64(value) => value.to_f64() < 0.0,
                ValueDataDraft::F32(value) => value.to_f32() < 0.0,
                _ => false,
            }) {
                return Err(error());
            }
        }
        if name == "matrix/dot"
            && let [PendingValue::Constant(a), PendingValue::Constant(b)] = inputs.as_slice()
            && let (ValueDataDraft::Matrix(xs), ValueDataDraft::Matrix(ys)) =
                (&self.constants[*a].data, &self.constants[*b].data)
            && xs.len() == ys.len()
        {
            // Match resident reduction order, including the rounding of
            // each f32 multiply and add. Keep the checked graph edge too.
            let mut sum = None;
            for (x, y) in xs.iter().zip(ys.iter()) {
                let Some(product) = scalar("math/mul", x, y).map_err(|_| error())? else {
                    break;
                };
                sum = match sum {
                    Some(previous) => {
                        scalar("math/add", &previous, &product).map_err(|_| error())?
                    }
                    None => Some(product),
                };
            }
        }
        if arithmetic
            && let [left, right] = inputs.as_slice()
            && let (Some(x), Some(y)) = (self.initial_operand(*left), self.initial_operand(*right))
        {
            let constant =
                self.numeric_evidence(*left).is_some() && self.numeric_evidence(*right).is_some();
            let number = scalar(name, x, y).map_err(|_| error())?;
            let number = match number {
                Some(number) => Some(number),
                None => integer::known_result(name, &output.body, x, y, syntax)?,
            };
            if let Some(number) = number {
                // Keep the actual operation in the plan. In particular, an
                // initializer still spends its step even if its result is known.
                let value = self.emit_with_schema_draft(name, inputs, output, syntax, role, detail);
                if constant {
                    self.record_numeric_evidence(value, number);
                    return Ok(value);
                }
                let checked = self.require_finite(value, syntax)?;
                self.record_initial_result(checked, number);
                return Ok(checked);
            }
        }
        if arithmetic
            && let [left, right] = inputs.as_slice()
            && let Some(data) = self.matrix_evidence(name, &output.body, [*left, *right], syntax)?
        {
            let value = self.emit_with_schema_draft(name, inputs, output, syntax, role, detail);
            self.record_numeric_evidence(value, data);
            return Ok(value);
        }
        // Transposition and same-lane concatenation only move elements.
        // Reuse a producer's finite result check, including a checked
        // range or a matrix assembled from validated literals. A raw host
        // input or a change in the lane representation still needs a check.
        let copies_finite = matches!((name, syntax.kind(), &output.body),
            (TRANSPOSE_OPERATOR, SyntaxKind::Factor, SchemaBody::Matrix { element, .. })
            | (HORIZONTAL_CONCAT | VERTICAL_CONCAT, SyntaxKind::Matrix | SyntaxKind::ArrayPattern, SchemaBody::Matrix { element, .. })
                if matches!(element.as_ref(), SchemaBody::FloatingPoint(_))
                    && !inputs.is_empty()
                    && inputs.iter().all(|edge| self.proven_finite_input(*edge, element)));
        let mut needs_guard = !copies_finite;
        if arithmetic
            && let [PendingValue::Constant(a), PendingValue::Constant(b)] = inputs.as_slice()
            && inputs
                .iter()
                .all(|edge| self.numeric_evidence(*edge).is_some())
        {
            let (a, b) = (&self.constants[*a], &self.constants[*b]);
            // Preserve the operation's own rounding point for the next
            // constant expression. A receiver can have a different precision.
            let evaluate =
                |l: &ValueDataDraft, r: &ValueDataDraft| scalar(name, l, r).map_err(|_| error());
            // An equal-shape elementwise operation can stay a single dense
            // kernel. Unknown shapes or representations require a live edge.
            use ValueDataDraft::{F32, F64, Matrix};
            let pairs = match (&a.data, &b.data) {
                (Matrix(xs), Matrix(ys)) if a.schema == b.schema && xs.len() == ys.len() => {
                    Some((xs.as_ref(), ys.as_ref()))
                }
                (Matrix(xs), y @ (F32(_) | F64(_))) => {
                    Some((xs.as_ref(), core::slice::from_ref(y)))
                }
                (x @ (F32(_) | F64(_)), Matrix(ys)) => {
                    Some((core::slice::from_ref(x), ys.as_ref()))
                }
                _ => None,
            };
            if let Some((xs, ys)) = pairs {
                needs_guard = false;
                for (l, r) in xs
                    .iter()
                    .cycle()
                    .zip(ys.iter().cycle())
                    .take(xs.len().max(ys.len()))
                {
                    if evaluate(l, r)?.is_none() {
                        needs_guard = true;
                        break;
                    }
                }
            }
        }
        let value = self.emit_with_schema_draft(name, inputs, output, syntax, role, detail);
        if needs_guard {
            self.require_finite(value, syntax)
        } else {
            Ok(value)
        }
    }
}

// None means that there is no static proof for this representation.
fn scalar(
    name: &str,
    left: &ValueDataDraft,
    right: &ValueDataDraft,
) -> Result<Option<ValueDataDraft>, ()> {
    use ValueDataDraft::{F32, F64};
    macro_rules! apply {
        ($a:expr, $b:expr, $variant:ident, $bits:expr) => {{
            let (a, b) = ($a, $b);
            let result = match name {
                "math/add" => a + b,
                "math/sub" => a - b,
                "math/mul" => a * b,
                "math/div" => a / b,
                "math/mod" => a % b,
                "math/pow" => a.powf(b),
                _ => return Ok(None),
            };
            if !result.is_finite() {
                return Err(());
            }
            Ok(Some($variant($bits(result))))
        }};
    }
    match (left, right) {
        (F32(x), F32(y)) => apply!(x.to_f32(), y.to_f32(), F32, F32Bits::from_f32),
        (F64(x), F64(y)) => apply!(x.to_f64(), y.to_f64(), F64, F64Bits::from_f64),
        _ => Ok(None),
    }
}
