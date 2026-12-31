//! Binding and assignment are checked once per occurrence. Only the
//! document owns retained slots, their initial values and staged writes.
use super::*;

type Result<T, E = SourceSemanticError> = std::result::Result<T, E>;

enum BindingSite {
    Local,
    Document(Option<PendingValue>),
}

impl<'a> Bindings<'a> {
    /// Resolve each operation from the checked statement, including when
    /// the receiving place is an indexed update or a replaceable function.
    pub(super) fn statement(
        &mut self,
        module: &'a Module,
        statement: &'a Statement,
        builder: &mut SemanticBuilder,
        program: &crate::draft16::Verified<'_>,
        emission: &mut Emission,
        syntax: &SyntaxNode,
        writes: &mut BTreeMap<u32, PendingValue>,
        initializer: Option<PendingValue>,
    ) -> Result<Option<Operand<'a>>, SourceSemanticError> {
        let syntax = statement.checked.source.as_ref().unwrap_or(syntax);
        let mut graph = Emitter {
            depth: 0,
            scope: &self.values,
            builder,
            program,
            syntax,
            emission,
        };
        if let Some(unit) = graph.provider_update(module, statement)? {
            static UNIT: Kind = Kind::Tuple(Vec::new());
            return Ok(Some(Operand::Value(unit, &UNIT, None)));
        }
        let (name, expr) = match &statement.form {
            Form::Evaluate(v) | Form::Destructure { value: v, .. } => (None, v),
            Form::Define {
                name,
                value,
                mutable,
                ..
            } => {
                if graph.emission.trigger.is_some() {
                    SemanticBuilder::check_activation_binding(*mutable, syntax)?;
                }
                (Some(name.as_str()), value)
            }
            Form::Assert(label, condition) => {
                let edge = graph.value(module, condition, &Kind::Bool, Destination::Operand)?;
                graph
                    .builder
                    .assert_condition(edge, format!("{label}!"), syntax)?;
                return Ok(None);
            }
            Form::Update {
                target,
                operator,
                value,
                checked,
            } => {
                let root = target.place_root().unwrap_or_default();
                let Some(&state) = self.states.get(root) else {
                    return Err(graph.error("an update without a retained owner"));
                };
                if let Some(trigger) = &graph.emission.trigger {
                    for name in &trigger.leaves {
                        SemanticBuilder::check_trigger_write(root, name, syntax)?;
                    }
                } else {
                    graph.builder.claim_ordinary_state(state, syntax)?;
                }
                if let Some(Operand::Selector(slot)) = self.values.get(root) {
                    let Expr::Name(key) = value else {
                        return Err(graph.error("expected a linked replacement"));
                    };
                    let pos = slot
                        .targets
                        .iter()
                        .position(|t| matches!(t, Target::Source(n, _) if Some(*n) == module.callable_origin(key)))
                        .ok_or_else(|| graph.error("invalid callback replacement"))?;
                    let edge = graph
                        .builder
                        .constant_exact(SchemaBody::Index, ValueDataDraft::Index(pos as u64 + 1));
                    writes.insert(state, edge);
                    let updated = Slot {
                        selected: edge,
                        targets: slot.targets.clone(),
                    };
                    self.values.insert(root, Operand::Selector(updated));
                    return Ok(None);
                }
                let Some(Operand::Value(current, kind, _)) = self.values.get(root).cloned() else {
                    return Err(graph.error("invalid state update"));
                };
                let current = if operator == "=" {
                    current
                } else {
                    graph.read_retained(root, current)?
                };
                let mut next = graph.updated_value(
                    module,
                    target,
                    operator,
                    value,
                    current,
                    kind,
                    checked.get().map(Box::as_ref),
                    statement.checked.get().map(|receiver| &receiver.kind),
                )?;
                if let Some(plan) = module.retained_intervals().get(root) {
                    next = graph.require_receiver(next, plan)?;
                    graph.emission.pending.remove(root);
                }
                for (name, plan) in module.retained_intervals() {
                    if self.states.contains_key(name.as_str()) && plan.depends_on(root) {
                        graph.emission.pending.insert(name.clone(), plan.clone());
                    }
                }
                let next = graph
                    .builder
                    .retained_storage(next, kind, Some(state), syntax)?;
                #[cfg(test)]
                if checked.get().is_some() {
                    crate::draft16::decision_probes::operation(checked, next.test_emission());
                }
                writes.insert(state, next);
                self.bind_edge(root, next, kind);
                return Ok(Some(Operand::Value(next, kind, None)));
            }
            _ => return Err(graph.error("an unresolved statement")),
        };
        let value = graph.receive_statement(
            module,
            statement,
            expr,
            &self.values,
            BindingSite::Document(initializer),
        )?;
        if let Some(name) = name {
            self.values.insert(name, value.clone());
        } else if matches!(statement.form, Form::Destructure { .. }) {
            let members = graph.tuple_bindings(module, statement, &value)?;
            self.values.extend(members);
        }
        Ok(Some(value))
    }
}

impl Emitter<'_> {
    fn receive_statement<'a>(
        &mut self,
        module: &'a Module,
        statement: &'a Statement,
        expr: &'a Expr,
        scope: &Scope<'a>,
        site: BindingSite,
    ) -> Result<Operand<'a>> {
        let checked = statement
            .checked
            .get()
            .ok_or_else(|| self.error("missing checked receiver"))?;
        if let Form::Define { timing, .. } = &statement.form {
            if let (Kind::Function(signature), Expr::Match(..)) = (&checked.kind, expr) {
                let selected = self.selected_callback(module, expr, signature)?;
                self.require_samples(timing.fresh_inputs(), self.syntax)?;
                return Ok(selected);
            }
            if let Some(target) = Operand::declared(module, statement, expr, scope, self.syntax)? {
                return Ok(target);
            }
        }
        let edge = match site {
            BindingSite::Document(Some(edge)) => edge,
            // A live interval must guard the retained slot after seeding.
            BindingSite::Document(None)
                if checked.witnesses.checks.interval.is_some()
                    && matches!(statement.form, Form::Define { mutable: true, .. }) =>
            {
                self.value(module, expr, &checked.kind, checked.site)?
            }
            _ => self.checked_value(module, expr, checked)?,
        };
        if let Form::Define { timing, .. } = &statement.form {
            self.require_samples(timing.fresh_inputs(), self.syntax)?;
        }
        // A new document binding captures a retained read at this occurrence.
        // A later write may replace the slot, but cannot change that read.
        let edge = if matches!(site, BindingSite::Document(_))
            && matches!(statement.form, Form::Define { .. })
        {
            self.builder.read_document_binding(edge, self.syntax)?
        } else {
            edge
        };
        #[cfg(test)]
        if matches!(statement.form, Form::Define { .. }) {
            crate::draft16::decision_probes::received(&statement.checked, edge.test_emission());
        }
        Ok(Operand::binding(edge, checked))
    }

    /// Projections are consumers of the statement result, never a second
    /// evaluation of the producer or a binding in the source namespace.
    pub(super) fn tuple_bindings<'a>(
        &mut self,
        module: &'a Module,
        statement: &'a Statement,
        tuple: &Operand<'a>,
    ) -> Result<Vec<(&'a str, Operand<'a>)>> {
        let Form::Destructure { names, .. } = &statement.form else {
            return Ok(Vec::new());
        };
        let Operand::Value(edge, kind, _) = tuple else {
            return Err(self.error("missing tuple producer"));
        };
        let kind = match *kind {
            Kind::Nominal { repr, .. } => repr.as_ref(),
            kind => kind,
        };
        let Kind::Tuple(fields) = kind else {
            return Err(self.error("missing tuple fields"));
        };
        self.emission
            .budget
            .charge(Expansion::Sites(names.len()))
            .ok_or_else(|| self.error("excessive tuple specialization"))?;
        let mut bindings = Vec::with_capacity(names.len());
        for (ordinal, (name, site)) in names.iter().enumerate() {
            let checked = site
                .get()
                .ok_or_else(|| self.error("missing checked tuple binding"))?;
            let syntax = site.source.as_ref().unwrap_or(self.syntax);
            let external = (self.depth == 0 && module.external_definitions.contains(name))
                .then_some(name.as_str());
            let mut member = self
                .builder
                .destructured_member(*edge, ordinal, syntax, external)?;
            if checked.site == Destination::Return {
                member = self.receive_edge(
                    module,
                    Operand::Value(member, &fields[ordinal], None),
                    &checked.kind,
                    checked.site,
                )?;
            }
            bindings.push((name.as_str(), Operand::binding(member, checked)));
        }
        Ok(bindings)
    }

    /// Function bodies and machine arms share one receiver and one
    /// implementation of local updates. Only the enclosing control block
    /// decides where a binding lives and which edge becomes its result.
    pub(super) fn lexical_statement<'a>(
        &mut self,
        module: &'a Module,
        stmt: &'a Statement,
        scope: &Scope<'a>,
    ) -> Result<(Option<&'a str>, Operand<'a>)> {
        let (expr, binding) = match &stmt.form {
            Form::Function(function, site) => {
                let literal = site
                    .get()
                    .ok_or_else(|| self.error("unchecked local function"))?;
                let target = Operand::lambda(module, literal, scope, self.syntax)?;
                return Ok((Some(&function.name), target));
            }
            Form::Evaluate(expr) | Form::Destructure { value: expr, .. } => (expr, None),
            Form::Define { name, value, .. } => (value, Some(name.as_str())),
            Form::Update {
                target,
                operator,
                value,
                checked,
            } => {
                let name = target
                    .place_root()
                    .ok_or_else(|| self.error("missing local place"))?;
                let Some(Operand::Value(current, kind, _)) = scope.get(name) else {
                    return Err(self.error("invalid local update"));
                };
                let edge = self.updated_value(
                    module,
                    target,
                    operator,
                    value,
                    *current,
                    kind,
                    checked.get().map(Box::as_ref),
                    stmt.checked.get().map(|receiver| &receiver.kind),
                )?;
                #[cfg(test)]
                if checked.get().is_some() {
                    crate::draft16::decision_probes::operation(checked, edge.test_emission());
                }
                return Ok((Some(name), Operand::Value(edge, kind, None)));
            }
            Form::Assert(label, expr) => {
                let edge = self.value(module, expr, &Kind::Bool, Destination::Operand)?;
                self.builder
                    .lexical_assertion(edge, label.clone(), self.syntax)?;
                return Ok((None, Operand::Value(edge, &Kind::Bool, None)));
            }
        };
        let value = self.receive_statement(module, stmt, expr, scope, BindingSite::Local)?;
        Ok((binding, value))
    }
}
