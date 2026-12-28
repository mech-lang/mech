#[cfg(test)]
use super::eval::schema;
use super::module::Closed;
use super::*;

/// These source names have the same floating overloads as ordinary calls.
/// Require explicit normalization to a dimensionless quantity before
/// exposing its representation to the storage-only catalog.
fn catalog_signature(op: &str, args: &[Value]) -> Result<Signature> {
    use mech_core::{
        BuiltinScalarKind, KindExpr, ResolvedType, TypeConstraintOrigin, TypeOverloadCandidate,
    };
    if op == "combinatorics/n-choose-k"
        && let [
            Value {
                kind: Kind::Matrix(element, axes),
                ..
            },
            count,
        ] = args
    {
        let [Size::Fixed(h), Size::Fixed(w)] = axes.as_slice() else {
            return Err("combinations need a statically witnessed input extent".into());
        };
        let n = h
            .checked_mul(*w)
            .and_then(|n| usize::try_from(n).ok())
            .ok_or("input extent overflow")?;
        let k = count
            .number()
            .and_then(Number::as_u64)
            .and_then(|k| usize::try_from(k).ok())
            .filter(|k| *k > 0 && *k <= n)
            .ok_or("expected a fixed positive selection no larger than the input")?;
        let width = crate::combinations::checked_combination_count(n, k)
            .filter(|w| w.checked_mul(k).is_some())
            .ok_or("combination extent overflow")?;
        // Both catalog overloads use the same numeric promotion. Preserve
        // the matrix argument and bind the two new result axes once.
        let mut sig = catalog_signature(op, &[Value::unknown(element), count.clone()])?;
        sig.inputs[0].kind = Kind::Matrix(Box::new(sig.inputs[0].kind.clone()), axes.clone());
        sig.result = Box::new(Kind::Matrix(
            sig.result,
            vec![Size::Fixed(k as u64), Size::Fixed(width as u64)],
        ));
        return Ok(sig);
    }
    // The catalog's shape-preserving unary family applies the same
    // overload to each lane. Keep the actual axes on both sides.
    if let [
        Value {
            kind: Kind::Matrix(element, axes),
            ..
        },
    ] = args
        && matches!(
            mech_core::maintained_math_operation(op),
            Some(
                mech_core::MaintainedMathOperation::FloatingUnary
                    | mech_core::MaintainedMathOperation::AbsoluteValue
            )
        )
    {
        if !matches!(element.as_ref(), Kind::Numeric(_)) {
            return Err("a math matrix requires numeric elements".into());
        }
        let mut signature = catalog_signature(op, &[Value::unknown(element)])?;
        signature.inputs[0].kind =
            Kind::Matrix(Box::new(signature.inputs[0].kind.clone()), axes.clone());
        signature.result = Box::new(Kind::Matrix(signature.result, axes.clone()));
        return Ok(signature);
    }
    let declaration = mech_core::maintained_source_type_declaration(op)
        .map_err(|_| format!("missing type declaration for {op}"))?;
    let candidates = declaration
        .overloads
        .iter()
        .map(|candidate| TypeOverloadCandidate {
            id: u64::from(candidate.id),
            scheme: &candidate.scheme,
        })
        .collect::<Vec<_>>();
    let mut inputs = Vec::with_capacity(args.len());
    for (i, arg) in args.iter().enumerate() {
        let numeric = match &arg.kind {
            Kind::Numeric(k) => k.clone(),
            Kind::Any => arg
                .number()
                .ok_or("expected a numeric literal")?
                .resolved_kind(None)?,
            _ => return Err(format!("argument {} of {op} must be numeric", i + 1)),
        };
        if !numeric.unit.is_scalar() {
            return Err(format!(
                "argument {} of {op}: incompatible dimensions",
                i + 1
            ));
        }
        let repr = numeric.repr.builtin().ok_or("expected a built-in scalar")?;
        inputs
            .push(ResolvedType::new(repr.kind_expr(), Box::default()).map_err(|e| e.to_string())?);
    }
    let selected = mech_core::resolve_type_overloads(
        TypeConstraintOrigin::new(op.to_owned(), None),
        &candidates,
        &inputs,
        None,
    )
    .map_err(|e| format!("incompatible-call-kind: {e}"))?;
    let kind = |resolved: &ResolvedType| -> Result<Kind> {
        let KindExpr::Named(id) = resolved.kind() else {
            return Err(format!(
                "expected a scalar in the selected overload for {op}"
            ));
        };
        let repr = BuiltinScalarKind::from_kind_id(*id)
            .and_then(Repr::from_builtin)
            .ok_or("expected a numeric scalar")?;
        Ok(Kind::Numeric(NumericKind::scalar(repr)))
    };
    let [result] = selected.outputs.as_ref() else {
        return Err(format!("expected one result from {op}"));
    };
    Ok(Signature {
        inputs: selected
            .conversions
            .iter()
            .map(|c| {
                Ok(Param {
                    name: None,
                    kind: kind(&c.target)?,
                    consume: false,
                })
            })
            .collect::<Result<Vec<_>>>()?,
        result: Box::new(kind(result)?),
        writes: Some(0),
    })
}

impl Frame<'_> {
    pub fn parameters(&mut self, sig: &Signature, values: Option<&[Value]>) -> Result<()> {
        for (i, p) in sig.inputs.iter().enumerate() {
            let key = p.name.as_deref().ok_or("missing parameter name")?;
            let value = if let Some(args) = values {
                args[i].clone()
            } else if matches!(p.kind, Kind::Context(_)) {
                Value {
                    kind: p.kind.clone(),
                    data: Data::Context(key.into()),
                }
            } else {
                Value::unknown(&p.kind)
            };
            self.bind(key, value, false, !p.consume)?;
        }
        Ok(())
    }

    fn returned(&mut self, e: &Expr, sig: &Signature, stmt: Option<&Statement>) -> Result<Value> {
        let result = self.expr(e, Some(&sig.result), Destination::Return)?;
        let kind = sig.result_for(&result.size_evidence(&sig.result))?;
        let converted = self.convert(result, &kind, Destination::Return)?;
        self.transfer(e, &converted, "return")?;
        if let Some(stmt) = stmt {
            self.record_value(stmt, &kind, Destination::Return);
        }
        Ok(converted)
    }

    /// Always check the full body with symbolic inputs, including guards
    /// and skipped arms. Folding a particular invocation never writes here.
    pub(super) fn check_instance(&mut self, template: &Function, sig: &Signature) -> Result<()> {
        let mut instance = template.clone();
        instance.signature = sig.clone();
        // Local annotations refer to the declared witnesses. Substitution
        // may have replaced their names with the caller's fresh extents.
        self.size_axes.clear();
        for (param, resolved) in template.signature.inputs.iter().zip(&sig.inputs) {
            let Some(input) = &param.name else { continue };
            param
                .kind
                .visit_matrix_pairs(&resolved.kind, |path, axes, _| {
                    for (axis, size) in axes.iter().enumerate() {
                        if let Size::Bind(name) = size {
                            self.size_axes
                                .entry(name.clone())
                                .or_insert_with(|| (input.clone(), MatrixAxis::new(path, axis)));
                        }
                    }
                });
        }
        self.recording = true;
        self.body(&instance, sig)?;
        self.recording = false;
        // During effect inference a callee's summary may still change.
        // Only the most recent successful pass for this signature survives.
        let mut cache = self
            .module
            .instances
            .write()
            .map_err(|_| "unavailable checked instances")?;
        let versions = cache.entry(template.name.clone()).or_default();
        if let Some(old) = versions.iter_mut().find(|f| f.signature == *sig) {
            *old = Arc::new(instance);
        } else {
            versions.push(Arc::new(instance));
        }
        Ok(())
    }

    pub fn body(&mut self, f: &Function, sig: &Signature) -> Result<Value> {
        match &f.body {
            Body::Block(block) => {
                if let Some(name) = &f.output {
                    self.block(block, Some((name, &sig.result)))?;
                    if !self.locals.bindings.contains_key(name) {
                        return Err(format!("missing named result {name}"));
                    }
                    return self.returned(&Expr::Name(name.clone()), sig, None);
                }
                let Some((last, statements)) = block.split_last() else {
                    return Err("missing return".into());
                };
                let Form::Evaluate(e) = &last.form else {
                    return Err("expected a result expression".into());
                };
                self.block(statements, None)?;
                self.line = last.line;
                self.returned(e, sig, Some(last))
            }
            Body::Match(arms) => {
                let mut flow = Flow::default();
                let mut result = None;
                for arm in arms {
                    if arm.patterns.len() != sig.inputs.len() {
                        return Err("match all inputs together in a tuple".into());
                    }
                    let mut matches = true;
                    for (p, pattern) in sig.inputs.iter().zip(&arm.patterns) {
                        if let Some(expr) = pattern {
                            if !matches!(expr, Expr::Number(..) | Expr::Text(_) | Expr::Bool(_)) {
                                return Err("expected a literal pattern or *".into());
                            }
                            let pattern =
                                self.receive(expr, Some(&p.kind), Destination::Argument)?;
                            let actual = self.read(p.name.as_ref().unwrap())?;
                            matches &= match (&pattern.data, &actual.data) {
                                (Data::Number(x), Data::Number(y)) => {
                                    x.compare("==", y)? == Some(true)
                                }
                                (Data::Text(x), Data::Text(y)) => x == y,
                                (Data::Bool(x), Data::Bool(y)) => x == y,
                                _ => false,
                            };
                        }
                    }
                    if self.selecting && !matches {
                        continue;
                    }
                    if let Some(guard) = &arm.guard {
                        let ok = self.receive(guard, Some(&Kind::Bool), Destination::Operand)?;
                        if self.selecting && ok.boolean() != Some(true) {
                            continue;
                        }
                    }
                    // A later arm inherits all failed guard effects and moves,
                    // but none of an exclusive arm's result evaluation.
                    let prefix = self.flow.clone();
                    let saved = self.locals.clone();
                    let prior = self.facts.clone();
                    if let Some(guard) = &arm.guard {
                        self.facts.enter(guard)?;
                    }
                    let v = self.returned(&arm.value, sig, None)?;
                    if self.selecting {
                        return Ok(v);
                    }
                    result = Some(v);
                    flow.join(std::mem::replace(&mut self.flow, prefix));
                    self.locals = saved;
                    self.facts = prior;
                }
                if self.selecting {
                    return Err(format!(
                        "{:?} (no matching arm for {})",
                        mech_core::ResidentKernelError::InvalidInput,
                        f.name
                    ));
                }
                self.flow.join(flow);
                result.ok_or("missing match result".into())
            }
        }
    }

    pub fn lambda(
        &mut self,
        inputs: &[(String, Option<Param>)],
        body: &Expr,
        expected: Option<&Kind>,
        site: &instruction::Site<CheckedLambda>,
    ) -> Result<Value> {
        let Some(Kind::Function(slot)) = expected else {
            return Err("a lambda needs an expected function signature".into());
        };
        if slot.inputs.len() != inputs.len() {
            return Err("incorrect lambda arity".into());
        }
        let mut signature = slot.clone();
        for (param, (name, annotation)) in signature.inputs.iter_mut().zip(inputs) {
            if let Some(k) = annotation {
                *param = k.clone();
            } else {
                param.name = Some(name.clone());
                param.consume = false;
            }
            if name.starts_with('@') != matches!(param.kind, Kind::Context(_)) {
                return Err("context inputs must use @ and a context view".into());
            }
        }
        let function = Function {
            name: "<inline>".into(),
            signature: signature.clone(),
            output: None,
            body: Body::Block(vec![Statement {
                line: self.line,
                form: Form::Evaluate(body.clone()),
                checked: site
                    .source
                    .as_ref()
                    .map(instruction::Site::at)
                    .unwrap_or_default(),
            }]),
        };
        self.inline(function, signature, Some(site))
    }

    pub(super) fn inline(
        &mut self,
        function: Function,
        mut signature: Signature,
        site: Option<&instruction::Site<CheckedLambda>>,
    ) -> Result<Value> {
        let mut captures = self.captures.clone();
        for (name, binding) in &self.locals.bindings {
            captures.insert(
                name.clone(),
                binding.constant.then(|| binding.value.clone()),
            );
        }
        let mut inner = Frame::new(self.module, self.depth + 1);
        inner.captures = captures.clone();
        inner.active = self.active.clone();
        inner.parameters(&signature, None)?;
        inner.recording = site.is_some() && self.recording && self.checking();
        if inner.recording {
            inner.reads = Some(Default::default());
        }
        inner.body(&function, &signature)?;
        self.specializations.extend(inner.specializations);
        let summary = inner.flow.summary(&signature)?;
        summary.check_slot_protocol()?;
        signature.writes = summary.writes.limit();
        if let (Some(site), Some(reads)) = (site, inner.reads) {
            site.get_or_init(|| {
                let mut body = function.clone();
                body.signature = signature.clone();
                let constants = reads
                    .into_inner()
                    .into_iter()
                    .filter_map(|name| {
                        if inner.locals.bindings.contains_key(&name) {
                            return None;
                        }
                        let value = captures.get(&name)?.as_ref()?;
                        if !matches!(value.kind(), Kind::Numeric(_)) {
                            return None;
                        }
                        Some((name, value.number()?.clone()))
                    })
                    .collect();
                Box::new(CheckedLambda { body, constants })
            });
        }
        let inline = Inline {
            captures,
            module: self.module.name.clone(),
            signature: signature.clone(),
            body: function,
        };
        Ok(Value {
            kind: Kind::Function(signature),
            data: Data::Lambda(Arc::new(inline)),
        })
    }

    pub fn check_specialization(&mut self, v: &Value, sig: &Signature) -> Result<Option<Summary>> {
        let Data::Function(id) = &v.data else {
            return Ok(None);
        };
        let Some((module, name)) = id.rsplit_once('/') else {
            return Err("invalid function identity".into());
        };
        if module != self.module.name {
            if sig.inputs.iter().any(|p| p.kind.affine() && !p.consume) {
                return Err(
                    "an imported generic lacks evidence for a borrowed affine argument".into(),
                );
            }
            self.specializations.push((id.clone(), sig.clone()));
            return Ok(None);
        }
        let function = self
            .module
            .functions
            .get(name)
            .ok_or("missing generic body")?;
        let Some(Export::Function(declared)) = self.module.symbols.get(name) else {
            return Err("missing generic declaration".into());
        };
        let args = declared.signature.specialization_arguments(sig)?;
        if let Some(active) = self.active.get(id) {
            if active != &args {
                return Err(format!(
                    "changed specialization on recursive entry to {name}"
                ));
            }
            return Ok(None);
        }
        let mut frame = Frame::new(self.module, self.depth + 1);
        frame.active = self.active.clone();
        frame.active.insert(id.clone(), args);
        frame.parameters(sig, None)?;
        frame.check_instance(function, sig)?;
        self.specializations.extend(frame.specializations);
        Ok(Some(frame.flow.summary(sig)?))
    }

    fn construct(
        &mut self,
        decl: &KindDeclaration,
        args: &[Expr],
        site: Option<&std::sync::OnceLock<Box<CheckedCall>>>,
    ) -> Result<Value> {
        let [arg] = args else {
            return Err("a constructor takes exactly one input".into());
        };
        let Kind::Nominal { repr, .. } = &decl.kind else {
            return Err("not a constructor".into());
        };
        let actual = self.expr(arg, Some(repr), Destination::Argument)?;
        let sig = Signature {
            inputs: vec![Param {
                name: None,
                kind: *repr.clone(),
                consume: repr.affine(),
            }],
            result: Box::new(decl.kind.clone()),
            writes: Some(0),
        };
        let fixed = sig.specialize(std::slice::from_ref(&actual.kind), &BTreeMap::new())?;
        if stores_context(&fixed.result) {
            return Err("cannot store a context inside a constructor".into());
        }
        let input = actual.kind.clone();
        let mut v = self.convert(actual, &fixed.inputs[0].kind, Destination::Argument)?;
        self.transfer(arg, &v, decl.origin())?;
        if self.recording
            && self.checking()
            && let Some(site) = site
        {
            let plan = CheckedCall {
                target: Dispatch::Constructor,
                summary: Summary::empty(),
                functions: vec![None],
                inputs: vec![input],
                conversions: vec![Destination::Argument],
                sizes: instruction::CallSizes::collect(&sig, &fixed, &BTreeMap::new())?,
                signature: fixed.clone(),
            };
            site.get_or_init(|| Box::new(plan));
        }
        v.kind = *fixed.result;
        Ok(v)
    }

    fn authorize(&mut self, summary: &Summary, values: &[Value], _open: bool) -> Result<()> {
        self.flow.may_fail |= summary.may_fail;
        self.flow.add(summary.writes);
        for req in &summary.requires {
            let Some(Value {
                kind: Kind::Context(view),
                data: Data::Context(id),
            }) = values.get(req.input)
            else {
                return Err("missing required context".into());
            };
            let a = &req.access;
            if !view.iter().any(|clause| clause.covers(a)) {
                return Err(format!("context does not permit {}", a.path));
            }
            effects::check_protocol(id, req.assignment)?;
            self.flow.access(id, a.clone(), req.assignment);
            #[cfg(test)]
            if _open && let Some(tx) = self.tx.as_mut() {
                let op = match req.recovery {
                    Recovery::Observe => Operation::Read,
                    Recovery::Deferred => Operation::Write,
                    Recovery::Prepared => Operation::Consume,
                };
                tx.check(
                    id,
                    op,
                    &a.path,
                    &schema(a.payload.as_ref().ok_or("unresolved payload")?),
                    true,
                )?;
            }
        }
        Ok(())
    }

    pub fn call(&mut self, name: &str, args: &[Expr]) -> Result<Value> {
        self.checked_call(name, args, None)
    }

    pub(super) fn checked_call(
        &mut self,
        name: &str,
        args: &[Expr],
        site: Option<&std::sync::OnceLock<Box<CheckedCall>>>,
    ) -> Result<Value> {
        if let Some(Export::Constructor(decl)) = self.module.symbols.get(name) {
            return self.construct(decl, args, site);
        }
        let catalog = if !self.module.symbols.contains_key(name)
            && !self.locals.bindings.contains_key(name)
            && !self.captures.contains_key(name)
        {
            match self.module.builtins.get(name).copied() {
                Some(op) if op.starts_with("math/") || op == "combinatorics/n-choose-k" => Some(op),
                None if matches!(name, "map/keys" | "sequence/length") => {
                    return Err(format!("missing import for {name}"));
                }
                Some(op) => return self.intrinsic(Dispatch::Catalog(op), args, site),
                None => {
                    let target = if let Some((_, operation)) =
                        crate::numeric_storage::Component::resolve(name)
                    {
                        Dispatch::Component(operation)
                    } else {
                        // Appendix A retains the set relations in the prelude.
                        let op = Module::catalog_exports("set")
                            .iter()
                            .copied()
                            .find(|&op| op == name)
                            .ok_or_else(|| {
                                format!("unknown function or inaccessible constructor {name}")
                            })?;
                        Dispatch::Catalog(op)
                    };
                    return self.intrinsic(target, args, site);
                }
            }
        } else {
            None
        };
        // Source functions supply declared formals. Catalog overloads first
        // need the argument kinds. In either case visit each argument once.
        let mut raw = Vec::with_capacity(args.len());
        let target = if let Some(op) = catalog {
            for arg in args {
                raw.push(self.expr(arg, None, Destination::Argument)?);
            }
            let signature = catalog_signature(op, &raw)?;
            Value::unknown(&Kind::Function(signature))
        } else {
            let target = self.read(name)?;
            let Kind::Function(signature) = &target.kind else {
                return Err(format!("{name} is not callable"));
            };
            if signature.inputs.len() != args.len() {
                return Err(format!("incorrect arity for {name}"));
            }
            for (param, arg) in signature.inputs.iter().zip(args) {
                raw.push(self.expr(arg, Some(&param.kind), Destination::Argument)?);
            }
            target
        };
        let Kind::Function(signature) = &target.kind else {
            unreachable!("validated callable")
        };
        let mut kinds = vec![];
        let mut sizes = BTreeMap::new();
        for (p, v) in signature.inputs.iter().zip(&raw) {
            if let Some(n) = v.number().and_then(Number::as_u64)
                && let Some(key) = &p.name
            {
                sizes.insert(key.clone(), n);
            }
            let k = if v.kind == Kind::Any && p.kind.has_parameters() {
                v.clone().fixed()?.kind
            } else {
                v.kind.clone()
            };
            kinds.push(k);
        }
        let specialized = signature.specialize(&kinds, &sizes)?;
        if stores_context(&specialized.result)
            || signature
                .inputs
                .iter()
                .zip(&specialized.inputs)
                .any(|(formal, actual)| {
                    stores_context(&actual.kind) && !matches!(formal.kind, Kind::Context(_))
                })
        {
            return Err(
                "a context requires an explicit context parameter and cannot escape a call".into(),
            );
        }
        let mut conversions = Vec::with_capacity(args.len());
        let mut values = Vec::with_capacity(args.len());
        let mut failures = Vec::new();
        for (index, ((p, v), expr)) in specialized.inputs.iter().zip(raw).zip(args).enumerate() {
            let site = self.facts.argument_site(expr, &v.kind, &p.kind);
            let exact = matches!((&v.kind, &p.kind), (Kind::Numeric(from), Kind::Numeric(to))
                if (from.unit != to.unit || to.interval.is_some())
                && (to.repr.is_integer() || to.repr == Repr::R64)
                && v.number().is_some_and(Number::is_known)
                && expr.constant(self));
            // The expressions have all been visited and specialization is
            // fixed. Independent receiver failures can be reported together
            // without evaluating an argument again or entering the callee.
            let value = match self.convert(v, &p.kind, site) {
                Ok(value) => value,
                Err(why) => {
                    let reason = format!("argument {} of {name}: {why}", index + 1);
                    if !self.checking() {
                        return Err(reason);
                    }
                    failures.push(reason);
                    continue;
                }
            };
            // A closed magnitude just passed the actual argument checks,
            // including lossless representation and exact scaling. A named
            // edge no longer carries that magnitude. As for a guard proof,
            // keep the checked store without requiring a second proof.
            conversions.push(if exact { Destination::Assignment } else { site });
            #[cfg(test)]
            if let (Kind::Context(view), Data::Context(id), Some(tx)) =
                (&value.kind, &value.data, self.tx.as_mut())
            {
                for a in view {
                    let op = match a.operation.as_str() {
                        ":write" => Operation::Write,
                        ":read" => Operation::Read,
                        ":consume" => Operation::Consume,
                        _ => return Err("unsupported provider protocol".into()),
                    };
                    tx.check(
                        id,
                        op,
                        &a.path,
                        &schema(a.payload.as_ref().ok_or("unresolved context path schema")?),
                        false,
                    )?;
                }
            }
            values.push(value);
        }
        if !failures.is_empty() {
            return Err(failures.join("\n"));
        }
        let closed = if self.locals.bindings.contains_key(name) {
            None
        } else {
            match self.module.symbols.get(name) {
                Some(Export::Function(f)) => Some(f),
                _ => None,
            }
        };
        // Size binders are independent of kind and unit parameters. A
        // concrete width changes the body even for a fixed element type.
        let specialization =
            if self.checking() && (target.kind.has_parameters() || signature != &specialized) {
                self.check_specialization(&target, &specialized)?
            } else {
                None
            };
        let summary = if catalog.is_some() {
            Summary {
                may_fail: true,
                ..Summary::empty()
            }
        } else if let Some(f) = closed {
            if self.module.functions.contains_key(name) {
                self.flow.calls.insert(name.into());
            }
            specialization.unwrap_or_else(|| f.summary.clone())
        } else {
            Summary::open(&specialized)?
        };
        // All argument expressions have run. An earlier affine argument
        // still observes its owner at entry, unlike a computed scalar.
        // A nested call may have consumed that owner in the meantime.
        let mut owners = BTreeMap::new();
        for ((p, arg), v) in specialized.inputs.iter().zip(args).zip(&values) {
            if v.kind.affine()
                && let Some(root) = Self::place_root(arg)
            {
                self.ensure_live_place(arg)?;
                if let Some(consumed) = owners.insert(root, p.consume)
                    && (consumed || p.consume)
                {
                    return Err(format!("conflicting uses of owner {root} in {name}"));
                }
            }
        }
        self.authorize(&summary, &values, closed.is_none())?;
        // All argument observations and failing checks precede any transfer.
        for ((p, arg), v) in specialized.inputs.iter().zip(args).zip(&values) {
            if p.consume {
                self.transfer(arg, v, name)?;
            }
        }

        if self.recording
            && self.checking()
            && let Some(record) = site
        {
            let sizes = instruction::CallSizes::collect(signature, &specialized, &sizes)?;
            self.flow.may_fail |= !sizes.inputs.is_empty() || !sizes.returns.is_empty();
            let origin = |value: &Value| match &value.data {
                Data::Function(key) => Some(key.clone()),
                _ => None,
            };
            let checked = CheckedCall {
                target: match catalog {
                    Some(operation) => Dispatch::Catalog(operation),
                    // A current slot value can be known after an assignment.
                    // Its selector and guard still belong to this invocation.
                    None => closed.map_or(Dispatch::Slot, |f| Dispatch::Linked(f.origin.clone())),
                },
                summary: summary.clone(),
                functions: args.iter().zip(&values).map(|(arg,value)| {
                    if matches!(arg,Expr::Name(key) if self.locals.bindings.get(key).is_some_and(|b|b.mutable)){
                        None
                    } else {
                        origin(value)
                    }
                }).collect(),
                sizes,
                signature: specialized.clone(),
                inputs: kinds,
                conversions,
            };
            if let Err(attempt) = record.set(Box::new(checked))
                && record.get() != Some(&attempt)
            {
                return Err("conflicting monomorphic call specializations".into());
            }
        }
        if catalog.is_some() {
            return Ok(Value::unknown(&specialized.result));
        }
        if self.checking()
            && (closed.is_none()
                || self.depth != 0
                || !summary.requires.is_empty()
                || summary.writes != Bound::ZERO
                || values.iter().any(|v| !v.materialized()))
        {
            return Ok(Value::unknown(&specialized.result));
        }
        #[cfg(test)]
        if let Some(env) = self.environment {
            env.charge(1)?;
        }
        if self.depth >= 32 {
            return Err("call depth exceeds this turn's execution budget".into());
        }
        let (module, body) = match &target.data {
            #[cfg(test)]
            Data::Host(foreign) => return self.foreign(foreign, &values, &specialized),
            Data::Function(id) => {
                let (module, key) = id.rsplit_once('/').ok_or("invalid callable origin")?;
                let Some(module) = self.defining_module(module) else {
                    return Ok(Value::unknown(&specialized.result));
                };
                (
                    module,
                    module
                        .functions
                        .get(key)
                        .ok_or_else(|| format!("missing implementation {id}"))?,
                )
            }
            Data::Lambda(inline) => {
                let home = self
                    .defining_module(&inline.module)
                    .ok_or("unlinked inline function")?;
                (home, &inline.body)
            }
            _ => return Err(format!("unresolved target {name}")),
        };
        // Names on the public slot need not be those of the implementation.
        let implementation = if let Data::Lambda(inline) = &target.data {
            inline.signature.clone()
        } else if let Some(Export::Function(f)) = module.symbols.get(&body.name) {
            let mut given = BTreeMap::new();
            for (p, v) in f.signature.inputs.iter().zip(&values) {
                if let (Some(name), Some(n)) = (&p.name, v.number().and_then(Number::as_u64)) {
                    given.insert(name.clone(), n);
                }
            }
            f.signature.specialize(
                &values.iter().map(|v| v.kind.clone()).collect::<Vec<_>>(),
                &given,
            )?
        } else {
            specialized.clone()
        };
        let mut frame = Frame::new(module, self.depth + 1);
        // Every arm has already been checked with symbolic parameters.
        // Constant evaluation, like execution, checks only the selected path.
        frame.selecting = true;
        #[cfg(test)]
        {
            frame.program = self.program;
            frame.optimized = self.optimized;
            frame.environment = self.environment;
            if let Some(tx) = self.tx.as_mut() {
                frame.tx = Some(&mut **tx);
            }
        }
        if let Data::Lambda(inline) = &target.data {
            frame.captures = inline.captures.clone();
        }
        frame.parameters(&implementation, Some(&values))?;
        let result = frame.body(body, &implementation)?;
        let expected = specialized.result_for(&result.size_evidence(&specialized.result))?;
        self.convert(result, &expected, Destination::Return)
    }

    pub(super) fn intrinsic(
        &mut self,
        target: Dispatch,
        args: &[Expr],
        site: Option<&std::sync::OnceLock<Box<CheckedCall>>>,
    ) -> Result<Value> {
        // Projections and explicit applications select the same operation.
        // Capture input kinds before consuming the values for constant evidence.
        let values = args
            .iter()
            .map(|x| self.receive(x, None, Destination::Operand))
            .collect::<Result<Vec<_>>>()?;
        let inputs = values.iter().map(|v| v.kind.clone()).collect::<Vec<_>>();
        let result = match target {
            Dispatch::Catalog(name) => self.apply_intrinsic(name, &values)?,
            Dispatch::Component(op) => {
                let [value] = values.as_slice() else {
                    return Err(format!("{} requires one numeric value", op.operation()));
                };
                if !matches!(value.kind, Kind::Numeric(_)) {
                    return Err(format!("{} requires a numeric value", op.operation()));
                }
                Value::numeric(op.apply(value.number().ok_or("expected a numeric value")?)?)
            }
            _ => return Err("missing resolved intrinsic".into()),
        };
        if self.recording
            && self.checking()
            && let Some(record) = site
        {
            let call = CheckedCall {
                target,
                functions: vec![None; args.len()],
                summary: Summary::empty(),
                signature: Signature {
                    inputs: inputs
                        .iter()
                        .cloned()
                        .map(|kind| Param {
                            name: None,
                            kind,
                            consume: false,
                        })
                        .collect(),
                    result: Box::new(result.kind.clone()),
                    writes: Some(0),
                },
                sizes: Default::default(),
                inputs,
                conversions: vec![Destination::Operand; args.len()],
            };
            if let Err(attempt) = record.set(Box::new(call))
                && record.get() != Some(&attempt)
            {
                return Err("conflicting intrinsic specializations".into());
            }
        }
        Ok(result)
    }

    fn apply_intrinsic(&self, name: &str, args: &[Value]) -> Result<Value> {
        match (name, args) {
            ("map/keys", [v]) => {
                let Kind::Map(k, _) = &v.kind else {
                    return Err("keys expects a map".into());
                };
                let data = if let Data::Items(xs) = &v.data {
                    Data::Items(xs[..xs.len() / 2].to_vec())
                } else {
                    Data::Unknown
                };
                Ok(Value {
                    kind: Kind::Set(k.clone()),
                    data,
                })
            }
            ("sequence/length", [v]) => {
                if !matches!(v.kind, Kind::Set(_) | Kind::Matrix(..)) {
                    return Err("length expects a sequence".into());
                }
                let k = NumericKind::scalar(Repr::U64);
                match v.items() {
                    Some(xs) => Ok(Value::numeric(
                        Number::literal(&xs.len().to_string(), None)?
                            .convert(&k, Destination::Return)?,
                    )),
                    None => Ok(Value::numeric(Number::unknown(k))),
                }
            }
            ("set/proper-subset" | "set/not-equals", [a, b]) => self.set_relation(name, a, b),
            _ => Err(format!(
                "unknown function or inaccessible constructor {name}"
            )),
        }
    }
}

impl Value {
    /// Only inspect the kinds of observable components for result inference.
    /// An empty option carries the declared kind for storage, but its payload
    /// cannot supply an axis. The wildcard is local to evidence collection and
    /// is never used for conversion, storage, access or ownership.
    fn size_evidence(&self, destination: &Kind) -> std::borrow::Cow<'_, Kind> {
        use std::borrow::Cow;
        match (destination, &self.kind, &self.data) {
            (Kind::Option(_), Kind::Option(_), Data::Items(items)) if items.is_empty() => {
                Cow::Borrowed(&Kind::Any)
            }
            (Kind::Option(payload), Kind::Option(_), Data::Items(items)) if items.len() == 1 => {
                Cow::Owned(Kind::Option(Box::new(
                    items[0].size_evidence(payload).into_owned(),
                )))
            }
            (Kind::Option(_), Kind::Option(_), _) => Cow::Borrowed(&self.kind),
            // Lifting a plain row provides exactly its actual dimensions.
            (Kind::Option(payload), _, _) => Cow::Owned(Kind::Option(Box::new(
                self.size_evidence(payload).into_owned(),
            ))),
            (Kind::Tuple(fields), Kind::Tuple(_), Data::Items(items))
                if fields.len() == items.len() =>
            {
                Cow::Owned(Kind::Tuple(
                    items
                        .iter()
                        .zip(fields)
                        .map(|(v, k)| v.size_evidence(k).into_owned())
                        .collect(),
                ))
            }
            _ => Cow::Borrowed(&self.kind),
        }
    }
}
