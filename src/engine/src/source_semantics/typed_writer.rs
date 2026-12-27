//! Specialize linked text callback targets into guarded sends. All writes
//! retain their ordinary resource requirements. Only the selected target
//! contributes intents to the turn.
use super::*;

pub(in super::super) fn is_writer(sig: &Signature) -> bool {
    let [ctx, arg] = sig.inputs.as_slice() else {
        return false;
    };
    !ctx.consume
        && !arg.consume
        && arg.kind == Kind::String
        && *sig.result == Kind::String
        && matches!(&ctx.kind, Kind::Context(view) if view.iter().all(|a|
            a.operation == ":write"
                && a.payload == Some(Kind::String)))
}

impl<'a> Inliner<'a, '_> {
    /// The selector is a retained artifact slot. Each linked body has
    /// already satisfied the same signature and write contract. Sequence
    /// costs within a body, then join the mutually exclusive alternatives.
    pub(in super::super) fn writer_alternatives(
        &mut self,
        args: &[Operand<'a>],
        slot: &Slot<'a>,
        depth: usize,
    ) -> Result<Vec<PendingValue>> {
        if self.send_guard.is_some() {
            return Err(self.unsupported("a nested dynamic selector in a guarded alternative"));
        }
        let selector = slot.selected;
        let before = self.writes;
        let mut worst = Bound::ZERO;
        let mut returns = Vec::new();
        for (i, &origin) in slot.origins.iter().enumerate() {
            self.writes = Bound::ZERO;
            self.send_guard =
                Some(
                    self.builder
                        .writer_guard(selector, i, self.event.is_none(), self.source)?,
                );
            let Operand::Value(result) = self.invoke_text(origin, args, depth)? else {
                return Err(self.unsupported("a writer with a non-text result"));
            };
            returns.push(result);
            worst = worst.max(self.writes);
        }
        self.writes = before.sequence(worst);
        self.send_guard = None;
        Ok(returns)
    }

    pub(super) fn prepare_writer_view(&mut self, module: &'a Module) -> Result<()> {
        for action in module.handler_requirements("tick").unwrap_or_default() {
            if action.access.operation == ":read" && !action.assignment {
                continue;
            }
            if action.assignment
                || action.access.operation != ":write"
                || action.access.payload != Some(Kind::String)
                || terminal(&action.provider).is_none()
            {
                return Err(self.unsupported("an incompatible callback provider or operation"));
            }
            self.required
                .insert((&action.provider, &action.access.path));
        }
        Ok(())
    }

    pub(super) fn emit_writer_call(
        &mut self,
        module: &'a Module,
        scope: &mut Scope<'a>,
        slots: &Slots<'a>,
        expr: &'a Expr,
        binding: Option<&'a str>,
        keys: &[&'a str],
    ) -> Result<()> {
        // Keep the caller's slot versions until each invocation. Expanding
        // a forwarding function once per combination duplicates its argument
        // effects and loses the independence of the selectors.
        let start = self.writers.len();
        let mut actuals = scope.clone();
        for &key in keys {
            actuals.insert(key, Operand::Writer(self.writers.len()));
            self.writers.push(slots[key].clone());
        }
        let result = self.operand(module, &actuals, expr, 0)?;
        self.writers.truncate(start);
        if let Some(key) = binding {
            scope.insert(key, result);
        }
        Ok(())
    }
}

pub(super) fn writer_call<'a>(
    stmt: &'a Statement,
    slots: &Slots<'a>,
) -> Option<(&'a Expr, Option<&'a str>, Vec<&'a str>)> {
    let (expr, binding) = match &stmt.form {
        Form::Evaluate(expr) => (expr, None),
        Form::Define {
            name,
            value,
            mutable: false,
            ..
        } => (value, Some(name.as_str())),
        _ => return None,
    };
    let Expr::Call(name, args, _) = expr else {
        return None;
    };
    let mut keys = Vec::new();
    for key in std::iter::once(name.as_str()).chain(args.iter().filter_map(|a| match a {
        Expr::Name(n) => Some(n.as_str()),
        _ => None,
    })) {
        if slots.get(key).is_some_and(|slot| is_writer(slot.signature)) && !keys.contains(&key) {
            keys.push(key);
        }
    }
    (!keys.is_empty()).then_some((expr, binding, keys))
}

impl SemanticBuilder {
    fn writer_guard(
        &mut self,
        selector: PendingValue,
        target: usize,
        activation: bool,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let yes = self.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true));
        let no = self.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(false));
        self.writer_match(
            selector,
            [(Some(target), yes), (None, no)],
            activation,
            syntax,
        )
    }

    pub(in super::super) fn writer_choice(
        &mut self,
        selector: PendingValue,
        values: &[PendingValue],
        activation: bool,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        self.writer_match(
            selector,
            values
                .iter()
                .enumerate()
                .map(|(i, &v)| ((i + 1 < values.len()).then_some(i), v)),
            activation,
            syntax,
        )
    }

    fn writer_match(
        &mut self,
        selector: PendingValue,
        values: impl IntoIterator<Item = (Option<usize>, PendingValue)>,
        activation: bool,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let mut inputs = vec![selector];
        let mut captures = Vec::new();
        let mut arms = Vec::new();
        let mut output = None;
        self.next_control_block = 0;
        for (index, value) in values {
            let pattern = match index {
                Some(i) => {
                    let PendingValue::Constant(c) =
                        self.constant_exact(SchemaBody::Index, ValueDataDraft::Index(i as u64 + 1))
                    else {
                        unreachable!()
                    };
                    crate::MatchPattern::Literal(c)
                }
                None => crate::MatchPattern::Wildcard,
            };
            let (body, schema) = self.control_block_with(
                syntax,
                &pattern,
                &BTreeMap::new(),
                selector,
                &mut inputs,
                &mut captures,
                |_| Ok(value),
            )?;
            output = Some(schema);
            arms.push(PendingMatchArm {
                pattern,
                guard: None,
                body,
            });
        }
        Ok(self.push_selected(
            activation,
            inputs,
            captures,
            arms,
            output.expect("nonempty checked callback targets"),
            syntax,
        ))
    }
}
