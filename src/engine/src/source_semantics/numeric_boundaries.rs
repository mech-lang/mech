//! A checked operation keeps its finite-domain obligation even when a call,
//! a compound store or a selected read-modify-write bypasses operator syntax.
use super::*;

impl SemanticBuilder {
    /// Used by catalog conversions and linked quantity stores alike. Explicit
    /// rounding operators and index selection own their separate semantics.
    pub(super) fn require_whole_store(
        &mut self,
        value: PendingValue,
        target: BuiltinSchema,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if !matches!(
            schema_body(target),
            SchemaBody::UnsignedInteger(_) | SchemaBody::SignedInteger(_)
        ) {
            return Ok(value);
        }
        let Some(source @ (BuiltinSchema::R64 | BuiltinSchema::F32 | BuiltinSchema::F64)) =
            self.schema_of(value)?
        else {
            return Ok(value);
        };
        if let Some(data) = self.numeric_evidence(value) {
            let whole = match data {
                ValueDataDraft::Rational64 { denominator, .. } => *denominator == 1,
                ValueDataDraft::F32(v) => v.to_f32().fract() == 0.0,
                ValueDataDraft::F64(v) => v.to_f64().fract() == 0.0,
                _ => false,
            };
            if !whole {
                return Err(SourceSemanticError {
                    code: "source-semantics/fractional-integer-store",
                    message: "integer storage requires a whole value. Round explicitly first"
                        .to_string(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            if matches!(value, PendingValue::Constant(_)) {
                return Ok(value);
            }
        }
        Ok(self.emit(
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

    fn numeric_evidence(&self, source: PendingValue) -> Option<&ValueDataDraft> {
        match source {
            PendingValue::Constant(id) => Some(&self.constants[id].data),
            PendingValue::Node(index) => match &self.nodes.get(index as usize)?.body {
                PendingNodeBody::Operation { known_scalar, .. } => known_scalar.as_deref(),
                _ => None,
            },
            _ => None,
        }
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
        let operation = name.rsplit_once('/').map(|(_, op)| op);
        let arithmetic = matches!(
            name,
            "math/add" | "math/sub" | "math/mul" | "math/div" | "math/mod" | "math/pow"
        );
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
        let output = output.into();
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
            && let (Some(x), Some(y)) =
                (self.numeric_evidence(*left), self.numeric_evidence(*right))
            && let Some(number) = scalar(name, x, y).map_err(|_| error())?
        {
            // Keep the actual operation in the plan. In particular, an
            // initializer still spends its step even if its result is known.
            let value = self.emit_with_schema_draft(name, inputs, output, syntax, role, detail);
            let PendingValue::Node(index) = value else {
                unreachable!()
            };
            let PendingNodeBody::Operation { known_scalar, .. } =
                &mut self.nodes[index as usize].body
            else {
                unreachable!()
            };
            *known_scalar = Some(Box::new(number));
            return Ok(value);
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
