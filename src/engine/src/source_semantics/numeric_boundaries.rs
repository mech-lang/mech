//! A checked operation keeps its finite-domain obligation even when a call,
//! a compound store or a selected read-modify-write bypasses operator syntax.
use super::*;

impl SemanticBuilder {
    pub(super) fn check_finite_literal(
        &self,
        data: &ValueDataDraft,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        if !self.draft16 {
            return Ok(());
        }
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
        if self.draft16
            && (arithmetic || selected)
            && matches!(operation, Some("div" | "mod"))
            && let Some(PendingValue::Constant(divisor)) = inputs.get(1)
        {
            let zero = match &self.constants[*divisor].data {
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
        let mut check = self.draft16 && (arithmetic || selected);
        if check
            && arithmetic
            && let [PendingValue::Constant(a), PendingValue::Constant(b)] = inputs.as_slice()
        {
            let (a, b) = (&self.constants[*a], &self.constants[*b]);
            let error = || SourceSemanticError {
                code: "source-semantics/non-finite-result",
                message: format!("{name} produces a non-finite result"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            };
            // Preserve the operation's own rounding point for the next
            // constant expression. A receiver can have a different precision.
            let evaluate =
                |l: &ValueDataDraft, r: &ValueDataDraft| scalar(name, l, r).map_err(|_| error());
            if let Some(value) = evaluate(&a.data, &b.data)? {
                return Ok(self.constant_draft(output, value));
            }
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
                check = false;
                for (l, r) in xs
                    .iter()
                    .cycle()
                    .zip(ys.iter().cycle())
                    .take(xs.len().max(ys.len()))
                {
                    if evaluate(l, r)?.is_none() {
                        check = true;
                        break;
                    }
                }
            }
        }
        let value = self.emit_with_schema_draft(name, inputs, output, syntax, role, detail);
        if check {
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
