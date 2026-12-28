//! A checked operation keeps its finite-domain obligation even when a call,
//! a compound store or a selected read-modify-write bypasses operator syntax.
use super::*;
#[cfg(feature = "semantic-compiler")]
#[path = "integer_boundaries.rs"]
mod integer;

#[cfg(feature = "semantic-compiler")]
// Hash declaration identities in canonical order with length-delimited names
// and the reduced exact scale. Equivalent aliases have identical keys.
pub(super) fn unit_key(kind: &mech_core::type_system::quantity::NumericKind) -> [u8; 32] {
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

#[derive(Default)]
pub(super) struct ScalarFacts {
    pub(super) constant: Option<Box<ValueDataDraft>>,
    // A known initial value can diagnose a bad activation. It must never
    // contribute to a range, remove a live check or fold a future value.
    initial: Option<Box<ValueDataDraft>>,
    #[cfg(feature = "semantic-compiler")]
    pub(super) range: Option<Box<mech_core::type_system::quantity::Bounds>>,
    #[cfg(feature = "semantic-compiler")]
    pub(super) proven_view: bool,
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

#[cfg(feature = "semantic-compiler")]
fn literal_source(node: &SyntaxNode) -> Option<String> {
    let (number, negative) = open_literal(node)?;
    let source = canonical_number_source(&number).ok()?;
    Some(if negative {
        format!("-{source}")
    } else {
        source
    })
}

/// A peer contributes just its base representation, never a refinement or shape.
pub(super) fn representation(body: &SchemaBody) -> Option<BuiltinSchema> {
    match body {
        SchemaBody::Matrix { element, .. } => representation(element),
        SchemaBody::IntegerInterval(interval) => representation(&interval.base_body()),
        _ => builtin_schema_for_body(body).filter(|b| builtin_kind(*b).is_some_and(is_numeric)),
    }
}

impl SemanticBuilder {
    /// Open literals can inherit an expected base representation together.
    /// Use the same fallback as the checked scalar planner if it cannot
    /// represent both operands. A refinement applies only to the result.
    #[cfg(feature = "semantic-compiler")]
    pub(super) fn open_operands(
        &mut self,
        left: &SyntaxNode,
        right: &SyntaxNode,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Option<(PendingValue, PendingValue)> {
        use mech_core::type_system::quantity::{Number, Repr};
        let hint = literal_numeric_context(expected)
            .and_then(builtin_kind)
            .and_then(Repr::from_builtin);
        let a = Number::literal(&literal_source(left)?, None).ok()?;
        let b = Number::literal(&literal_source(right)?, None).ok()?;
        let (a, b) = a.scalar_literals(&b, hint).ok()?;
        let pack = |n: &Number| {
            let schema = builtin_schema(n.kind()?.repr.builtin()?)?;
            Some((schema, crate::numeric_storage::data(n)?))
        };
        let ((a, x), (b, y)) = (pack(&a)?, pack(&b)?);
        Some((self.constant(a, x), self.constant(b, y)))
    }

    pub(super) fn assignment_rhs(
        &mut self,
        expression: &ExpressionSyntax,
        expected: &SchemaDraft,
        compound: bool,
    ) -> Result<PendingValue, SourceSemanticError> {
        let peer = ((compound || matches!(expected.body, SchemaBody::Matrix { .. }))
            && open_number(expression.syntax()))
        .then(|| representation(&expected.body))
        .flatten()
        .map(builtin_schema_draft);
        let target = if !compound && peer.is_none() {
            Some(expected)
        } else {
            peer.as_ref()
        };
        Ok(self
            .expression_with_expected(expression, target.map(ExpectedSchema::Value))?
            .0)
    }

    pub(super) fn numeric_peer(
        &self,
        value: PendingValue,
    ) -> Result<Option<SchemaDraft>, SourceSemanticError> {
        Ok(representation(&self.schema_draft_of(value)?.body).map(builtin_schema_draft))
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
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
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

    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    pub(super) fn verify_resolved_operator(
        &self,
        name: &str,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        let declared = self
            .source_type_declaration(name)
            .map_err(|_| Self::missing_export(name, syntax))?;
        self.verify_checked_declaration(name, &declared, syntax)
    }

    /// A checked comparison of equal physical scalar representations needs
    /// no additional promotion. Intervals retain their source evidence.
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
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
            Ok::<_, SourceSemanticError>(match &schema.body {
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
        Ok(self.emit(
            name,
            inputs.to_vec(),
            BuiltinSchema::Bool,
            syntax,
            "operator",
            None,
        ))
    }

    /// The semantic planner supplied the operation and both converted
    /// operands. Preserve the producer axes, never the receiving annotation.
    /// Catalog and runtime shape checks still apply to the emitted node.
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    pub(super) fn emit_resolved_arithmetic(
        &mut self,
        operator: CanonicalOperator,
        inputs: [PendingValue; 2],
        element: BuiltinSchema,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let name = operator_name(operator).0;
        self.verify_resolved_operator(name, syntax)?;
        let mut output = builtin_schema_draft(element);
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
            if matches!(schema.body, SchemaBody::Matrix { .. })
                && !matches!(output.body, SchemaBody::Matrix { .. })
            {
                let physical = output.body;
                output = schema.as_ref().clone();
                if let SchemaBody::Matrix { element, .. } = &mut output.body {
                    **element = physical;
                }
            }
        }
        // Bounds on a checked operation are already resolved in its plan.
        self.emit_numeric_operation(
            name,
            inputs.to_vec(),
            output.into(),
            syntax,
            "operator",
            None,
        )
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
        #[cfg(feature = "semantic-compiler")]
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

    #[cfg(feature = "semantic-compiler")]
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
    #[cfg(feature = "semantic-compiler")]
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
        let edge =
            self.emit_with_schema_draft(op, vec![left, right, n, d], output, syntax, role, detail);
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

    fn emit_numeric_operation(
        &mut self,
        name: &str,
        inputs: Vec<PendingValue>,
        output: PendingSchema,
        syntax: &SyntaxNode,
        role: &'static str,
        detail: Option<String>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let operation = name.rsplit_once('/').map(|(_, op)| op);
        let arithmetic = matches!(
            name,
            "math/add" | "math/sub" | "math/mul" | "math/div" | "math/mod" | "math/pow"
        );
        #[cfg(feature = "semantic-compiler")]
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
            #[cfg(feature = "semantic-compiler")]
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
        let mut needs_guard = true;
        if arithmetic
            && let [PendingValue::Constant(a), PendingValue::Constant(b)] = inputs.as_slice()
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
                #[cfg(not(feature = "no_std"))]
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
