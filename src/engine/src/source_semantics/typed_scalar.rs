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
    // A nominal wrapper has the same storage width but remains distinct
    // through specialization. No operation may inspect its numeric payload.
    nominal: Option<Box<Kind>>,
}

impl Scalar {
    pub(super) fn stored(edge: PendingValue, kind: &NumericKind) -> Self {
        Self {
            number: Number::unknown(kind.clone()),
            edge: Some(edge),
            nominal: None,
        }
    }

    pub(super) fn declared(edge: PendingValue, kind: &Kind) -> Option<Self> {
        match kind {
            Kind::Numeric(k) => Some(Self::stored(edge, k)),
            Kind::Nominal { repr, .. } => {
                let Kind::Numeric(k) = repr.as_ref() else {
                    return None;
                };
                let mut scalar = Self::stored(edge, k);
                scalar.nominal = Some(Box::new(kind.clone()));
                Some(scalar)
            }
            _ => None,
        }
    }

    pub(super) fn set_edge(&mut self, edge: PendingValue) {
        self.edge = Some(edge);
    }

    pub(super) fn edge(&self) -> PendingValue {
        self.edge.expect("converted scalar has an artifact edge")
    }
}

pub(super) struct Scalars<'g> {
    pub(super) aggregates: Option<&'g Scope<'g>>,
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

    pub(super) fn schema(&self, repr: Repr) -> Result<BuiltinSchema> {
        repr.builtin()
            .and_then(builtin_schema)
            .ok_or_else(|| self.error("unsupported scalar representation"))
    }

    fn constant(&mut self, n: &Number) -> Result<PendingValue> {
        let k = n
            .kind()
            .ok_or_else(|| self.error("undetermined literal representation"))?;
        let schema = self.schema(k.repr)?;
        let data = numeric_boundaries::magnitude(schema, n)
            .ok_or_else(|| self.error("magnitude outside the scalar representation"))?;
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

    pub(super) fn representation<'k>(&self, kind: &'k Kind) -> Result<&'k NumericKind> {
        match kind {
            Kind::Nominal { repr, .. } => self.numeric(repr),
            _ => self.numeric(kind),
        }
    }

    pub(super) fn convert_kind(
        &mut self,
        module: &Module,
        mut value: Scalar,
        target: &Kind,
        site: Destination,
    ) -> Result<Scalar> {
        if value.nominal.is_some() || matches!(target, Kind::Nominal { .. }) {
            let source = value.nominal.as_deref().unwrap_or(&Kind::Any);
            module
                .nominal_boundary(source, target, site, value.number.is_open())
                .map_err(|e| self.error(e))?;
            if value.nominal.is_some()
                && matches!(target, Kind::Nominal { .. })
                && !target.accepts(source)
            {
                return Err(self.error("nominal identity mismatch"));
            }
            value.nominal = None;
        }
        let mut result = self.convert(value, self.representation(target)?, site)?;
        if matches!(target, Kind::Nominal { .. }) {
            result.nominal = Some(Box::new(target.clone()));
        }
        Ok(result)
    }

    pub(super) fn convert(
        &mut self,
        value: Scalar,
        target: &NumericKind,
        site: Destination,
    ) -> Result<Scalar> {
        if value.nominal.is_some() {
            return Err(self.error("a nominal value requires an explicit representation boundary"));
        }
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
        let checked_bounds = target.interval.is_some()
            && !target
                .bounds()
                .zip(src.bounds())
                .is_some_and(|(t, s)| s.is_subset_of(&t) && src.unit == target.unit);
        if target.repr.is_integer() && (checked_bounds || src.unit != target.unit) {
            if !(src.repr.is_integer() || src.repr == Repr::R64) {
                return Err(self.error("unsupported live floating scale to refined integer"));
            }
            let schema = self.schema(target.repr)?;
            let bounds = target
                .bounds()
                .ok_or_else(|| self.error("missing integer domain"))?;
            let [n, d] = self.scale(&src.unit, &target.unit)?;
            let mut inputs = vec![edge];
            for bound in [bounds.lo, bounds.hi] {
                let value = scalar_data(schema, &bound.to_string())
                    .ok_or_else(|| self.error("invalid integer endpoint"))?;
                inputs.push(self.builder.constant(schema, value));
            }
            inputs.extend([n, d]);
            edge = self.builder.emit(
                "core/quantity-integer",
                inputs,
                schema,
                self.syntax,
                "conversion",
                None,
            );
            return Ok(Scalar::stored(edge, target));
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
                (from, to)
                    if to.is_float()
                        || (to == Repr::R64 && (from.is_integer() || from == Repr::R64)) =>
                {
                    let one = self
                        .builder
                        .constant(BuiltinSchema::U64, ValueDataDraft::U64(1));
                    self.builder.emit(
                        "core/quantity-ratio",
                        vec![edge, one, n, d],
                        self.schema(target.repr)?,
                        self.syntax,
                        "conversion",
                        None,
                    )
                }
                _ => return Err(self.error("unsupported live quantity conversion")),
            };
        } else if src.repr != target.repr {
            let schema = self.schema(target.repr)?;
            edge = self
                .builder
                .require_whole_store(edge, &schema_body(schema), self.syntax)?;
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

    pub(super) fn comparison(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        depth: usize,
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        let Expr::Binary(lhs, op, rhs, site) = expr else {
            return Err(self.error("expected a scalar comparison"));
        };
        let left = self.expression_in(
            module,
            locals,
            lhs,
            None,
            Destination::Operand,
            depth,
            slots,
        )?;
        let right = self.expression_in(
            module,
            locals,
            rhs,
            None,
            Destination::Operand,
            depth,
            slots,
        )?;
        if left.nominal.is_some() || right.nominal.is_some() {
            return Err(self.error("a nominal value cannot be compared as a number"));
        }
        let specialized;
        let comparison = match site.get().and_then(|p| p.operation.as_ref()) {
            Some(CheckedOperation::Comparison(plan)) => plan,
            Some(_) => return Err(self.error("expected a checked comparison")),
            None => {
                specialized = left
                    .number
                    .resolve_comparison(op, &right.number)
                    .map_err(|e| self.error(e))?;
                &specialized
            }
        };
        let (a, b) = (&comparison.left, &comparison.right);
        let x = match left.edge {
            Some(edge) => edge,
            None => self.constant(a)?,
        };
        let y = match right.edge {
            Some(edge) => edge,
            None => self.constant(b)?,
        };
        let [n, d] = self.scale(&a.kind().unwrap().unit, &b.kind().unwrap().unit)?;
        let mask = match op.as_str() {
            "<" => 1,
            "==" | "=" => 2,
            "<=" | "≤" => 3,
            ">" => 4,
            "!=" | "≠" => 5,
            ">=" | "≥" => 6,
            _ => return Err(self.error("unknown comparison")),
        };
        let mask = self
            .builder
            .constant(BuiltinSchema::U64, ValueDataDraft::U64(mask));
        Ok(self.builder.emit(
            "core/quantity-compare",
            vec![x, y, mask, n, d],
            BuiltinSchema::Bool,
            self.syntax,
            "operator",
            None,
        ))
    }

    pub(super) fn binary(
        &mut self,
        left: Scalar,
        op: &str,
        right: Scalar,
        expected: Option<&NumericKind>,
    ) -> Result<Scalar> {
        // Only a synthesized operation or a body with specialization-local
        // operands reaches the planner here.
        let plan = left
            .number
            .resolve_binary(op, &right.number, expected)
            .map_err(|e| self.error(e))?;
        self.lower_binary(left, op, right, &plan)
    }

    pub(super) fn arithmetic_operator(&self, op: &str) -> Result<CanonicalOperator> {
        Ok(match op {
            "+" => CanonicalOperator::Add,
            "-" => CanonicalOperator::Subtract,
            "*" => CanonicalOperator::Multiply,
            "/" => CanonicalOperator::Divide,
            "%" => CanonicalOperator::Modulus,
            _ => return Err(self.error(format!("unsupported scalar operator {op}"))),
        })
    }
    pub(super) fn verify_catalog(&self, op: &str) -> Result<()> {
        // The checker already selected this overload. Attest
        // the distribution's declaration and emit that result
        // directly, without re-inferring from converted edges.
        let declared = self
            .builder
            .source_type_declaration(op)
            .map_err(|_| self.error(format!("missing catalog operation {op}")))?;
        let canonical = mech_core::maintained_source_type_declaration(op)
            .map_err(|_| self.error(format!("missing type declaration for {op}")))?;
        if declared.overloads != canonical.overloads {
            return Err(self.error(format!("incompatible catalog declaration for {op}")));
        }
        Ok(())
    }
    fn lower_binary(
        &mut self,
        left: Scalar,
        op: &str,
        right: Scalar,
        plan: &mech_core::type_system::quantity::ResolvedBinary<Number>,
    ) -> Result<Scalar> {
        if left.nominal.is_some() || right.nominal.is_some() {
            return Err(self.error("a nominal value cannot be used as a numeric operand"));
        }
        let operator = self.arithmetic_operator(op)?;
        let k = plan
            .result
            .kind()
            .ok_or_else(|| self.error("unresolved arithmetic result"))?;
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
        let l = make_operand(self, left, &plan.left)?;
        let r = make_operand(self, right, &plan.right)?;
        if (op == "/" && k.repr == Repr::R64) || !plan.residual.is_scalar() {
            let [n, d] = self.scale(&plan.residual, &Unit::one())?;
            let operation = if op == "*" {
                "core/quantity-product"
            } else {
                "core/quantity-ratio"
            };
            let edge = self.builder.emit(
                operation,
                vec![l, r, n, d],
                self.schema(k.repr)?,
                self.syntax,
                "operator",
                None,
            );
            return Ok(Scalar::stored(edge, k));
        }
        let edge = self.builder.emit_operator(operator, l, r, self.syntax)?;
        if self.builder.schema_of(edge)? != Some(self.schema(k.repr)?) {
            return Err(self.error("catalog and quantity result representations disagree"));
        }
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
        self.expression_in(
            module,
            locals,
            expr,
            expected,
            site,
            depth,
            &BTreeMap::new(),
        )
    }

    pub(super) fn expression_in(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        expected: Option<&NumericKind>,
        site: Destination,
        depth: usize,
        slots: &super::tick::Slots<'_>,
    ) -> Result<Scalar> {
        *self.remaining = self
            .remaining
            .checked_sub(1)
            .ok_or_else(|| self.error("excessive scalar specialization"))?;
        if let Some(number) = expr.numeric_literal().map_err(|e| self.error(e))? {
            return Ok(Scalar {
                number,
                edge: None,
                nominal: None,
            });
        }
        match expr {
            Expr::Number(n, Some(suffix)) if matches!(suffix.as_ref(), Kind::Nominal { .. }) => {
                let raw = Scalar {
                    number: (**n).clone(),
                    edge: None,
                    nominal: None,
                };
                self.convert_kind(module, raw, suffix, Destination::Initializer)
            }
            Expr::Index(..) | Expr::Field(..) => {
                let place = self.selected_place(module, locals, expr)?;
                Ok(Scalar::stored(place.cell, place.kind))
            }
            Expr::Name(name) => {
                if let Some(value) = locals.get(name.as_str()) {
                    return Ok(value.clone());
                }
                if let Some((ctx, path)) = name.split_once('/')
                    && let Some(provider) = module.context_provider(ctx)
                    && let Some(canonical) = module.context_for_provider(provider)
                    && let Some(sample) = locals.get(format!("{canonical}/{path}").as_str())
                {
                    return Ok(sample.clone());
                }
                if depth > 0
                    && let Some(capture) = module.capture(name)
                    && let Kind::Numeric(_) = capture.kind()
                    && let Some(number) = capture.number()
                {
                    return Ok(Scalar {
                        number: number.clone(),
                        edge: Some(self.constant(number)?),
                        nominal: None,
                    });
                }
                Err(self.error(format!("unknown scalar {name}")))
            }
            Expr::Binary(x, op, y, checked) => {
                let a = self.expression_in(
                    module,
                    locals,
                    x,
                    None,
                    Destination::Operand,
                    depth,
                    slots,
                )?;
                let b = self.expression_in(
                    module,
                    locals,
                    y,
                    None,
                    Destination::Operand,
                    depth,
                    slots,
                )?;
                if let Some(CheckedOperation::Arithmetic(plan)) =
                    checked.get().and_then(|s| s.operation.as_ref())
                {
                    return self.lower_binary(a, op, b, plan);
                }
                let hint = expected.map(|k| {
                    if site.arithmetic_unit() {
                        k.clone()
                    } else {
                        NumericKind::scalar(k.repr)
                    }
                });
                self.binary(a, op, b, hint.as_ref())
            }
            Expr::Call(name, args, plan) if depth < 32 => {
                if let Some(slot) = slots.get(name.as_str()) {
                    return slot.call(self, module, locals, args, depth + 1, slots);
                }
                if let Some(kind @ Kind::Nominal { repr, .. }) = module.constructor(name) {
                    let [arg] = args.as_slice() else {
                        return Err(self.error("a constructor takes exactly one input"));
                    };
                    let raw = self.expression_in(
                        module,
                        locals,
                        arg,
                        Some(self.numeric(repr)?),
                        Destination::Argument,
                        depth + 1,
                        slots,
                    )?;
                    let mut stored =
                        self.convert(raw, self.numeric(repr)?, Destination::Argument)?;
                    stored.nominal = Some(Box::new(kind.clone()));
                    return Ok(stored);
                }
                let plan = plan.get().map(Box::as_ref);
                let function = module.callable(name);
                let unresolved = || self.error(format!("unresolved function {name}"));
                let params = &plan
                    .map(|p| &p.signature)
                    .or_else(|| function.map(|f| &f.signature))
                    .ok_or_else(unresolved)?
                    .inputs;
                if args.len() != params.len() {
                    return Err(self.error("function arity mismatch"));
                }
                let mut values = Vec::with_capacity(args.len());
                for (arg, param) in args.iter().zip(params) {
                    // As in the checker, a concrete formal guides open
                    // numbers. Argument context never supplies a unit.
                    let hint = match &param.kind {
                        Kind::Numeric(k) => Some(k),
                        _ => None,
                    };
                    values.push(self.expression_in(
                        module,
                        locals,
                        arg,
                        hint,
                        Destination::Argument,
                        depth + 1,
                        slots,
                    )?);
                }
                if let Some(plan) = plan
                    && let Some(op) = plan.catalog
                {
                    let mut inputs = Vec::with_capacity(values.len());
                    for ((value, param), site) in
                        values.into_iter().zip(params).zip(&plan.conversions)
                    {
                        inputs.push(self.convert_kind(module, value, &param.kind, *site)?.edge());
                    }
                    self.verify_catalog(op)?;
                    let result = self.numeric(&plan.signature.result)?;
                    let output = builtin_schema_draft(self.schema(result.repr)?);
                    let edge = self.builder.emit_checked_operation(
                        op,
                        inputs,
                        output,
                        self.syntax,
                        "call",
                        None,
                    )?;
                    return Ok(Scalar::stored(edge, result));
                }
                let function =
                    function.ok_or_else(|| self.error(format!("unresolved function {name}")))?;
                self.call(module, &function.origin, values, plan, depth + 1)
            }
            _ => Err(self.error("unsupported scalar expression or recursive call")),
        }
    }

    pub(super) fn call(
        &mut self,
        caller: &Module,
        origin: &str,
        args: Vec<Scalar>,
        plan: Option<&crate::draft16::CheckedCall>,
        depth: usize,
    ) -> Result<Scalar> {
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
        // A generic unit witness comes from the original argument. Keep the
        // magnitude open until conversion to the specialized parameter.
        let mut actual = Vec::new();
        if plan.is_none() {
            for arg in &args {
                actual.push(match arg.nominal.as_deref() {
                    Some(kind) => kind.clone(),
                    None => {
                        Kind::Numeric(arg.number.resolved_kind(None).map_err(|e| self.error(e))?)
                    }
                });
            }
        }
        let specialized;
        let signature = if let Some(plan) = plan {
            &plan.signature
        } else {
            specialized = f
                .signature
                .specialize(&actual, &BTreeMap::new())
                .map_err(|e| self.error(e))?;
            &specialized
        };
        let f = module
            .checked_instance(key, signature)
            .ok_or_else(|| self.error(format!("missing checked specialization of {origin}")))?;
        let mut locals = Locals::new();
        for (i, (param, arg)) in signature.inputs.iter().zip(args).enumerate() {
            // The checker has already accounted for observations and moves
            // in argument order. Reuse the single actual edge, including for
            // an unused consuming parameter. No owner is published here.
            let key = param
                .name
                .as_deref()
                .ok_or_else(|| self.error("unnamed scalar input"))?;
            let site = if let Some(plan) = plan {
                plan.conversions[i]
            } else {
                Destination::Argument
            };
            let value = self.convert_kind(caller, arg, &param.kind, site)?;
            locals.insert(key, value);
        }
        // Arguments are evaluated in the caller. A callee starts with its
        // own lexical bindings and no proof about same-named caller values.
        let mut callee = Scalars {
            builder: self.builder,
            aggregates: None,
            program: self.program,
            syntax: self.syntax,
            remaining: self.remaining,
        };
        let body = match &f.body {
            Body::Block(body) => body,
            Body::Match(arms) => {
                return callee.match_result(module, &signature, &locals, arms, depth);
            }
        };
        let mut last = None;
        for (index, stmt) in body.iter().enumerate() {
            let (expr, binding, annotation) = match &stmt.form {
                Form::Evaluate(expr) => (expr, None, None),
                Form::Define {
                    name,
                    mutable: false,
                    value,
                    annotation,
                } => (value, Some(name.as_str()), annotation.as_deref()),
                _ => {
                    return Err(
                        callee.error("scalar specialization requires a pure expression body")
                    );
                }
            };
            let returns = match f.output.as_deref() {
                Some(output) => binding == Some(output),
                None => index + 1 == body.len(),
            };
            let site = if returns {
                Destination::Return
            } else {
                Destination::Initializer
            };
            let dest = if returns {
                Some(signature.result.as_ref())
            } else {
                annotation
            };
            let hint = dest.map(|k| callee.representation(k)).transpose()?;
            let raw = callee.expression(module, &locals, expr, hint, site, depth)?;
            let value = if let Some(k) = dest {
                callee.convert_kind(module, raw, k, site)?
            } else if raw.nominal.is_some() {
                raw
            } else {
                let resolved = raw.number.resolve(None).map_err(|e| callee.error(e))?;
                callee.convert(raw, resolved.kind().unwrap(), site)?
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
        .ok_or_else(|| callee.error("missing scalar return"))
    }
}

impl Scalars<'_> {
    /// The subject is built once from the converted arguments, in declaration
    /// order. Pattern literals have their input kinds. Only the selected body
    /// executes its return conversion and any checks nested in that conversion.
    fn match_result(
        &mut self,
        module: &Module,
        signature: &crate::draft16::Signature,
        locals: &Locals<'_>,
        alternatives: &[crate::draft16::Arm],
        depth: usize,
    ) -> Result<Scalar> {
        use crate::{CollectionPattern, MatchPattern, MatchPatternValue};
        let result = self.representation(&signature.result)?;
        let mut arguments = Vec::new();
        for param in &signature.inputs {
            let name = param
                .name
                .as_deref()
                .ok_or_else(|| self.error("missing match input"))?;
            arguments.push(locals[name].edge());
        }
        let subject = self.builder.pack_tuple(arguments, self.syntax)?;
        let mut inputs = vec![subject];
        let mut captures = Vec::new();
        let mut arms = Vec::new();
        let mut output = None;
        for arm in alternatives {
            if arm.patterns.len() != signature.inputs.len() {
                return Err(self.error("a match pattern must cover every input"));
            }
            let mut items = Vec::new();
            for (literal, param) in arm.patterns.iter().zip(&signature.inputs) {
                let Some(literal) = literal else {
                    items.push(CollectionPattern::Wildcard);
                    continue;
                };
                let k = self.numeric(&param.kind)?;
                let raw = self.expression(
                    module,
                    locals,
                    literal,
                    Some(k),
                    Destination::Argument,
                    depth,
                )?;
                let PendingValue::Constant(index) =
                    self.convert(raw, k, Destination::Argument)?.edge()
                else {
                    return Err(self.error("a scalar pattern must be constant"));
                };
                items.push(CollectionPattern::Equal(MatchPatternValue::Literal(index)));
            }
            let pattern = match items.as_slice() {
                _ if items
                    .iter()
                    .all(|item| matches!(item, CollectionPattern::Wildcard)) =>
                {
                    MatchPattern::Wildcard
                }
                [CollectionPattern::Equal(MatchPatternValue::Literal(index))] => {
                    MatchPattern::Literal(*index)
                }
                _ => MatchPattern::Structural(CollectionPattern::Tuple(items.into_boxed_slice())),
            };
            let mut block = |expr: &Expr, guard: bool| {
                self.builder.control_block_with(
                    self.syntax,
                    &pattern,
                    &BTreeMap::new(),
                    subject,
                    &mut inputs,
                    &mut captures,
                    |builder| {
                        let mut graph = Scalars {
                            builder,
                            aggregates: None,
                            program: self.program,
                            syntax: self.syntax,
                            remaining: self.remaining,
                        };
                        if guard {
                            return graph.comparison(module, locals, expr, depth, &BTreeMap::new());
                        }
                        let raw = graph.expression(
                            module,
                            locals,
                            expr,
                            Some(result),
                            Destination::Return,
                            depth,
                        )?;
                        Ok(graph
                            .convert_kind(module, raw, &signature.result, Destination::Return)?
                            .edge())
                    },
                )
            };
            let guard = arm
                .guard
                .as_ref()
                .map(|g| block(g, true).map(|(b, _)| b))
                .transpose()?;
            let (body, schema) = block(&arm.value, false)?;
            output = Some(schema);
            arms.push(PendingMatchArm {
                pattern,
                guard,
                body,
            });
        }
        let output = output.ok_or_else(|| self.error("empty function match"))?;
        let edge = self
            .builder
            .push_selected(false, inputs, captures, arms, output, self.syntax);
        Scalar::declared(edge, &signature.result).ok_or_else(|| self.error("invalid scalar result"))
    }
}
