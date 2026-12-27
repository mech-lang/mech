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
        module: &'a Module,
        scope: &mut Scope<'a>,
        expr: &'a Expr,
        key: &'a str,
        slot: &Slot<'a>,
        selector: PendingValue,
    ) -> Result<Vec<PendingValue>> {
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
            scope.insert(key, Operand::Function(origin));
            let Operand::Value(result) = self.operand(module, scope, expr, 0)? else {
                return Err(self.unsupported("a writer with a non-text result"));
            };
            returns.push(result);
            worst = worst.max(self.writes);
        }
        self.writes = before.sequence(worst);
        self.send_guard = None;
        scope.remove(key);
        Ok(returns)
    }

    /// Text arguments are pre-existing edges, never re-evaluated inside the
    /// alternatives. A forwarded slot is substituted in the lexical scope of
    /// the call, then goes through the same inliner as a direct invocation.
    pub(super) fn writer_calls(
        &mut self,
        module: &'a Module,
        slots: &Slots<'a>,
        mut scope: Scope<'a>,
    ) -> Result<BTreeSet<usize>> {
        let mut handled = BTreeSet::new();
        for action in module.handler_requirements("tick").unwrap_or_default() {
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
        let writers: BTreeMap<_, _> = slots
            .iter()
            .filter(|(_, s)| is_writer(s.signature))
            .map(|(&k, v)| (k, v))
            .collect();
        let mut selected = BTreeMap::new();
        for (ordinal, stmt) in module.handlers["tick"].iter().enumerate() {
            let (expr, binding) = match &stmt.form {
                Form::Update {
                    target: Expr::Name(key),
                    value: Expr::Name(name),
                    operator,
                } if operator == "=" && writers.contains_key(key.as_str()) => {
                    // Also lowered by the state writer for the next turn.
                    let slot = writers[key.as_str()];
                    let ix = slot
                        .origins
                        .iter()
                        .position(|&origin| module.callable_origin(name) == Some(origin))
                        .ok_or_else(|| {
                            self.unsupported("a replacement outside the writer contract")
                        })?;
                    selected.insert(
                        key.as_str(),
                        self.builder.constant_exact(
                            SchemaBody::Index,
                            ValueDataDraft::Index(ix as u64 + 1),
                        ),
                    );
                    continue;
                }
                Form::Evaluate(expr) => (expr, None),
                Form::Define {
                    name,
                    value,
                    mutable: false,
                    ..
                } => (value, Some(name.as_str())),
                _ => continue,
            };
            let Expr::Call(name, args) = expr else {
                continue;
            };
            let mut references = std::iter::once(name.as_str())
                .chain(args.iter().filter_map(|a| match a {
                    Expr::Name(n) => Some(n.as_str()),
                    _ => None,
                }))
                .filter(|n| writers.contains_key(n));
            let Some(key) = references.next() else {
                continue;
            };
            if references.any(|n| n != key)
                || args
                    .iter()
                    .any(|a| !matches!(a, Expr::Name(_) | Expr::Text(_)))
            {
                return Err(self.unsupported("an argument requiring additional writer evaluation"));
            }
            let slot = writers[key];
            let selector = selected.get(key).copied().unwrap_or(slot.selected);
            let returns =
                self.writer_alternatives(module, &mut scope, expr, key, slot, selector)?;
            if let Some(binding) = binding {
                let result = self
                    .builder
                    .writer_choice(selector, &returns, false, self.source)?;
                scope.insert(binding, Operand::Value(result));
            }
            handled.insert(ordinal);
        }
        if self.writes > module.handler_writes("tick").unwrap_or(Bound::ZERO)
            || self.emitted != self.required
            || module.requirements().iter().any(|a| {
                !self
                    .required
                    .contains(&(a.provider.as_str(), a.access.path.as_str()))
            })
        {
            return Err(self
                .unsupported("writer expansion would change a grant or exceed its checked bound"));
        }
        Ok(handled)
    }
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

    fn writer_choice(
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
