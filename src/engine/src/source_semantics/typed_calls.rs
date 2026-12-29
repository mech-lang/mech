//! Specialize checked, straight-line expressions into the ordinary source graph.
//! Contexts and callees remain compile-time references. Fixed-scale arithmetic
//! and deferred sends use the same operations as unannotated source.
use super::*;
use crate::draft16::{
    Body, Bound, CheckedOperation, Destination, Dispatch, Expr, Form, Kind, Module, NumericKind,
    Program, Repr, Size, Statement,
};
use mech_core::{ExecutionResourceRequest, ResourceDelivery, ResourceIntent};

#[derive(Clone, Copy)]
enum Operand<'a> {
    Value(PendingValue),
    Numeric(PendingValue, &'a Kind),
    Function(&'a str, Option<&'a crate::draft16::Signature>),
    Lambda(&'a Module, &'a crate::draft16::CheckedLambda),
    Selector(&'a tick::Slot<'a>),
    Context { provider: &'a str, name: &'a str },
}

impl<'a> Operand<'a> {
    fn function(target: &'a crate::draft16::SelectedFunction) -> Self {
        Self::Function(&target.origin, Some(&target.signature))
    }

    // The checker only supplies a target for an immutable closed binding.
    // Neither the presence of a handler nor a call's result type can turn
    // such a binding into a replaceable host selector.
    fn bound(statement: &'a Statement) -> Option<Self> {
        statement
            .checked
            .get()?
            .function
            .as_deref()
            .map(Self::function)
    }
}

#[path = "typed_scalar.rs"]
mod scalar;
use scalar::{Locals, Scalar, Scalars};

#[path = "typed_aggregates.rs"]
pub(super) mod aggregates;
#[path = "typed_events.rs"]
mod events;
#[path = "typed_tick.rs"]
mod tick;

type Scope<'a> = BTreeMap<&'a str, Operand<'a>>;

/// Compiler evidence for the active entry. Physical resource nodes remain
/// ordinary graph operations. Calls share the specialization budget.
struct Emission {
    remaining: usize,
    requirements: Vec<crate::draft16::ProviderAccess>,
    used: BTreeSet<usize>,
    writes: Bound,
    guard: Option<PendingValue>,
    trigger: Option<Trigger>,
}

#[derive(Clone)]
enum Trigger {
    Tick(PendingValue),
    Observation(String, PendingValue),
}

impl Emission {
    fn new() -> Self {
        Self {
            remaining: numeric_emission::SPECIALIZATION_BUDGET,
            requirements: Vec::new(),
            used: BTreeSet::new(),
            writes: Bound::ZERO,
            guard: None,
            trigger: None,
        }
    }
}

struct Inliner<'a, 'd> {
    modules: &'a crate::draft16::Verified<'a>,
    builder: SemanticBuilder,
    source: &'d SyntaxNode,
    emission: Emission,
    state_units: BTreeMap<String, [u8; 32]>,
    retained: BTreeMap<String, u32>,
}

fn terminal(provider: &str) -> Option<(&'static str, &'static str)> {
    match provider {
        "cli/stdout" | "cli://stdout" | "cli://cli/stdout" => Some(("cli://cli/stdout", "stdout")),
        "cli/stderr" | "cli://stderr" | "cli://cli/stderr" => Some(("cli://cli/stderr", "stderr")),
        _ => None,
    }
}

impl CanonicalSourceFrontend {
    /// Lower only already checked and linked implementations. The retained
    /// document supplies the owner and diagnostic anchor, never source text.
    pub fn compile_checked_calls(
        &self,
        document: &DocumentSyntax,
        program: &Program,
        entry: &str,
        catalog: Arc<mech_core::FunctionCatalog>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_checked_graph(document, program, entry, catalog, Default::default())
    }

    pub fn compile_checked_graph(
        &self,
        document: &DocumentSyntax,
        program: &Program,
        entry: &str,
        catalog: Arc<mech_core::FunctionCatalog>,
        options: crate::draft16::Optimizations,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        let source = document.syntax();
        let anchor = SourceSemanticAnchor::for_node(source);
        let verified = program.verify_checked(|site, message| {
            internal(
                site.map(SourceSemanticAnchor::for_node).unwrap_or(anchor),
                message,
            )
        })?;
        let mut inliner = Inliner {
            modules: &verified,
            builder: SemanticBuilder::with_function_catalog(anchor, catalog)?,
            source,
            emission: Emission::new(),
            state_units: BTreeMap::new(),
            retained: BTreeMap::new(),
        };
        let module = program
            .module(entry)
            .ok_or_else(|| inliner.unsupported("unlinked entry"))?;
        // Retain declarations at their defining document, including those
        // reached only through a dependency or re-export.
        inliner
            .builder
            .declaration_schemas
            .extend(program.declarations().cloned());
        if module.handlers.len() == 1
            && module.has_handler("tick")
            && module
                .handler_requirements("tick")
                .unwrap_or_default()
                .iter()
                .all(|a| {
                    a.access.operation == ":write"
                        || (a.access.operation == ":read"
                            && matches!(a.access.payload, Some(Kind::Numeric(_))))
                })
        {
            return inliner.tick(document, module);
        }
        if !module.handlers.is_empty() {
            return inliner.events(document, module, options);
        }
        let body = module
            .straight_line_entry()
            .ok_or_else(|| inliner.unsupported("reactive handlers"))?;
        if module
            .requirements()
            .iter()
            .any(|a| a.access.operation == ":read")
        {
            return Err(inliner.unsupported("an unbound source observation"));
        }
        inliner.begin_effects(module.requirements(), None)?;
        let final_operand = inliner.globals(module, body)?;
        let (last, result_key) = match final_operand {
            Some(Operand::Numeric(last, kind)) => (last, inliner.output_identity(kind)?),
            Some(Operand::Value(last)) => (last, None),
            _ => return Err(inliner.unsupported("no concrete result")),
        };
        inliner.finish_effects(module, module.writes())?;
        let result = inliner.builder.publish_program_result(last, source, true);
        let mut private_states = BTreeMap::new();
        for (name, id) in inliner.retained {
            if module
                .storage_kind(&name)
                .is_some_and(Kind::has_nominal_payload)
            {
                private_states.insert(
                    id,
                    inliner
                        .state_units
                        .remove(&name)
                        .ok_or_else(|| internal(anchor, "missing nominal state key".to_owned()))?,
                );
                continue;
            }
            inliner
                .builder
                .publish_interactive_binding(&name, PendingValue::State(id), source);
        }
        inliner.builder.order_document_state_writers();
        let mut graph = inliner.builder.finish()?;
        graph.state_units = inliner.state_units;
        graph.private_states = private_states;
        if let Some(key) = result_key {
            graph.output_keys.insert(result.output, key);
        }
        graph.document_owner = Some(document.scope_id());
        graph.document_outputs = Box::new([result]);
        Ok(graph)
    }
}

impl<'a> Inliner<'a, '_> {
    /// The producer's physical value continues through the graph, including
    /// normal argument binding. Apply privacy only on its public projection.
    fn output_identity(
        &self,
        kind: &Kind,
    ) -> Result<Option<SemanticIdentity>, SourceSemanticError> {
        if kind.affine() {
            return Err(self.unsupported("export of an affine owner without a transfer boundary"));
        }
        Ok(aggregates::storage_key(kind).map(|key| {
            if kind.has_nominal_payload() {
                SemanticIdentity::Opaque(key)
            } else {
                SemanticIdentity::Public(key)
            }
        }))
    }

    /// A receiver describes the initializer. A retained binding can have
    /// different extents in later turns, even when it starts empty.
    fn binding_kind(
        &self,
        module: &'a Module,
        statement: &'a Statement,
    ) -> Result<&'a Kind, SourceSemanticError> {
        let Form::Define { name, mutable, .. } = &statement.form else {
            return Err(self.unsupported("a non-declaration used as an initializer"));
        };
        if *mutable {
            module.storage_kind(name)
        } else {
            statement.checked.get().map(|receiver| &receiver.kind)
        }
        .ok_or_else(|| self.unsupported("an unresolved binding"))
    }

    fn unsupported(&self, cause: &str) -> SourceSemanticError {
        SourceSemanticError {
            code: "source-semantics/unsupported-checked-call",
            message: format!("cannot specialize checked calls with {cause}"),
            anchor: self.builder.anchor,
        }
    }

    fn begin_effects(
        &mut self,
        requirements: &[crate::draft16::ProviderAccess],
        trigger: Option<Trigger>,
    ) -> Result<(), SourceSemanticError> {
        self.emission.requirements.clear();
        self.emission.used.clear();
        self.emission.writes = Bound::ZERO;
        self.emission.trigger = trigger;
        for action in requirements {
            if action.access.operation == ":read" && !action.assignment {
                continue;
            }
            if action.assignment
                || action.access.operation != ":write"
                || action.access.payload.is_none()
            {
                return Err(self.unsupported("an unsupported or untyped provider operation"));
            }
            self.emission.requirements.push(action.clone());
        }
        Ok(())
    }

    /// A dormant target cannot discharge the public grant obligation.
    /// A disabled site contributes a typed requirement but no live intent.
    fn finish_effects(&mut self, module: &Module, limit: Bound) -> Result<(), SourceSemanticError> {
        if self.emission.writes > limit {
            return Err(self.unsupported("more sends than the checked write bound"));
        }
        for (site, action) in self.emission.requirements.iter().enumerate() {
            if self.emission.used.contains(&site) {
                continue;
            }
            let provider = action.provider.as_str();
            let alias = module
                .context_for_provider(provider)
                .ok_or_else(|| self.unsupported("a writer without a resolved provider"))?;
            let kind = action.access.payload.as_ref().unwrap();
            let schema = SemanticBuilder::checked_payload_schema(kind, self.source)?;
            let payload = self.builder.inactive_edge(&schema, self.source)?;
            let disabled = self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(false));
            self.builder.checked_send(
                provider,
                alias,
                &action.access.path,
                payload,
                Some(disabled),
                self.source,
            )?;
        }
        self.emission.trigger = None;
        Ok(())
    }

    /// The checked receiver and source extent determine the value for every
    /// ordinary binding, including text and calls with provider effects.
    fn globals(
        &mut self,
        module: &'a Module,
        statements: &'a [Statement],
    ) -> Result<Option<Operand<'a>>, SourceSemanticError> {
        let mut scope = Scope::new();
        let mut locals = Locals::new();
        let slots = BTreeMap::new();
        let mut last = None;
        for stmt in statements {
            if let Form::Update {
                target,
                operator,
                value,
                checked,
            } = &stmt.form
            {
                if let Some(updated) = self.update_numeric_place(
                    module,
                    &mut scope,
                    &mut locals,
                    target,
                    operator,
                    value,
                    checked.get().map(Box::as_ref),
                )? {
                    last = Some(updated);
                    continue;
                }
                let mut graph = Scalars {
                    depth: 0,
                    aggregates: Some(&scope),
                    program: self.modules,
                    builder: &mut self.builder,
                    emission: &mut self.emission,
                    syntax: stmt.checked.source.as_ref().unwrap_or(self.source),
                };
                if graph.provider_update(module, &locals, stmt, &slots)? {
                    continue;
                }
                return Err(self.unsupported("an unresolved store"));
            }
            let (name, value, mutable) = match &stmt.form {
                Form::Define {
                    name,
                    value,
                    mutable,
                    ..
                } => (Some(name.as_str()), value, *mutable),
                Form::Evaluate(value) => (None, value, false),
                _ => return Err(self.unsupported("an unresolved top-level statement")),
            };
            let receiver = stmt
                .checked
                .get()
                .ok_or_else(|| self.unsupported("missing binding decision"))?;
            let kind = &receiver.kind;
            let operand = if let Some(f) = Operand::bound(stmt) {
                f
            } else if let Expr::Lambda(_, _, site) = value {
                Operand::Lambda(
                    module,
                    site.get()
                        .ok_or_else(|| self.unsupported("unchecked lambda"))?,
                )
            } else if let Expr::Kind(kind) = value {
                Operand::Value(self.reified(kind)?)
            } else if matches!(kind, Kind::Meta(_))
                && let Expr::Name(key) = value
            {
                *scope
                    .get(key.as_str())
                    .ok_or_else(|| self.unsupported("unresolved kind value"))?
            } else {
                let mut edge =
                    self.initial_value(module, &scope, &locals, value, receiver, &slots)?;
                if mutable && let Some(name) = name {
                    edge = self.retained_value(name, edge, kind)?;
                    let PendingValue::State(id) = edge else {
                        unreachable!()
                    };
                    self.retained.insert(name.to_owned(), id);
                    if let Some(key) = aggregates::storage_key(kind) {
                        self.state_units.insert(name.to_owned(), key);
                    }
                }
                if let Some(name) = name
                    && let Some(scalar) = Scalar::binding(edge, receiver)
                {
                    locals.insert(name, scalar);
                }
                Operand::Numeric(edge, kind)
            };
            if let Some(name) = name {
                scope.insert(name, operand);
            }
            last = Some(operand);
        }
        Ok(last)
    }

    fn reified(&mut self, kind: &Kind) -> Result<PendingValue, SourceSemanticError> {
        let Some(scalar) = (match kind {
            Kind::String => Some(BuiltinScalarKind::String),
            Kind::Bool => Some(BuiltinScalarKind::Bool),
            Kind::Numeric(k) if k.unit.is_scalar() && k.interval.is_none() => k.repr.builtin(),
            _ => None,
        }) else {
            return Err(self.unsupported("kind has no closed scalar identity"));
        };
        let data = SemanticBuilder::reified_data(
            KindExpr::Named(scalar.kind_id()),
            Box::new([]),
            self.source,
        )?;
        Ok(self.builder.constant_exact(SchemaBody::ReifiedType, data))
    }
}

impl SemanticBuilder {
    fn checked_send(
        &mut self,
        provider: &str,
        alias: &str,
        path: &str,
        payload: PendingValue,
        guard: Option<PendingValue>,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        let (uri, name) = terminal(provider).unwrap_or((provider, alias.trim_start_matches('@')));
        self.emit_resource_effect(
            &format!("@{name}/{path}"),
            payload,
            syntax,
            if guard.is_some() {
                "resource/send-if"
            } else {
                "resource/send"
            },
            ExecutionResourceRequest {
                base_uri: uri.into(),
                path: path.into(),
                context_name: name.into(),
                operation: "write".into(),
                intent: ResourceIntent::Send,
                delivery: ResourceDelivery::Snapshot,
            },
            guard,
        )?;
        Ok(())
    }
}

impl<'g> Scalars<'g> {
    fn context<'v>(
        &self,
        module: &'v Module,
        name: &'v str,
    ) -> Result<Operand<'v>, SourceSemanticError>
    where
        'g: 'v,
    {
        if let Some(&value @ Operand::Context { .. }) = self.aggregates.and_then(|s| s.get(name)) {
            return Ok(value);
        }
        if self.depth == 0
            && let Some(provider) = module.context_provider(name)
        {
            return Ok(Operand::Context { provider, name });
        }
        Err(self.error(format!("missing checked context parameter {name}")))
    }

    fn provider_update(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        statement: &Statement,
        slots: &tick::Slots<'_>,
    ) -> Result<bool, SourceSemanticError> {
        let Form::Update {
            target: Expr::Name(target),
            operator,
            value,
            ..
        } = &statement.form
        else {
            return Ok(false);
        };
        if operator != "<-" {
            return Ok(false);
        }
        let (context, path) = target
            .split_once('/')
            .ok_or_else(|| self.error("invalid provider path"))?;
        let checked = statement
            .checked
            .get()
            .ok_or_else(|| self.error("unchecked send payload"))?;
        let payload = self.checked_value(module, locals, value, checked, slots)?;
        let Operand::Context { provider, name } = self.context(module, context)? else {
            unreachable!()
        };
        let site = self
            .emission
            .requirements
            .iter()
            .position(|r| {
                r.provider == provider
                    && r.access.path == path
                    && r.access.payload.as_ref() == Some(&checked.kind)
            })
            .ok_or_else(|| {
                self.error(format!(
                    "no checked send for {provider}/{path} with {:?}",
                    checked.kind
                ))
            })?;
        let name = name.to_owned();
        let provider = self.emission.requirements[site].provider.as_str();
        let guard = self.emission.guard;
        let payload = match &self.emission.trigger {
            Some(Trigger::Observation(event, trigger)) => {
                self.builder
                    .event_value(event, *trigger, payload, false, self.syntax)?
            }
            Some(Trigger::Tick(trigger)) => {
                self.builder
                    .event_value("tick", *trigger, payload, false, self.syntax)?
            }
            _ => payload,
        };
        self.builder
            .checked_send(provider, &name, path, payload, guard, self.syntax)?;
        self.emission.used.insert(site);
        self.emission.writes = self.emission.writes.sequence(Bound::Finite(1));
        Ok(true)
    }
}
