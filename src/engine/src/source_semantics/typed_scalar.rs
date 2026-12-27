//! Scalar specialization in the retained graph. A literal has no storage
//! until its receiving boundary is known. A stored value always has an edge,
//! even if its initializer is a constant.
use super::*;
use crate::draft16::{Number, Unit};

type Result<T> = std::result::Result<T, SourceSemanticError>;
pub(super) type Locals<'a> = BTreeMap<&'a str, Scalar>;

#[derive(Clone)]
pub(super) struct Scalar {
    pub(super) number: Number,
    edge: Option<PendingValue>,
}

impl Scalar {
    pub(super) fn stored(edge: PendingValue, kind: &NumericKind) -> Self {
        Self {
            number: Number::unknown(kind.clone()),
            edge: Some(edge),
        }
    }

    pub(super) fn edge(&self) -> PendingValue {
        self.edge.expect("converted scalar has an artifact edge")
    }
}

pub(super) struct Scalars<'g> {
    pub(super) builder: &'g mut SemanticBuilder,
    pub(super) program: &'g Program,
    pub(super) syntax: &'g SyntaxNode,
    pub(super) remaining: &'g mut usize,
}

impl Scalars<'_> {
    pub(super) fn error(&self, reason: impl Into<String>) -> SourceSemanticError {
        SourceSemanticError {
            code: "source-semantics/unsupported-checked-call",
            message: reason.into(),
            anchor: SourceSemanticAnchor::for_node(self.syntax),
        }
    }

    pub(super) fn numeric<'a>(&self, kind: &'a Kind) -> Result<&'a NumericKind> {
        match kind {
            Kind::Numeric(k) if !k.repr.is_complex() => Ok(k),
            _ => Err(self.error("expected a real scalar kind")),
        }
    }

    fn schema(&self, repr: Repr) -> Result<BuiltinSchema> {
        repr.builtin()
            .and_then(builtin_schema)
            .ok_or_else(|| self.error("unsupported scalar representation"))
    }

    fn constant(&mut self, n: &Number) -> Result<PendingValue> {
        let k = n
            .kind()
            .ok_or_else(|| self.error("undetermined literal representation"))?;
        let schema = self.schema(k.repr)?;
        let invalid = || self.error("magnitude outside the scalar representation");
        let data = match k.repr {
            Repr::F64 => ValueDataDraft::F64(F64Bits::from_f64(n.as_f64().ok_or_else(invalid)?)),
            Repr::F32 => {
                ValueDataDraft::F32(F32Bits::from_f32(n.as_f64().ok_or_else(invalid)? as f32))
            }
            Repr::R64 => {
                let q = n.as_rational().ok_or_else(invalid)?;
                ValueDataDraft::Rational64 {
                    numerator: i64::try_from(q.numer()).map_err(|_| invalid())?,
                    denominator: u64::try_from(q.denom()).map_err(|_| invalid())?,
                }
            }
            _ => scalar_data(schema, &n.as_integer().ok_or_else(invalid)?.to_string())
                .ok_or_else(invalid)?,
        };
        Ok(self.builder.constant(schema, data))
    }

    fn scale(&mut self, from: &Unit, to: &Unit) -> Result<[PendingValue; 2]> {
        let scale = from.scale() / to.scale();
        let port = |i| {
            u64::try_from(i).map_err(|_| self.error("unit scale exceeds the portable u64 ratio"))
        };
        let (n, d) = (port(scale.numer())?, port(scale.denom())?);
        Ok([n, d].map(|x| {
            self.builder
                .constant(BuiltinSchema::U64, ValueDataDraft::U64(x))
        }))
    }

    pub(super) fn convert(
        &mut self,
        value: Scalar,
        target: &NumericKind,
        site: Destination,
    ) -> Result<Scalar> {
        let converted = value
            .number
            .convert(target, site)
            .map_err(|e| self.error(e))?;
        let Some(mut edge) = value.edge else {
            let edge = self.constant(&converted)?;
            return Ok(Scalar::stored(edge, target));
        };
        let src = value
            .number
            .kind()
            .ok_or_else(|| self.error("untyped scalar edge"))?;
        if target.interval.is_some()
            && src.interval != target.interval
            && !target
                .bounds()
                .zip(src.bounds())
                .is_some_and(|(t, s)| t.lo <= s.lo && t.hi >= s.hi && src.unit == target.unit)
        {
            return Err(self.error("a live scalar refinement requires a checked conversion"));
        }
        if src.unit != target.unit {
            let [n, d] = self.scale(&src.unit, &target.unit)?;
            edge = match (src.repr, target.repr) {
                (Repr::F64, Repr::F64) => self.builder.emit(
                    "core/rescale-f64",
                    vec![edge, n, d],
                    BuiltinSchema::F64,
                    self.syntax,
                    "conversion",
                    None,
                ),
                (Repr::R64, Repr::R64) => {
                    let one = self
                        .builder
                        .constant(BuiltinSchema::U64, ValueDataDraft::U64(1));
                    self.builder.emit(
                        "core/quantity-ratio",
                        vec![edge, one, n, d],
                        BuiltinSchema::R64,
                        self.syntax,
                        "conversion",
                        None,
                    )
                }
                _ => return Err(self.error("unsupported live quantity conversion")),
            };
        } else if src.repr != target.repr {
            let schema = self.schema(target.repr)?;
            edge = self.builder.emit(
                "convert/kind",
                vec![edge],
                schema,
                self.syntax,
                "implicit-conversion",
                Some(format!("target={}", target.repr.name())),
            );
            edge = self.builder.require_finite(edge, self.syntax)?;
        }
        Ok(Scalar::stored(edge, target))
    }

    pub(super) fn binary(
        &mut self,
        left: Scalar,
        op: &str,
        right: Scalar,
        expected: Option<&NumericKind>,
    ) -> Result<Scalar> {
        let operator = match op {
            "+" => CanonicalOperator::Add,
            "-" => CanonicalOperator::Subtract,
            "*" => CanonicalOperator::Multiply,
            "/" => CanonicalOperator::Divide,
            _ => return Err(self.error(format!("unsupported scalar operator {op}"))),
        };
        // Ask the semantic arithmetic planner before choosing the physical
        // operation. In particular the result annotation cannot choose the
        // representation of an already typed operand.
        let result = left
            .number
            .binary(op, &right.number, expected)
            .map_err(|e| self.error(e))?;
        let k = result
            .kind()
            .ok_or_else(|| self.error("unresolved arithmetic result"))?;
        let (x, y) = left
            .number
            .operands(&right.number, expected, op)
            .map_err(|e| self.error(e))?;
        let (a, b) = (x.kind().unwrap(), y.kind().unwrap());
        let make_operand =
            |this: &mut Self, input: Scalar, resolved: &Number| -> Result<PendingValue> {
                let kind = resolved.kind().unwrap();
                let Some(_) = input.edge else {
                    // The semantic planner has already resolved zero and any
                    // mixed-scale open literal directly in its arithmetic unit.
                    if matches!(op, "+" | "-") && kind.unit != k.unit {
                        let n = resolved
                            .convert(k, Destination::Operand)
                            .map_err(|e| this.error(e))?;
                        return this.constant(&n);
                    }
                    return this.constant(resolved);
                };
                if matches!(op, "+" | "-") && kind.unit != k.unit {
                    return Ok(this.convert(input, k, Destination::Operand)?.edge());
                }
                Ok(input.edge())
            };
        let l = make_operand(self, left, &x)?;
        let r = make_operand(self, right, &y)?;
        if op == "/" && k.repr == Repr::R64 {
            let unit = a.unit.quotient(&b.unit).map_err(|e| self.error(e))?;
            let [n, d] = self.scale(&unit, &k.unit)?;
            let edge = self.builder.emit(
                "core/quantity-ratio",
                vec![l, r, n, d],
                BuiltinSchema::R64,
                self.syntax,
                "operator",
                None,
            );
            return Ok(Scalar::stored(edge, k));
        }
        if matches!(op, "*" | "/") && k.unit.is_scalar() {
            let product = if op == "*" {
                a.unit.product(&b.unit)
            } else {
                a.unit.quotient(&b.unit)
            };
            if !product.map_err(|e| self.error(e))?.is_scalar() {
                return Err(self.error("a residual unit scale requires a fused numeric conversion"));
            }
        }
        let edge = self.builder.emit_operator(operator, l, r, self.syntax)?;
        if self.builder.schema_of(edge)? != Some(self.schema(k.repr)?) {
            return Err(self.error("catalog and quantity result representations disagree"));
        }
        let edge = self.builder.require_finite(edge, self.syntax)?;
        Ok(Scalar::stored(edge, k))
    }

    pub(super) fn expression(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        expected: Option<&NumericKind>,
        site: Destination,
        depth: usize,
    ) -> Result<Scalar> {
        *self.remaining = self
            .remaining
            .checked_sub(1)
            .ok_or_else(|| self.error("excessive scalar specialization"))?;
        match expr {
            Expr::Number(n, suffix) => {
                let number = if let Some(k) = suffix {
                    n.convert(self.numeric(k)?, Destination::Initializer)
                        .map_err(|e| self.error(e))?
                } else {
                    (**n).clone()
                };
                Ok(Scalar { number, edge: None })
            }
            Expr::Negate(inner) if matches!(inner.as_ref(), Expr::Number(..)) => {
                let mut v = self.expression(module, locals, inner, expected, site, depth)?;
                v.number = v.number.negate().map_err(|e| self.error(e))?;
                Ok(v)
            }
            Expr::Name(name) => locals
                .get(name.as_str())
                .cloned()
                .ok_or_else(|| self.error(format!("unknown scalar {name}"))),
            Expr::Binary(x, op, y) => {
                let a = self.expression(module, locals, x, None, Destination::Operand, depth)?;
                let b = self.expression(module, locals, y, None, Destination::Operand, depth)?;
                let hint = expected.map(|k| {
                    if site.arithmetic_unit() {
                        k.clone()
                    } else {
                        NumericKind::scalar(k.repr)
                    }
                });
                self.binary(a, op, b, hint.as_ref())
            }
            Expr::Call(name, args) if depth < 32 => {
                let origin = module
                    .callable_origin(name)
                    .ok_or_else(|| self.error(format!("unresolved function {name}")))?;
                let mut values = Vec::new();
                for arg in args {
                    values.push(self.expression(
                        module,
                        locals,
                        arg,
                        None,
                        Destination::Argument,
                        depth,
                    )?);
                }
                self.call(origin, values, depth + 1)
            }
            _ => Err(self.error("unsupported scalar expression or recursive call")),
        }
    }

    pub(super) fn call(&mut self, origin: &str, args: Vec<Scalar>, depth: usize) -> Result<Scalar> {
        let (home, key) = origin
            .rsplit_once('/')
            .ok_or_else(|| self.error("missing function origin"))?;
        let module = self
            .program
            .module(home)
            .ok_or_else(|| self.error("unlinked function module"))?;
        let f = module
            .implementation(key)
            .ok_or_else(|| self.error("missing function implementation"))?;
        let Body::Block(body) = &f.body else {
            return Err(self.error("conditional scalar function"));
        };
        // A generic unit witness comes from the original argument. Keep the
        // magnitude open until conversion to the specialized parameter.
        let mut actual = Vec::new();
        for arg in &args {
            actual.push(Kind::Numeric(
                arg.number.resolved_kind(None).map_err(|e| self.error(e))?,
            ));
        }
        let signature = f
            .signature
            .specialize(&actual, &BTreeMap::new())
            .map_err(|e| self.error(e))?;
        let mut locals = Locals::new();
        for (param, arg) in signature.inputs.iter().zip(args) {
            if param.consume {
                return Err(self.error("consuming scalar parameter"));
            }
            let key = param
                .name
                .as_deref()
                .ok_or_else(|| self.error("unnamed scalar input"))?;
            let value = self.convert(arg, self.numeric(&param.kind)?, Destination::Argument)?;
            locals.insert(key, value);
        }
        let result = self.numeric(&signature.result)?;
        let mut last = None;
        for stmt in body {
            let (expr, binding, annotation) = match &stmt.form {
                Form::Evaluate(expr) => (expr, None, None),
                Form::Define {
                    name,
                    mutable: false,
                    value,
                    annotation,
                } => (value, Some(name.as_str()), annotation.as_deref()),
                _ => {
                    return Err(self.error("scalar specialization requires a pure expression body"));
                }
            };
            let returns = binding == f.output.as_deref();
            let site = if returns {
                Destination::Return
            } else {
                Destination::Initializer
            };
            let dest = if returns {
                Some(result)
            } else {
                annotation.map(|k| self.numeric(k)).transpose()?
            };
            let raw = self.expression(module, &locals, expr, dest, site, depth)?;
            let value = if let Some(k) = dest {
                self.convert(raw, k, site)?
            } else {
                let resolved = raw.number.resolve(None).map_err(|e| self.error(e))?;
                self.convert(raw, resolved.kind().unwrap(), site)?
            };
            if let Some(name) = binding {
                locals.insert(name, value.clone());
            }
            last = Some(value);
        }
        if let Some(name) = &f.output {
            locals.remove(name.as_str())
        } else {
            last
        }
        .ok_or_else(|| self.error("missing scalar return"))
    }
}
