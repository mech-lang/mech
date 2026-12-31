//! Ordered observations, checks and writes on the active graph.
use super::*;

impl SemanticBuilder {
    /// Observation guards precede all declarations and can be shared
    /// between defaults and live code. Keep a guard in the live graph
    /// whenever any non-initializer edge still reads it.
    pub(super) fn project_observation_guards(
        &mut self,
        inputs: impl Iterator<Item = PendingValue>,
    ) {
        let Some(defaults) = &mut self.input_defaults else {
            return;
        };
        let mut guards = inputs
            .filter_map(|edge| match edge {
                PendingValue::Node(id) => Some(id as usize),
                _ => None,
            })
            .collect::<BTreeSet<_>>();
        if guards.is_empty() {
            return;
        }
        let mut retain = |edge| {
            if let PendingValue::Node(id) = edge {
                guards.remove(&(id as usize));
            }
        };
        for (i, node) in self.nodes.iter().enumerate() {
            if !defaults.nodes.contains(&i) {
                node.inputs.iter().copied().for_each(&mut retain);
            }
        }
        for state in &self.states {
            if !defaults.nodes.contains(&(state.producer_node as usize)) {
                retain(state.initializer);
            }
        }
        for (i, constraint) in self.constraints.iter().enumerate() {
            if !defaults.constraints.contains(&i) {
                retain(constraint.value);
            }
        }
        for output in &self.outputs {
            retain(output.source);
        }
        defaults.nodes.extend(guards);
    }

    pub(super) fn host_input_edge(
        &mut self,
        name: &str,
        schema: SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.input_schema_overrides.insert(name.to_owned(), schema);
        self.input_for_name(name.to_owned(), syntax)
    }

    pub(super) fn observation_edge(
        &mut self,
        name: &str,
        schema: SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let anchor = SourceSemanticAnchor::for_node(syntax);
        let index = u32::try_from(self.inputs.len())
            .map_err(|_| internal(anchor, "input identity exhausted".into()))?;
        if self.input_by_name.insert(name.to_owned(), index).is_some() {
            return Err(internal(anchor, format!("conflicting input {name}")));
        }
        self.inputs.push(PendingInput {
            name: name.into(),
            schema: schema.into(),
            anchor,
        });
        self.require_finite(PendingValue::Input(index), syntax)
    }

    pub(super) fn checked_take(
        &mut self,
        action: &crate::draft16::ProviderAccess,
        alias: &str,
        guard: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let kind = action.access.payload.as_ref().ok_or_else(|| {
            internal(
                SourceSemanticAnchor::for_node(syntax),
                "missing consuming reply schema".into(),
            )
        })?;
        let schema = Self::checked_payload_schema(kind, syntax)?;
        let request = action
            .request(alias, &self.provider_bases)
            .map_err(|message| internal(SourceSemanticAnchor::for_node(syntax), message))?;
        if request.intent != ResourceIntent::Consume {
            return Err(internal(
                SourceSemanticAnchor::for_node(syntax),
                "expected a checked consuming input".into(),
            ));
        }
        let label = format!("@{}/{}", request.context_name, request.path);
        guard.resolved()?;
        Ok(self.emit_bound_result(
            "resource/consume",
            vec![guard],
            schema.into(),
            Some(OperationContractDeclaration::consuming_resource()),
            Some(mech_core::ApplicationRequirement::Resource(request)),
            syntax,
            "resource",
            Some(label),
        ))
    }

    pub(super) fn checked_write(
        &mut self,
        action: &crate::draft16::ProviderAccess,
        alias: &str,
        payload: PendingValue,
        guard: Option<PendingValue>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let request = action
            .request(alias, &self.provider_bases)
            .map_err(|message| internal(SourceSemanticAnchor::for_node(syntax), message))?;
        if !matches!(
            request.intent,
            ResourceIntent::Send | ResourceIntent::Assign
        ) {
            return Err(internal(
                SourceSemanticAnchor::for_node(syntax),
                "a provider observation or take cannot be a deferred write".into(),
            ));
        }
        // Admission above checks the union of possible actions, including
        // inactive arms. Match each host binding to its own lexical use,
        // even when another name has the same provider and wire request.
        if !self.resource_writes.is_empty() {
            let target = format!("{alias}/{}", request.path);
            let key = if request.intent == ResourceIntent::Assign {
                format!("={target}")
            } else {
                target.clone()
            };
            if self.resource_writes.get(&key) != Some(&request) {
                return Err(SourceSemanticError::unbound_resource_send(&target, syntax));
            }
        }
        self.emit_resource_effect(
            &format!("@{}/{}", request.context_name, request.path),
            payload,
            syntax,
            request,
            guard,
        )
    }
}

impl<'g> Emitter<'g> {
    // Only a total, unconditional prefix may move a check to entry.
    // Ordered regions remove their local nodes on exit. An assertion
    // still in the active prefix dominates this use, including nested
    // controls. A sibling branch cannot inherit it.
    pub(super) fn require_samples(
        &mut self,
        required: &[mech_core::type_system::kind::Event],
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        use mech_core::type_system::kind::Event;
        if required.is_empty() {
            return Ok(());
        }
        for origin in required {
            let Some(trigger) = &mut self.emission.trigger else {
                return Err(self.error("protected sample outside its activation"));
            };
            let Some(point) = trigger.checks.get_mut(origin) else {
                return Err(self.error("unbound protected sample use"));
            };
            if *point == CheckPoint::Entry {
                continue;
            }
            if *point == CheckPoint::Pending
                && self.builder.total_argument_prefix(trigger.first_node)
                && self.emission.guard.is_none()
                && self.builder.control_depth == 1
            {
                *point = CheckPoint::Entry;
                continue;
            }
            let Event::Named { module, name } = origin else {
                return Err(self.error("protected sample without a producer"));
            };
            if let CheckPoint::Use(index) = *point
                && let Some(node) = self.builder.nodes.get(index)
                && let PendingNodeBody::LocalAssert(Some(id)) = &node.body
                && &id.0 == module
                && &id.1 == name
            {
                continue;
            }
            *point = CheckPoint::Use(self.builder.nodes.len());
            let condition = self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true));
            self.builder.lexical_check(
                condition,
                format!(":fresh({name})"),
                Some(Box::new((module.clone(), name.clone()))),
                syntax,
            )?;
        }
        Ok(())
    }

    pub(super) fn context<'v>(
        &self,
        module: &'v Module,
        name: &'v str,
    ) -> Result<Operand<'v>, SourceSemanticError>
    where
        'g: 'v,
    {
        if let Some(value @ Operand::Context { .. }) = self.scope.get(name).cloned() {
            return Ok(value);
        }
        if self.depth == 0
            && let Some(provider) = module.context_provider(name)
        {
            return Ok(Operand::Context { provider, name });
        }
        Err(self.error(format!("missing checked context parameter {name}")))
    }

    /// A typed path is resolved in the callee. Its context and any sampled
    /// input edge come from the caller. Only observations can reuse a sample.
    pub(super) fn port_value<'a>(
        &mut self,
        module: &Module,
        path: &str,
        plan: Option<&'a crate::draft16::CheckedRead>,
    ) -> Result<(PendingValue, &'a Kind), SourceSemanticError> {
        let plan = plan.ok_or_else(|| self.error("missing checked provider input"))?;
        let (key, field) = path
            .split_once('/')
            .ok_or_else(|| self.error("missing provider path"))?;
        let Operand::Context { provider, name } = self.context(module, key)? else {
            unreachable!()
        };
        let edge = match plan.action {
            ProviderAction::Sample => {
                let sample = match self.scope.get(path) {
                    Some(Operand::Value(edge, kind, _)) if **kind == plan.kind => *edge,
                    None if self.depth == 0 => {
                        *self.emission.samples.get(path).ok_or_else(|| {
                            self.error(format!("missing checked observation {path}"))
                        })?
                    }
                    _ => return Err(self.error(format!("inconsistent observation {path}"))),
                };
                self.observed_value(provider, field, sample)?
            }
            ProviderAction::Take => self.take_value(provider, name, field, &plan.kind)?,
            _ => return Err(self.error("expected a checked provider input")),
        };
        let edge = if let Some(source) = &plan.validate_from {
            self.store_member(module, edge, source, &plan.kind, Destination::Assignment)?
        } else {
            edge
        };
        Ok((edge, &plan.kind))
    }

    pub(super) fn take_value(
        &mut self,
        provider: &str,
        name: &str,
        path: &str,
        kind: &Kind,
    ) -> Result<PendingValue, SourceSemanticError> {
        let site = self.effect_site(provider, path, ":consume", ResourceIntent::Consume, kind)?;
        let guard = self.emission.guard.unwrap_or_else(|| {
            self.builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true))
        });
        let guard = self.triggered(guard)?;
        self.builder
            .checked_take(&self.emission.requirements[site], name, guard, self.syntax)
    }

    pub(super) fn observed_value(
        &mut self,
        provider: &str,
        path: &str,
        sample: PendingValue,
    ) -> Result<PendingValue, SourceSemanticError> {
        if self.emission.requirements.iter().any(|action| {
            action.protocol == ProviderAction::Assign
                && action.provider == provider
                && action.access.path == path
        }) {
            return self
                .builder
                .current_observation(provider, path, sample, self.syntax);
        }
        Ok(sample)
    }

    pub(super) fn provider_update(
        &mut self,
        module: &Module,
        statement: &Statement,
    ) -> Result<Option<PendingValue>, SourceSemanticError> {
        let Form::Update { value, .. } = &statement.form else {
            return Ok(None);
        };
        let Some(checked) = statement.checked.get() else {
            return Ok(None);
        };
        let Some(write) = &checked.write else {
            return Ok(None);
        };
        let payload = self.checked_value(module, value, checked)?;
        let Operand::Context { provider, name } = self.context(module, &write.context)? else {
            unreachable!()
        };
        let edge = self.stage_write(
            provider,
            name,
            &write.path,
            &write.operation,
            write.intent,
            &checked.kind,
            payload,
        )?;
        #[cfg(test)]
        {
            // A deferred send returns the unit constant. Trace the ordered
            // effect itself, including the guard and payload assembled above.
            let index = self.builder.nodes.len() - 1;
            crate::draft16::decision_probes::received(
                &statement.checked,
                crate::draft16::decision_probes::Phase::Emit(Some(index.try_into().unwrap())),
            );
        }
        Ok(Some(edge))
    }

    pub(super) fn stage_write(
        &mut self,
        provider: &str,
        name: &str,
        path: &str,
        operation: &str,
        intent: ResourceIntent,
        kind: &Kind,
        payload: PendingValue,
    ) -> Result<PendingValue, SourceSemanticError> {
        let site = self.effect_site(provider, path, operation, intent, kind)?;
        let payload = self.triggered(payload)?;
        self.builder.checked_write(
            &self.emission.requirements[site],
            name,
            payload,
            self.emission.guard,
            self.syntax,
        )
    }

    pub(super) fn triggered(
        &mut self,
        value: PendingValue,
    ) -> Result<PendingValue, SourceSemanticError> {
        if let Some(trigger) = &self.emission.trigger
            && !trigger.dispatched
        {
            self.builder
                .event_value(&trigger.name, trigger.edge, value, self.syntax)
        } else {
            Ok(value)
        }
    }

    pub(super) fn effect_site(
        &mut self,
        provider: &str,
        path: &str,
        operation: &str,
        intent: ResourceIntent,
        kind: &Kind,
    ) -> Result<usize, SourceSemanticError> {
        let site = self
            .emission
            .requirements
            .iter()
            .position(|r| r.matches_port(provider, path, operation, intent, kind))
            .ok_or_else(|| {
                self.error(format!(
                    "no checked {intent:?} for {provider}/{path} with {kind:?}"
                ))
            })?;
        self.emission.used.insert(site);
        self.emission.writes = self.emission.writes.sequence(Bound::Finite(1));
        Ok(site)
    }
}
