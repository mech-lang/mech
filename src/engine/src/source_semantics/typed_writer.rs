//! Specialize linked text callback targets into guarded sends. All writes
//! retain their ordinary resource requirements. Only the selected target
//! contributes intents to the turn.
use super::*;

impl<'a> Inliner<'a, '_> {
    /// The selector is a retained artifact slot. Each linked body has
    /// already satisfied the same signature and write contract. Sequence
    /// costs within a body, then join the mutually exclusive alternatives.
    pub(in super::super) fn writer_alternatives(
        &mut self,
        args: &[Operand<'a>],
        slot: &Slot<'a>,
        call: &crate::draft16::CheckedCall,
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
            self.send_guard = Some(self.builder.writer_guard(
                selector,
                i,
                matches!(self.event, Some(Trigger::Tick(_))),
                self.source,
            )?);
            let Operand::Value(result) = self.invoke_text(call, origin, None, args, depth)? else {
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

    /// Bind the current selector versions in lexical scope before descending
    /// into arguments. A slot need not be the outer call or an immediate
    /// argument. No combination of implementations is selected here.
    pub(in super::super) fn bind_handler_slots(
        &mut self,
        scope: &mut Scope<'a>,
        slots: &Slots<'a>,
    ) {
        self.writers.clear();
        for (&name, slot) in slots {
            if *slot.signature.result == Kind::String {
                scope.insert(name, Operand::Writer(self.writers.len()));
                self.writers.push(slot.clone());
            }
        }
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
        self.begin_control_tree();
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
