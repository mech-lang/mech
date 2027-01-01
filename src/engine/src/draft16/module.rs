use super::*;
use crate::source_semantics::{Declarations, ImportedContext, Role, recursive};
use mech_syntax::document::{AstNode, ExportDeclarationSyntax};

type ContextActuals = BTreeMap<(String, String), BTreeSet<String>>;

// Resolve imported provider payloads after binding all value-position
// annotations. A lexical grant alone must never request a sample.
struct ProviderView {
    name: String,
    base: String,
    access: Vec<Access>,
    site: mech_syntax::document::SyntaxNode,
}

type ReadResolver<'a> =
    dyn FnMut(&str, &str) -> Result<Option<(String, mech_core::SchemaDraft)>> + 'a;

fn bracketed(text: &str) -> Option<&str> {
    text.strip_prefix('<')?.strip_suffix('>')
}

// For a chain of direct aliases, a missing declaration and a dependency
// cycle have different diagnostics. Inspect the retained reference on a
// stalled pass, never the text of a diagnostic from a prior pass.
fn alias_reference(node: &mech_syntax::document::SyntaxNode) -> Option<String> {
    use mech_syntax::document::{KindDefineSyntax, KindValueSyntax};
    let declaration = KindDefineSyntax::cast(node.clone())?;
    if declaration.is_nominal() {
        return None;
    }
    let kind = declaration.annotation()?.kind()?.kind()?;
    let KindValueSyntax::Scalar(scalar) = kind.value()? else {
        return None;
    };
    if scalar.constraint().is_some() {
        return None;
    }
    scalar.name()?.syntax().text().ok()
}

fn alias_error(
    first: &str,
    pending: &BTreeMap<&str, &mech_syntax::document::SyntaxNode>,
    kinds: &Kinds,
) -> Option<CheckError> {
    let mut key = first.to_owned();
    let mut seen = BTreeSet::new();
    loop {
        let node = *pending.get(key.as_str())?;
        if !seen.insert(key.clone()) {
            return Some(
                CheckError::new(
                    "source-semantics/cyclic-kind-declaration",
                    format!("kind {key} participates in a declaration cycle"),
                )
                .at(node),
            );
        }
        key = alias_reference(node)?;
        if !pending.contains_key(key.as_str()) {
            return kinds.lookup(&key).is_err().then(|| {
                CheckError::new(
                    "source-semantics/unsupported-kind-annotation",
                    format!("unknown kind '{key}'"),
                )
                .at(node)
            });
        }
    }
}

impl Module {
    /// A constraint guards a result and never creates one. A handler
    /// can publish the activation tuple even without a data expression.
    pub(crate) fn has_executable_body(&self) -> bool {
        !self.handlers.is_empty()
            || self
                .globals
                .iter()
                .any(|s| !matches!(s.form, Form::Assert(..)))
    }

    /// Validate the spelling before looking up any provider schema.
    /// The producer interface remains responsible for the exported role.
    pub fn check_selector_alias(item: &str, alias: &str) -> Result<()> {
        if bracketed(alias).is_some() != bracketed(item).is_some() {
            return Err(format!("selector role mismatch for {alias}"));
        }
        Ok(())
    }

    pub(crate) fn empty(
        name: &str,
        source: &mech_syntax::document::SyntaxNode,
        catalog: crate::source_semantics::CatalogScope,
    ) -> Result<Self> {
        identifier(name)?;
        Ok(Self {
            name: name.into(),
            writers: Default::default(),
            solving: false,
            source: source.clone(),
            ordered: None,
            fences: Vec::new(),
            inlines: BTreeMap::new(),
            declaration_preparation: false,
            ieee_intermediates: false,
            host_inputs: Vec::new(),
            prior_inputs: BTreeMap::new(),
            host_schemas: BTreeMap::new(),
            detached_observations: BTreeMap::new(),
            open_document: false,
            infer_peer_inputs: false,
            declared_inputs: BTreeMap::new(),
            host_input_sites: BTreeSet::new(),
            input_occurrences: BTreeMap::new(),
            value_imports: BTreeMap::new(),
            external_definitions: BTreeSet::new(),
            resolved_writes: None,
            planning_reads: None,
            kinds: Kinds::new(name),
            observation_bindings: BTreeSet::new(),
            types: Default::default(),
            machines: Default::default(),
            machine_values: Default::default(),
            declarations: vec![],
            imported_enum_qualifiers: Default::default(),
            exports: Interface {
                version: Interface::VERSION,
                module: name.into(),
                kinds: BTreeMap::new(),
                values: BTreeMap::new(),
            },
            functions: BTreeMap::new(),
            recursive: BTreeSet::new(),
            instances: Default::default(),
            symbols: BTreeMap::new(),
            dependencies: BTreeMap::new(),
            specializations: vec![],
            selections: vec![],
            locations: BTreeMap::new(),
            catalog,
            builtins: BTreeMap::new(),
            handlers: Vec::new(),
            handler_contracts: Vec::new(),
            schedule: vec![],
            #[cfg(test)]
            instance: Arc::new(()),
            contexts: BTreeMap::new(),
            read_schemas: BTreeMap::new(),
            requirements: vec![],
            global_count: 0,
            global_observations: vec![],
            globals: vec![],
            constants: BTreeMap::new(),
            constant_sources: BTreeMap::new(),
            checked: State::default(),
            writes: Bound::ZERO,
        })
    }

    pub(crate) fn ordered_root(&mut self, previous: Option<&Module>) -> Result<()> {
        let mut values = Declarations::default();
        let mut ordinal = 0;
        if let Some(prior) = previous {
            let root = prior
                .ordered
                .as_ref()
                .ok_or("missing ordered predecessor")?;
            values.clone_from(&root.values);
            ordinal = root
                .ordinal
                .checked_add(1)
                .ok_or("too many ordered roots")?;
            self.constant_sources.clone_from(&prior.constant_sources);
            // Retain lexical names for duplicate diagnostics, but only
            // continue data and owner versions into the next root. Callable
            // aliases and selectors belong to their declaring document.
            self.checked.bindings.extend(
                prior
                    .checked
                    .bindings
                    .iter()
                    .filter(|(name, binding)| {
                        !prior.value_imports.contains_key(*name)
                            && !prior.host_schemas.contains_key(*name)
                            && !matches!(binding.value.kind, Kind::Function(_))
                    })
                    .map(|(name, binding)| (name.clone(), binding.clone())),
            );
            self.checked
                .retained_intervals
                .clone_from(&prior.checked.retained_intervals);
        }
        self.ordered = Some(OrderedRoot {
            values,
            ordinal,
            previous: previous.map(|prior| OrderedOwner {
                name: Arc::from(prior.name.as_str()),
                instances: Arc::clone(&prior.instances),
            }),
        });
        Ok(())
    }

    pub(crate) fn matches_source(&self, source: &mech_syntax::document::SyntaxNode) -> bool {
        let recorded = self.source.source();
        let supplied = source.source();
        let same_tree = Arc::ptr_eq(self.source.green(), source.green());
        // Only parser-backed roots can establish equivalent trees by text.
        // Hosts can pair a different tree with the same source snapshot.
        let both_parsed = self.source.has_clean_parse() && source.has_clean_parse();
        recorded.document() == supplied.document()
            && recorded.revision() == supplied.revision()
            && self.source.range() == source.range()
            && (same_tree || (both_parsed && self.ordered.is_none()))
            && ((same_tree && both_parsed)
                || recorded
                    .chunks()
                    .flat_map(str::bytes)
                    .eq(supplied.chunks().flat_map(str::bytes)))
    }

    pub(crate) fn follows(&self, previous: Option<&Module>) -> bool {
        self.ordered
            .as_ref()
            .is_some_and(|root| match (&root.previous, previous) {
                (None, None) => root.ordinal == 0,
                (Some(owner), Some(prior)) => {
                    owner.name.as_ref() == prior.name
                        && Arc::ptr_eq(&owner.instances, &prior.instances)
                        && prior
                            .ordered
                            .as_ref()
                            .is_some_and(|p| p.ordinal.checked_add(1) == Some(root.ordinal))
                }
                _ => false,
            })
    }

    pub(crate) fn collect(
        self,
        members: impl Iterator<Item = crate::source_semantics::RetainedMember>,
        linked: LinkedModuleImports<'_>,
        providers: &BTreeMap<String, ImportedContext>,
        mut declarations: Declarations,
        mut enums: crate::source_semantics::PendingEnums<'_>,
        resolve: &mut ReadResolver<'_>,
        actuals: Option<&ContextActuals>,
        resolve_machines: impl FnOnce(&mut Self) -> CheckResult<()>,
    ) -> CheckResult<Self> {
        use crate::source_semantics::RetainedMember;
        use syntax::Form;
        let name = self.name.clone();
        #[cfg(test)]
        super::decision_probes::collecting(&self);
        // An embedding can supply the same decoded interface more than once.
        // Reject conflicting contracts before looking up any individual item.
        let mut interfaces = BTreeMap::new();
        let mut files = linked.imports.files.into_iter();
        let mut nested = linked.nested.into_iter();
        for interface in linked.imports.named {
            let key = interface.module.as_str();
            if let Some(previous) = interfaces.insert(key, interface)
                && previous != interface
            {
                return Err(format!("conflicting interfaces for {key}").into());
            }
        }
        let mut m = self;
        for key in enums.names() {
            m.kinds.reserve_name(key);
        }
        let mut kinds = vec![];
        let mut imported_views = Vec::new();
        let mut contexts = vec![];
        let mut handlers = Vec::new();
        let mut globals = vec![];
        let mut functions = vec![];
        let mut calls = BTreeMap::new();
        for member in members {
            let node = match member {
                RetainedMember::Executable(node) => {
                    declarations
                        .bind_values(&node)
                        .map_err(|error| CheckError::declaration(error, &name, &node))?;
                    globals.push(
                        syntax::retained::statement(&node)
                            .map_err(|error| CheckError::from(error).at(&node))?,
                    );
                    continue;
                }
                RetainedMember::Declaration(node) => node,
            };
            if node.kind() == mech_syntax::document::SyntaxKind::ImportDeclaration {
                let file = files.next().ok_or("unresolved file import")?;
                m.import_resolved(file, &node, &mut declarations)
                    .map_err(|error| error.at(&node))?;
                continue;
            }
            let stmt = syntax::retained::statement(&node)?;
            let line = stmt.line;
            match stmt.form {
                Form::Import(body) => m
                    .import(
                        &body,
                        &interfaces,
                        &mut nested,
                        &mut declarations,
                        providers,
                        &mut imported_views,
                    )
                    .map_err(|e| CheckError::declaration(e, &name, &node))?,
                Form::Export(s) => {
                    let site =
                        ExportDeclarationSyntax::cast(node).ok_or("missing export declaration")?;
                    m.selections.push((s, site));
                }
                Form::Handler {
                    trigger,
                    statements,
                } => {
                    handlers.push((trigger, globals.len(), stmt.node, statements));
                }
                Form::Kind {
                    name: lhs,
                    value,
                    nominal,
                } => {
                    let key = m
                        .kinds
                        .reserve_declaration(&lhs)
                        .map_err(|e| CheckError::declaration(e, &name, &node))?;
                    declarations
                        .bind(&key, Role::Kind, None, &stmt.node)
                        .map_err(|e| CheckError::declaration(e, &name, &node))?;
                    kinds.push((key, lhs, value, nominal, stmt.node, line));
                }
                Form::Function(f) => {
                    declarations
                        .bind_function(&stmt.node)
                        .map_err(|e| CheckError::declaration(e, &name, &node))?;
                    functions.push((f, line, stmt.node));
                }
                Form::Context {
                    name,
                    provider,
                    view,
                } => contexts.push((name, provider, view, stmt.node)),
                _ => return Err(format!("{name}:{line}: expected a declaration").into()),
            }
        }
        if nested.next().is_some() {
            return Err("nested import does not belong to this document".into());
        }
        if files.next().is_some() {
            return Err("file import does not belong to this document".into());
        }
        // Resolve temporal clauses only after collecting the entire event scope.
        // A local activation named tick shadows the reserved fallback.
        // Share a producer identity only across immutable direct references.
        // Keep the source name on the trigger itself for disjunction labels.
        let aliases = globals
            .iter()
            .filter_map(|statement| match &statement.form {
                Form::Define {
                    name,
                    mutable: false,
                    value,
                    ..
                } => Self::direct_reference(value).map(|source| (name.as_str(), source)),
                _ => None,
            })
            .collect::<BTreeMap<_, _>>();
        for (event, node) in handlers.iter().flat_map(|(trigger, ..)| trigger.leaves()) {
            use mech_core::type_system::turn::temporal::Event;
            if m.kinds.bound_event(event).is_some()
                || (event == "tick" && !declarations.declares_value(event))
            {
                continue;
            }
            let mut path = BTreeSet::new();
            let mut root = event;
            while let Some(source) = aliases.get(root) {
                if !path.insert(root) {
                    return Err(CheckError::from("cyclic activation alias").at(node));
                }
                root = source;
            }
            let producer = m
                .kinds
                .bound_event(root)
                .cloned()
                .unwrap_or_else(|| Event::Named {
                    module: name.clone(),
                    name: root.to_owned(),
                });
            for alias in path.into_iter().chain([root]) {
                m.kinds.bind_event(alias, producer.clone())?;
            }
        }
        // An activation can supply several observations even if there
        // is no separate handler for each of the supplied producers.
        for binding in &m.observation_bindings {
            if binding.activation.0 == name
                && binding.producer.0 == name
                && handlers
                    .iter()
                    .any(|(trigger, ..)| trigger.single() == Some(binding.activation.1.as_str()))
            {
                m.kinds.bind_event(
                    &binding.producer.1,
                    mech_core::type_system::kind::Event::Named {
                        module: binding.producer.0.clone(),
                        name: binding.producer.1.clone(),
                    },
                )?;
            }
        }
        // Resolve alias dependencies only in the defining module. A pass with
        // no successful declaration leaves a cycle or a missing dependency.
        while !kinds.is_empty() || enums.len() != 0 {
            let before = kinds.len() + enums.len();
            let mut retry = vec![];
            let mut diagnostics = Vec::new();
            enums.resolve(
                &mut m.types,
                &mut m.declarations,
                &mut m.kinds,
                &mut diagnostics,
            )?;
            for (key, lhs, rhs, nominal, node, line) in kinds {
                if let Err(error) = m.kinds.declare(&lhs, &rhs, nominal) {
                    diagnostics.push(
                        CheckError::new(
                            "source-semantics/invalid-kind-declaration",
                            format!("{name}:{line}: {lhs}: {error}"),
                        )
                        .at(&node),
                    );
                    retry.push((key, lhs, rhs, nominal, node, line));
                    continue;
                }
                let decl = m.kinds.export(&key)?;
                m.types.bind_checked_kind(&key, &decl.kind, &node);
                if nominal {
                    let key = key.as_str();
                    if stores_context(&decl.kind) {
                        return Err(format!("{lhs} cannot store a context").into());
                    }
                    if key.contains('/')
                        && matches!(decl.kind, Kind::Nominal { .. } | Kind::Dimension(_))
                    {
                        return Err(format!(
                            "line {line}: declaration {key} would alias a qualified origin"
                        )
                        .into());
                    }
                    if matches!(decl.kind, Kind::Nominal { .. }) {
                        declarations
                            .bind(key, Role::Constructor, Some(decl.origin()), &node)
                            .map_err(|e| CheckError::declaration(e, &name, &node))?;
                        m.symbols.insert(key.into(), Export::Constructor(decl));
                    }
                }
            }
            if retry.len() + enums.len() == before {
                if enums.len() == 0
                    && let Some((first, ..)) = retry.first()
                {
                    let pending = retry
                        .iter()
                        .map(|(key, _, _, _, node, _)| (key.as_str(), node))
                        .collect::<BTreeMap<_, _>>();
                    if let Some(error) = alias_error(first, &pending, &m.kinds) {
                        diagnostics[0] = error;
                    }
                }
                return Err(CheckError::combined(diagnostics));
            }
            kinds = retry;
        }
        resolve_machines(&mut m)?;
        for (f, _, node) in &functions {
            let targets = crate::source_semantics::function_call_sites(node, |key| {
                m.machines.get(key).map(|(machine, _)| machine)
            })
            .map_err(|e| CheckError::declaration(e, &name, &node))?;
            calls.insert(f.name.clone(), targets);
        }
        // Plan potential cycles before fixing any occurrence's size witnesses.
        // Actual calls and authority still require a resolved declaration.
        m.recursive = calls
            .keys()
            .filter(|key| recursive(key, |name| calls.get(name).map(|sites| &sites.targets)))
            .cloned()
            .collect();
        // Reject a recursive edge that would outlive a generator invocation
        // before an unrelated result conversion can obscure its location.
        for key in &m.recursive {
            calls[key]
                .check_recursive_edges(key, |name| calls.get(name).map(|sites| &sites.targets))?;
        }
        for (f, line, node) in functions {
            let mut f = m
                .lower_function(f, line, &node)
                .map_err(|error| CheckError::from(error).at(&node))?;
            if let Some(actuals) = actuals {
                m.bind_context_reads(&mut f, actuals)
                    .map_err(|error| error.at(&node))?;
            }
            #[cfg(test)]
            super::decision_probes::declared(&m, &node, &f);
            m.register_function(f, line)
                .map_err(|error| CheckError::from(error).at(&node))?;
        }
        m.globals = globals
            .into_iter()
            .map(|stmt| {
                let node = stmt.node.clone();
                m.lower_statement(stmt).map_err(|e| e.at(&node))
            })
            .collect::<CheckResult<_>>()?;
        for (trigger, position, syntax, body) in handlers {
            let body = m.lower_block(body)?;
            let mut producers = BTreeMap::new();
            for (name, node) in trigger.leaves() {
                let producer = m
                    .kinds
                    .event(name)
                    .map_err(|e| CheckError::from(e).at(node))?;
                producers.insert(name.to_owned(), producer);
            }
            let packet = trigger.single().is_some_and(|name| {
                producers[name] != mech_core::type_system::kind::Event::Tick
                    && !declarations.declares_value(name)
            });
            m.schedule.push(m.handlers.len());
            m.handlers.push(Handler {
                trigger,
                producers,
                packet,
                position,
                syntax,
                body,
            });
        }
        // Lower declaration, global and handler annotations first. Binding
        // an unknown or duplicate event must fail before schema inference.
        for view in imported_views {
            m.bind_view(&view.name, &view.base, view.access, &mut |base, path| {
                if path == "*" {
                    Ok(None)
                } else {
                    resolve(base, path)
                }
            })
            .map_err(|error| CheckError::declaration(error, &name, &view.site))?;
        }
        // Payloads may name units or aliases declared in this module.
        for (key, provider, view, node) in contexts {
            m.context(&key, &provider, &view, resolve)
                .map_err(|e| CheckError::declaration(e, &name, &node))?;
        }
        m.bind_write_ports()?;
        // A supplied schema can fill an omitted payload for an exact
        // declared read. It cannot introduce a new context or grant.
        for (name, (kind, _)) in &m.detached_observations {
            let missing = || format!("no declared observation for input {name}");
            let (ctx, path) = name.split_once('/').ok_or_else(missing)?;
            let Kind::Context(view) = &mut m.contexts.get_mut(ctx).ok_or_else(missing)?.kind else {
                return Err(missing().into());
            };
            let access = Access::for_path(view, ":read", path).ok_or_else(missing)?;
            if access.path != path {
                // The checker specializes typed wildcard reads (including
                // cli/args/count). Compare that concrete kind at the input
                // edge. A sample must never overwrite a whole wildcard.
                if access.payload.is_none() {
                    return Err(missing().into());
                }
                continue;
            }
            let access = view
                .iter_mut()
                .find(|a| a.operation == ":read" && a.path == path)
                .ok_or_else(missing)?;
            if access
                .payload
                .as_ref()
                .is_some_and(|expected| expected != kind)
            {
                return Err(
                    format!("input schema conflicts with the declared observation {name}").into(),
                );
            }
            access.payload = Some(kind.clone());
        }
        m.collect_writers();
        m.check(&declarations, actuals)
            .map_err(|e| e.context(&name))?;
        if let Some(root) = &mut m.ordered {
            // A local callable is a checked dispatch target, never a
            // physical result. Reject explicit callable expressions even
            // when an earlier statement could supply a data edge.
            if m.globals.iter().any(|stmt| {
                matches!(stmt.form, super::Form::Evaluate(_))
                    && stmt
                        .checked
                        .get()
                        .is_some_and(|v| matches!(v.kind, Kind::Function(_)))
            }) {
                return Err("ordered roots cannot publish a callback binding".into());
            }
            root.values = declarations.into_ordered_values();
        }
        Ok(m)
    }

    // A formal restricts authority. An actual can supply a payload, never
    // a new path or operation. Check every caller before checking the body.
    fn bind_context_reads(&self, f: &mut Function, actuals: &ContextActuals) -> CheckResult<()> {
        for param in &mut f.signature.inputs {
            let Some(alias) = param.name.as_deref() else {
                continue;
            };
            let Kind::Context(view) = &mut param.kind else {
                continue;
            };
            let callers = actuals.get(&(f.name.clone(), alias.trim_start_matches('@').into()));
            for access in view.iter_mut().filter(|a| a.operation == ":read") {
                for actual in callers.into_iter().flatten() {
                    let port = format!("@{actual}/{}", access.path);
                    if let Some((kind, _)) = self.detached_observations.get(&port) {
                        if access
                            .payload
                            .as_ref()
                            .is_some_and(|declared| declared != kind)
                        {
                            return Err(CheckError::new(
                                "source-semantics/context-payload",
                                format!("{port} does not match the declared payload in {}", f.name),
                            ));
                        }
                        access.payload = Some(kind.clone());
                    }
                }
                // Uncalled helpers have no provider sample. A direct read
                // with a declared receiver can still be checked locally.
                if callers.is_none()
                    && access.payload.is_none()
                    && let Body::Block(statements) = &f.body
                {
                    let port = format!("{alias}/{}", access.path);
                    access.payload = statements.iter().find_map(|stmt| {
                        let super::Form::Define {
                            name,
                            value: Expr::Port(read, _),
                            annotation,
                            ..
                        } = &stmt.form
                        else {
                            return None;
                        };
                        if read != &port {
                            return None;
                        }
                        annotation.as_deref().cloned().or_else(|| {
                            let index = f.outputs.iter().position(|key| key == name)?;
                            match f.signature.result.as_ref() {
                                Kind::Tuple(fields) if f.outputs.len() > 1 => {
                                    fields.get(index).cloned()
                                }
                                kind => Some(kind.clone()),
                            }
                        })
                    });
                }
            }
        }
        Ok(())
    }

    pub(super) fn register_function(&mut self, f: Function, line: usize) -> Result<()> {
        // A local declaration may shadow an already visible prelude name.
        // It cannot introduce a module path or bypass an import selection.
        if f.name.contains('/') && self.catalog.prelude(&f.name).is_none() {
            return Err(format!(
                "line {line}: function declaration {} cannot contain /",
                f.name
            ));
        }
        // Keep exactly one implementation leaf, even in a nested module.
        // The source identifier grammar reserves '_' for projection.
        let leaf = f.name.replace('/', "_");
        let symbol = Callable {
            origin: format!("{}/{leaf}", self.name),
            signature: f.signature.clone(),
            summary: Summary::local(&f.signature, false)?,
        };
        self.locations.insert(f.name.clone(), line);
        self.symbols
            .insert(f.name.clone(), Export::Function(symbol));
        self.functions.insert(f.name.clone(), f);
        Ok(())
    }

    pub(super) fn signature(&self, f: &syntax::Function, line: usize) -> Result<Signature> {
        let name = &self.name;
        let results = std::iter::once(f.result.as_str())
            .chain(f.additional_outputs.iter().map(|(_, kind)| kind.as_str()))
            .collect::<Vec<_>>();
        let mut signature = self
            .kinds
            .resolve_signature_outputs(&f.inputs, &results)
            .map_err(|e| format!("{name}:{line}: {e}"))?;
        // Each wildcard field in a tuple parameter is independent. Give it
        // a private type variable so checking and emission share the actual
        // field schema (and each distinct call gets its own checked body).
        fn tuple_parameters(kind: &mut Kind, next: &mut usize) {
            if let Kind::Tuple(fields) = kind {
                for field in fields {
                    if matches!(field, Kind::Any) {
                        *field = Kind::Parameter(format!("#field{next}"));
                        *next += 1;
                    } else {
                        tuple_parameters(field, next);
                    }
                }
            }
        }
        let mut next = 0;
        for ((key, _), p) in f.inputs.iter().zip(&mut signature.inputs) {
            tuple_parameters(&mut p.kind, &mut next);
            if key.starts_with('@') != matches!(p.kind, Kind::Context(_)) {
                return Err(format!(
                    "{name}:{line}: context inputs must use @ and a context view"
                ));
            }
        }
        if stores_context(&signature.result) {
            return Err("a context cannot escape a call".into());
        }
        signature.writes = Some(0);
        Ok(signature)
    }

    fn context(
        &mut self,
        name: &str,
        provider: &str,
        view: &str,
        resolve: &mut ReadResolver<'_>,
    ) -> Result<()> {
        identifier(name.trim_start_matches('@'))?;
        let Kind::Context(access) = self.kinds.resolve(&format!("<@{view}>"))? else {
            return Err("expected a context view".into());
        };
        // An open document can retain a resolver-owned alias without
        // importing the provider. It creates no port or authority. A use
        // still needs a bound view, as does an explicit restriction.
        if self.open_document
            && provider.starts_with('@')
            && access.is_empty()
            && !self.contexts.contains_key(provider)
        {
            return Ok(());
        }
        self.bind_view(name, provider, access, resolve)
    }

    /// A host can supply a write-only lexical port or resolve the transport
    /// of a named terminal stream. A declared URI or narrowed context keeps
    /// its original restrictions. Admission still checks each final request.
    fn bind_write_ports(&mut self) -> Result<()> {
        use mech_core::{ResourceDelivery, ResourceIntent, type_system::context_path};
        let mut ports: BTreeMap<String, (String, Vec<Access>)> = BTreeMap::new();
        let Some(bindings) = &self.resolved_writes else {
            return Ok(());
        };
        for (key, request) in bindings {
            let (intent, target) = match key.strip_prefix('=') {
                Some(target) => (ResourceIntent::Assign, target),
                None => (ResourceIntent::Send, key.as_str()),
            };
            let (name, path) = target.split_once('/').ok_or("expected a context path")?;
            identifier(name.strip_prefix('@').ok_or("expected a context name")?)?;
            context_path::validate_path(path, false)?;
            if request.intent != intent
                || request.path != path
                || request.delivery != ResourceDelivery::Snapshot
                || !context_path::permits_operation(intent, &request.operation)
            {
                return Err(format!("invalid resolved write for {target}"));
            }
            let payload = if let Some(value) = self.contexts.get(name) {
                let (Data::Context(id), Kind::Context(view)) = (&value.data, &value.kind) else {
                    return Err(format!("expected a context at {name}"));
                };
                if !matches!(id.as_str(), "cli/stdout" | "cli/stderr") {
                    continue;
                }
                if intent != ResourceIntent::Send {
                    return Err(format!("{name} is send-only"));
                }
                Access::for_path(view, ":write", path)
                    .ok_or_else(|| format!("{name} does not permit a write at {path}"))?
                    .payload
                    .clone()
            } else {
                None
            };
            let (base, view) = ports
                .entry(name.into())
                .or_insert_with(|| (request.base_uri.clone(), Vec::new()));
            if *base != request.base_uri {
                return Err(format!("different providers for {name}"));
            }
            view.push(Access {
                operation: format!(":{}", request.operation),
                path: request.path.clone(),
                payload,
            });
        }
        for (name, (base, view)) in ports {
            self.contexts.insert(
                name,
                Value {
                    kind: Kind::Context(view),
                    data: Data::Context(base),
                },
            );
        }
        Ok(())
    }

    fn bind_view(
        &mut self,
        name: &str,
        provider: &str,
        mut access: Vec<Access>,
        resolve: &mut ReadResolver<'_>,
    ) -> Result<()> {
        let origin = self
            .contexts
            .get(provider)
            .and_then(|v| match &v.data {
                Data::Context(id) => Some(id.as_str()),
                _ => None,
            })
            .unwrap_or(provider);
        if effects::cli_endpoint(origin) == Some("args")
            && access.iter().any(|a| {
                a.operation == ":read"
                    && a.path == "count"
                    && a.payload
                        .as_ref()
                        .is_some_and(|k| *k != Kind::Numeric(NumericKind::scalar(Repr::U64)))
            })
        {
            return Err("CLI argument count requires u64".into());
        }
        let id = if provider.starts_with('@') {
            let Some(Value {
                kind: Kind::Context(parent),
                data: Data::Context(id),
            }) = self.contexts.get(provider)
            else {
                return Err(format!("unknown context {provider}"));
            };
            if access.is_empty() {
                access = parent.clone();
            }
            for a in &mut access {
                let allowed = Access::for_path(parent, &a.operation, &a.path)
                    .filter(|c| a.payload.is_none() || c.covers(a))
                    .ok_or_else(|| {
                        format!(
                            "{provider} does not authorize {} at {}",
                            a.operation, a.path
                        )
                    })?;
                a.payload = allowed.payload.clone();
            }
            id.clone()
        } else {
            for a in &mut access {
                if a.payload.is_none() {
                    a.payload = match (provider, a.operation.as_str()) {
                        (_, ":read") if effects::cli_endpoint(provider) == Some("args") => {
                            Some(Kind::String)
                        }
                        // Other providers can infer a concrete write from
                        // the checked occurrence instead of the view.
                        (_, ":write") => effects::cli_output_payload(provider, &a.path),
                        (_, op)
                            if effects::cli_endpoint(provider).is_none()
                                && mech_core::type_system::context_path::permits_operation(
                                    mech_core::ResourceIntent::Send,
                                    op.trim_start_matches(':'),
                                ) =>
                        {
                            None
                        }
                        ("time://clock/clock", ":read") => {
                            Some(Kind::Numeric(NumericKind::scalar(Repr::F64)))
                        }
                        (_, ":read") => {
                            // The host occurrence walk can prove that a
                            // declared path has no reader. Frame::access
                            // still requires a concrete kind at every use.
                            let Some((context, schema)) = resolve(provider, &a.path)? else {
                                continue;
                            };
                            let ty = mech_core::ResolvedType::from_schema_body(
                                &schema.body,
                                &schema.dimension_parameters,
                            )
                            .map_err(|e| e.to_string())?;
                            let kind = catalog::platform_kind(ty.kind())?;
                            // Kind carries open axes for checking. Keep the original
                            // schema for emission, including lifetimes and bounds.
                            self.read_schemas.insert(
                                (provider.into(), a.path.clone()),
                                (context, kind.clone(), schema),
                            );
                            Some(kind)
                        }
                        _ => {
                            return Err(format!(
                                "provider {provider} has no schema for {}",
                                a.path
                            ));
                        }
                    };
                }
            }
            provider.into()
        };
        // CLI metadata is a different schema from the indexed string payloads.
        if effects::cli_endpoint(&id) == Some("args") {
            for a in &mut access {
                if a.operation == ":read" && a.path == "count" {
                    a.payload = Some(Kind::Numeric(NumericKind::scalar(Repr::U64)));
                }
            }
        }
        if self
            .contexts
            .insert(
                name.into(),
                Value {
                    kind: Kind::Context(access),
                    data: Data::Context(id),
                },
            )
            .is_some()
        {
            return Err(format!("duplicate context {name}"));
        }
        Ok(())
    }

    pub(crate) fn import_resolved(
        &mut self,
        file: FileImport<'_>,
        node: &mech_syntax::document::SyntaxNode,
        declarations: &mut Declarations,
    ) -> CheckResult<()> {
        let external = file.interface;
        let selectors = file.bindings.into_iter().map(|(local, key)| {
            let local = local.strip_suffix(&key).map_or_else(
                || bracketed(&local).unwrap_or(&local).to_owned(),
                |prefix| format!("{prefix}{}", bracketed(&key).unwrap_or(&key)),
            );
            let entry = if !external.values.contains_key(&key) && external.kinds.contains_key(&key)
            {
                format!("<{key}>")
            } else {
                key
            };
            (local, entry)
        });
        self.import_items(external, selectors, node, declarations)
    }

    fn import(
        &mut self,
        body: &mech_syntax::document::CanonicalModuleImportBodySyntax,
        imports: &BTreeMap<&str, &Interface>,
        nested: &mut std::vec::IntoIter<FileImport<'_>>,
        declarations: &mut Declarations,
        providers: &BTreeMap<String, ImportedContext>,
        imported_views: &mut Vec<ProviderView>,
    ) -> CheckResult<()> {
        use mech_syntax::document::{AstNode, CanonicalModuleImportBodySyntax as Import};
        use syntax::retained::{kirby, text};
        let node = body.syntax();
        let root = text(body.module().ok_or("missing module name")?.syntax())?;
        let alias = body.alias().map(|a| kirby(a.syntax())).transpose()?;
        if let Some(name) = alias.as_deref().filter(|a| a.starts_with('@')) {
            identifier(&name[1..])?;
            let Import::AliasedItem(item) = body else {
                return Err("missing provider item".into());
            };
            let selector = format!(
                "{root}/{}",
                text(item.item().ok_or("missing provider item")?.syntax())?
            );
            let port = |operation: &str, path: &str, payload| Access {
                operation: operation.into(),
                path: path.into(),
                payload,
            };
            let export = providers.get(&selector);
            let provider = export.map_or(selector.as_str(), |e| e.base_uri.as_str());
            let mut view = match effects::cli_endpoint(provider) {
                Some("stdout" | "stderr") => vec![
                    port(":write", "line", None),
                    port(":write", "text", None),
                    port(":write", "bytes", None),
                ],
                Some("args" | "env") => vec![port(":read", "*", Some(Kind::String))],
                Some("stdin") => vec![
                    port(":read", "text", Some(Kind::String)),
                    // The terminal snapshots both turn-scoped dimensions,
                    // including the row count, in its read schema.
                    port(":read", "bytes", Some(effects::cli_payload("bytes"))),
                ],
                None if let Some(export) = export => {
                    let mut ports = Vec::new();
                    for op in &export.operations {
                        match op.as_str() {
                            // Unused paths can appear in a narrowed view.
                            // Only an observed path gets a usable schema.
                            "read" => {
                                ports.push(port(":read", "*", None));
                                ports.extend(
                                    export.reads.iter().map(|path| port(":read", path, None)),
                                );
                            }
                            "write" => ports.push(port(":write", "*", None)),
                            _ => (),
                        }
                    }
                    ports
                }
                _ => return Err(format!("unresolved provider {selector}").into()),
            };
            if let Some(export) = export {
                view.retain(|a| {
                    export
                        .operations
                        .iter()
                        .any(|op| a.operation.trim_start_matches(':') == op)
                });
                if view.is_empty() {
                    return Err(
                        format!("provider {selector} exports no compatible operation").into(),
                    );
                }
            }
            imported_views.push(ProviderView {
                name: name.to_owned(),
                base: provider.to_owned(),
                access: view,
                site: node.clone(),
            });
            return Ok(());
        }
        if let Some(items) = self.catalog.select(&root, body)? {
            self.types
                .register_catalog_types(&root, items.iter().map(|(_, item)| item.item.as_deref()));
            for (local, export) in &items {
                identifier(local)?;
                declarations.bind(local, Role::Catalog, Some(&export.canonical_name), node)?;
            }
            for (local, export) in items {
                self.catalog
                    .names
                    .bind_catalog_export(&export, &local)
                    .map_err(|e| e.display_message())?;
                self.builtins.insert(local, export);
            }
            return Ok(());
        }
        let mut qualified = matches!(body, Import::Module(_));
        let mut items = body
            .explicit_items()
            .ok_or("missing import selector")?
            .into_iter()
            .map(|i| kirby(i.syntax()))
            .collect::<Result<Vec<_>>>()?;
        // A linked group may have a distinct producer for each selector.
        // Apply only the occurrences resolved from this source document.
        if nested.len() != 0 && !items.is_empty() {
            let mut remaining = Vec::new();
            for item in items {
                if let Some((suffix, leaf)) = item.rsplit_once('/')
                    && let Some(producer) = imports.get(format!("{root}/{suffix}").as_str())
                {
                    let file = nested.next().ok_or("missing nested import occurrence")?;
                    if file.interface != *producer
                        || file.bindings.len() != 1
                        || file
                            .bindings
                            .get(alias.as_deref().unwrap_or(leaf))
                            .map(String::as_str)
                            != Some(leaf)
                    {
                        return Err(format!("invalid selector for {root}/{item}").into());
                    }
                    if let Some(rename) = &alias {
                        Self::check_selector_alias(leaf, rename)?;
                    }
                    self.import_resolved(file, node, declarations)?;
                } else {
                    remaining.push(item);
                }
            }
            if remaining.is_empty() {
                return Ok(());
            }
            items = remaining;
        }
        // A single path may itself name a nested module in the embedding
        // API. Prefer its longest complete module prefix. A group is always
        // relative to its explicit root, even if it contains only one item.
        let mut module = root;
        if let [item] = &mut items[..]
            && !matches!(body, Import::Suffix(m) if m.group().is_some())
        {
            let path = format!("{module}/{item}");
            let mut prefix = path.as_str();
            while prefix.len() > module.len() {
                if imports.contains_key(prefix) {
                    module = prefix.to_owned();
                    qualified = prefix.len() == path.len();
                    if qualified {
                        if alias.is_some() {
                            return Err("rename one selected item at a time".into());
                        }
                        items.clear();
                    } else {
                        *item = path[prefix.len() + 1..].to_owned();
                    }
                    break;
                }
                let Some((shorter, _)) = prefix.rsplit_once('/') else {
                    break;
                };
                prefix = shorter;
            }
        }
        let Some(&external) = imports.get(module.as_str()) else {
            if self.open_document && self.catalog.distribution.is_none() {
                // A detached document can be indexed before its dependency
                // is resolved. No callable or provider is installed here.
                return Ok(());
            }
            return Err(CheckError::new(
                "source-semantics/unknown-function-import",
                format!("missing module for {module}"),
            )
            .at(node));
        };
        if qualified || matches!(body, Import::Suffix(m) if m.is_glob()) {
            items.extend(external.kinds.keys().map(|k| format!("<{k}>")));
            items.extend(external.values.keys().cloned());
        }
        let mut selected = Vec::with_capacity(items.len());
        for entry in items {
            let kind = bracketed(&entry);
            let key = kind.unwrap_or(&entry);
            let local = match alias.as_deref() {
                Some(text) => {
                    Self::check_selector_alias(&entry, text)?;
                    bracketed(text).unwrap_or(text).to_owned()
                }
                None if qualified => format!("{module}/{key}"),
                None => key.to_owned(),
            };
            selected.push((local, entry));
        }
        self.import_items(external, selected, node, declarations)
    }

    fn import_items(
        &mut self,
        external: &Interface,
        selected: impl IntoIterator<Item = (String, String)>,
        node: &mech_syntax::document::SyntaxNode,
        declarations: &mut Declarations,
    ) -> CheckResult<()> {
        external.validate()?;
        // Plan every selector before exposing either namespace to resolution.
        // Repeated imports must agree on both the origin and its interface.
        let mut kinds = Vec::new();
        let mut values = Vec::new();
        for (local, entry) in selected {
            let kind = bracketed(&entry);
            let key = kind.unwrap_or(&entry);
            identifier(&local)?;
            let value = if kind.is_none() {
                Some(
                    external
                        .values
                        .get(key)
                        .ok_or_else(|| format!("missing export {key}"))?,
                )
            } else {
                None
            };
            if let Some(value) = value {
                let (role, origin) = match value {
                    Export::Function(call) => (Role::Function, call.origin.as_str()),
                    Export::Constructor(decl) => (Role::Constructor, decl.origin()),
                    Export::Value(port) => {
                        if let Some(producer) = port.producer() {
                            self.kinds.bind_event(&local, producer.clone())?;
                        }
                        let origin = format!("{}/{key}", external.module);
                        declarations.bind(&local, Role::Value, Some(&origin), node)?;
                        self.value_imports
                            .insert(local, (external.module.clone(), key.to_owned()));
                        continue;
                    }
                };
                declarations.bind(&local, role, Some(origin), node)?;
                if self.symbols.get(&local).is_some_and(|old| old != value) {
                    return Err(format!("inconsistent definition of {origin}").into());
                }
                values.push((local.clone(), value));
            }
            if kind.is_some() || matches!(value, Some(Export::Constructor(_))) {
                let decl = external
                    .kinds
                    .get(key)
                    .ok_or_else(|| format!("missing export <{key}>"))?;
                declarations.bind(&local, Role::Kind, Some(decl.origin()), node)?;
                kinds.push((local, decl));
            }
        }
        for (local, kind) in kinds {
            self.kinds.import(&local, kind.clone())?;
            self.types.bind_checked_kind(&local, &kind.kind, node);
        }
        if self
            .dependencies
            .entry(external.module.clone())
            .or_insert_with(|| external.clone())
            != external
        {
            return Err(format!("conflicting interfaces for {}", external.module).into());
        }
        self.symbols.extend(
            values
                .into_iter()
                .map(|(name, value)| (name, value.clone())),
        );
        Ok(())
    }

    pub(crate) fn inline_capture_points(&self) -> BTreeMap<usize, BTreeMap<&str, &InlineSite>> {
        let mut points = BTreeMap::<usize, BTreeMap<&str, &InlineSite>>::new();
        for site in self.inlines.values() {
            for (name, &position) in &site.captures {
                points
                    .entry(position)
                    .or_default()
                    .entry(name.as_str())
                    .or_insert(site);
            }
        }
        points
    }

    // A host may grant a write without specifying its payload. Infer the
    // exact schema from the sender in a non-recording frame, then check the
    // whole function normally against the completed view. No operation or
    // path is added to either side of the call.
    fn bind_context_writes(&mut self, actuals: &ContextActuals) -> CheckResult<()> {
        let mut sends = Vec::new();
        for (name, f) in &self.functions {
            let Body::Block(block) = &f.body else {
                continue;
            };
            let mut ports = BTreeMap::new();
            for (index, parameter) in f.signature.inputs.iter().enumerate() {
                let (Kind::Context(view), Some(alias)) = (&parameter.kind, &parameter.name) else {
                    continue;
                };
                for access in view {
                    if access.operation == ":write" && access.payload.is_none() {
                        ports.insert(format!("{alias}/{}", access.path), index);
                    }
                }
            }
            if ports.is_empty() {
                continue;
            }
            let mut frame = Frame::new(self, 1);
            frame.parameters(&f.signature, None)?;
            let Some(last) = block.iter().rposition(|stmt| {
                matches!(&stmt.form, Form::Update { target: Expr::Name(port), .. } if ports.contains_key(port))
            }) else {
                continue;
            };
            for stmt in &block[..=last] {
                if let Form::Update {
                    target: Expr::Name(port),
                    value,
                    ..
                } = &stmt.form
                    && let Some(index) = ports.get(port)
                    && let Some((alias, path)) = port.split_once('/')
                {
                    let payload = frame.receive(value, None, Destination::Argument)?;
                    sends.push((
                        name.clone(),
                        *index,
                        alias.trim_start_matches('@').to_owned(),
                        path.to_owned(),
                        payload.kind,
                    ));
                } else {
                    frame.statement(stmt, Some((&f.outputs, &f.signature.result)))?;
                }
            }
        }
        fn port<'a>(kind: &'a mut Kind, path: &str) -> CheckResult<&'a mut Access> {
            let Kind::Context(view) = kind else {
                return Err("expected a context".into());
            };
            let access = view
                .iter_mut()
                .find(|c| c.operation == ":write" && c.path == path)
                .ok_or_else(|| format!("context does not permit a write at {path}"))?;
            Ok(access)
        }
        fn supply(access: &mut Access, payload: &Kind) -> CheckResult<()> {
            let path = &access.path;
            if access
                .payload
                .as_ref()
                .is_some_and(|prior| prior != payload)
            {
                return Err(CheckError::new(
                    "source-semantics/context-payload",
                    format!("incompatible write payloads at {path}"),
                ));
            }
            access.payload = Some(payload.clone());
            Ok(())
        }
        if sends.is_empty() {
            return Ok(());
        }
        for (name, index, alias, path, payload) in sends {
            let f = self
                .functions
                .get_mut(&name)
                .expect("registered local function");
            supply(port(&mut f.signature.inputs[index].kind, &path)?, &payload)?;
            for actual in actuals.get(&(name, alias)).into_iter().flatten() {
                let binding = self
                    .contexts
                    .get_mut(&format!("@{actual}"))
                    .ok_or_else(|| format!("unknown context @{actual}"))?;
                supply(port(&mut binding.kind, &path)?, &payload)?;
            }
        }
        // The call graph also records intermediate views. Reconcile only
        // writes already present on the same actual and exact path.
        for (name, f) in &mut self.functions {
            for parameter in &mut f.signature.inputs {
                let (Kind::Context(view), Some(alias)) = (&mut parameter.kind, &parameter.name)
                else {
                    continue;
                };
                let key = (name.clone(), alias.trim_start_matches('@').into());
                for actual in actuals.get(&key).into_iter().flatten() {
                    let Some(Value {
                        kind: Kind::Context(provider),
                        ..
                    }) = self.contexts.get(&format!("@{actual}"))
                    else {
                        continue;
                    };
                    for clause in provider.iter().filter(|c| c.operation == ":write") {
                        if let Some(payload) = &clause.payload
                            && let Some(access) = view
                                .iter_mut()
                                .find(|a| a.operation == ":write" && a.path == clause.path)
                        {
                            supply(access, payload)?;
                        }
                    }
                }
            }
            let Some(Export::Function(symbol)) = self.symbols.get_mut(name) else {
                return Err("missing local function".into());
            };
            symbol.signature.clone_from(&f.signature);
        }
        Ok(())
    }

    fn check(
        &mut self,
        declarations: &Declarations,
        actuals: Option<&ContextActuals>,
    ) -> CheckResult<()> {
        let aliases = self.composed_handlers();
        // Only immutable, closed initializers can enter the lexical environment
        // of a named function. Never capture a context or a sampled value.
        let mut sources = std::mem::take(&mut self.constant_sources);
        let owner = self.ordered.as_ref().map_or(0, |r| r.ordinal);
        let mut frame = Frame::new(self, 0);
        for name in sources.keys() {
            if let Some(binding) = self.checked.bindings.get(name)
                && binding.constant
                && binding.moved.is_none()
            {
                frame.facts.update(name);
                frame.locals.bindings.insert(name.clone(), binding.clone());
            }
        }
        // This preparatory walk discovers captures. The definitive pass
        // records calls only after recursive effect summaries stabilize.
        frame.recording = false;
        for (index, stmt) in self.globals.iter().enumerate() {
            let (value, annotation) = match &stmt.form {
                Form::Define {
                    mutable: false,
                    value,
                    annotation,
                    ..
                } => (value, annotation.as_deref()),
                Form::Destructure { value, .. } => (value, None),
                _ => continue,
            };
            if !value.constant(&frame) {
                continue;
            }
            // A literal with a live receiver depends on that witness.
            // It cannot be captured as a closed module constant.
            if let Some(kind) = annotation {
                let mut closed = true;
                kind.visit_sizes(&mut |name, _| {
                    closed &= frame.locals.bindings.get(name).is_some_and(|b| b.constant);
                });
                if !closed {
                    continue;
                }
            }
            frame.reads = Some(Default::default());
            frame.statement(stmt, None)?;
            let inputs = frame.reads.take().unwrap().into_inner().locals;
            // Several captured names can refer to the same producer. The
            // specialization worklist deduplicates by owner and statement.
            let source = ConstantSource { owner, index };
            let mut names = stmt
                .definitions()
                .filter(|(name, ..)| frame.locals.bindings[*name].constant);
            if let Some((first, ..)) = names.next() {
                for (name, ..) in names {
                    sources.insert(name.clone(), (source, inputs.clone()));
                }
                sources.insert(first.clone(), (source, inputs));
            }
        }
        let mut constants = BTreeMap::new();
        for (key, b) in frame.locals.bindings {
            if !b.value.kind.affine() && b.value.materialized() {
                constants.insert(key, b.value);
            }
        }
        self.constants = constants;
        self.constant_sources = sources;
        if self.resolved_writes.is_some()
            && let Some(actuals) = actuals
        {
            self.bind_context_writes(actuals)?;
        }
        let mut graph = BTreeMap::<String, BTreeSet<String>>::new();
        let mut stable = false;
        let mut requests = vec![];
        self.solving = !self.functions.is_empty();
        for _ in 0..=self.functions.len() * 2 + 3 {
            // Previous passes may have used incomplete capture or effect
            // environments. Only the stable pass can serve later callers.
            self.instances = Default::default();
            requests.clear();
            let mut changes = vec![];
            for (name, body) in &self.functions {
                let Export::Function(f) = &self.symbols[name] else {
                    unreachable!()
                };
                let sig = &f.signature;
                let mut frame = Frame::new(self, 1);
                frame.parameters(sig, None)?;
                if Kind::Function(sig.clone()).has_parameters() {
                    // Check the actual operations at specialization. A generic
                    // with authority must still advertise a safe open contract.
                    let mut open = sig.clone();
                    open.writes = None;
                    let mut summary = Summary::open(&open)?;
                    summary.output = frame.forwarded_result(body);
                    changes.push((name.clone(), summary));
                    continue;
                }
                frame.active.insert(f.origin.clone(), sig.clone());
                let instance = frame
                    .check_instance(body, sig)
                    .map_err(|e| e.context(format_args!("{} in {name}", self.locations[name])))?;
                requests.extend(instance.requests.iter().cloned());
                graph.insert(name.clone(), instance.calls.clone());
                let mut summary = instance.summary.clone();
                if summary.writes != Bound::ZERO && recursive(name, |target| graph.get(target)) {
                    summary.writes = Bound::Unknown;
                }
                changes.push((name.clone(), summary));
            }
            stable = true;
            for (key, effect) in changes {
                if let Some(Export::Function(f)) = self.symbols.get_mut(&key)
                    && f.summary != effect
                {
                    f.signature.writes = effect.writes.limit();
                    f.summary = effect;
                    stable = false;
                }
            }
            if stable {
                if !self.solving {
                    break;
                }
                // Only this final pass can discharge requirements against
                // recursive callees. Discard every provisional instance.
                self.solving = false;
                stable = false;
            }
        }
        if !stable {
            return Err("unable to establish recursive function effects".into());
        }
        let mut values = MachineValues::default();
        for (machine, _) in self.machines.values() {
            machine.check_operands(self, &mut values, &mut requests)?;
        }
        self.machine_values = values;
        // Unlike closed captures, live values only enter the global frame.
        // Imports, constructors and host input slots remain module-local.
        let inherited = std::mem::take(&mut self.checked);
        let mut inferred = Vec::new();
        let mut frame = Frame::with_live_globals(self, inherited)?;
        if self.infer_peer_inputs {
            frame.free_inputs = Some((declarations, &mut inferred));
        }
        for (name, (owner, key)) in &self.value_imports {
            let Some(Export::Value(port)) = self
                .dependencies
                .get(owner)
                .and_then(|interface| interface.values.get(key))
            else {
                return Err(format!("missing value {owner}/{key}").into());
            };
            frame.bind(name, port.value(), false, false)?;
            frame.locals.bindings.get_mut(name).unwrap().signal = Box::new(port.signal());
        }
        if !self.host_inputs.is_empty() {
            for (name, kind) in &self.host_inputs {
                frame.bind_input(name, Value::unknown(kind))?;
            }
            frame.reads = Some(Default::default());
        }
        // Resolve mutable reads against the declared kind. The dependency
        // pass determines which equations consume the new version.
        // Neither is fixed at the value used to initialize the state.
        let boundaries = self
            .handlers
            .iter()
            .map(|handler| handler.position)
            .collect::<BTreeSet<_>>();
        let points = self.inline_capture_points();
        let mut snapshots = BTreeMap::new();
        let mut previous_site = None;
        let mut prior_inputs = BTreeMap::new();
        let states = self
            .globals
            .iter()
            .flat_map(Statement::definitions)
            .filter_map(|(name, mutable, _)| mutable.then_some(name.as_str()))
            .collect::<BTreeSet<_>>();
        for (i, stmt) in self.globals.iter().enumerate() {
            if boundaries.contains(&i) {
                frame.enter_turn()?;
            }
            for (&name, site) in points.get(&i).into_iter().flatten() {
                let value = if name == "ans" {
                    frame
                        .locals
                        .last()
                        .ok_or_else(|| crate::SourceSemanticError::missing_answer(&site.owner))?
                } else {
                    frame
                        .locals
                        .get(name)
                        .ok_or_else(|| format!("missing inline capture {name}"))?
                };
                if value.kind.affine()
                    || stores_context(&value.kind)
                    || matches!(value.kind, Kind::Function(_))
                {
                    return Err(format!(
                        "presentation cannot capture ownership or authority through {name}"
                    )
                    .into());
                }
                if frame.locals.retained_intervals.contains_key(name) {
                    return Err(
                        format!("presentation needs the interval witness for {name}").into(),
                    );
                }
                snapshots.insert((i, name), Value::unknown(&value.kind));
            }
            let start = stmt.checked.source.as_ref().map(|s| s.range().start);
            let inline = start.and_then(|s| self.inlines.get(&s));
            let preserve = inline.is_some_and(|site| {
                previous_site.is_some_and(|prior| site.comment || prior > site.owner.range().start)
            });
            let prior =
                preserve.then(|| (frame.locals.last.take(), frame.locals.result_name.take()));
            let mut restore = Vec::new();
            if let Some(site) = inline {
                for (name, &point) in &site.captures {
                    let value = snapshots
                        .get(&(point, name.as_str()))
                        .ok_or("missing presentation capture")?;
                    restore.push((name.as_str(), frame.locals.bindings.remove(name)));
                    frame.bind(name, value.clone(), false, false)?;
                }
            } else if !frame.locals.bindings.contains_key("ans")
                && let Some(prior) = frame.locals.last()
                && stmt.accepts_answer(prior.kind())
            {
                // The previous result is a live value, never a proof about
                // its initializer or a binding that can escape this statement.
                let answer = Value::unknown(prior.kind());
                frame.bind("ans", answer, false, false)?;
                restore.push(("ans", None));
            }
            if self.open_document
                && inline.is_none()
                && let Some(Expr::Name(name)) = stmt.passthrough()
                && name != "ans"
                && states.contains(name.as_str())
                && !frame.locals.bindings.contains_key(name)
            {
                frame.bind(name, Value::unknown(&Kind::Dynamic), false, false)?;
                restore.push((name.as_str(), None));
                prior_inputs.insert(i, name.clone());
            }
            frame.check_document_statement(stmt)?;
            for (name, saved) in restore {
                frame.locals.bindings.remove(name);
                frame.facts.update(name);
                if let Some(binding) = saved {
                    frame.locals.bindings.insert(name.to_owned(), binding);
                }
                if frame.locals.result_name.as_deref() == Some(name) {
                    frame.locals.result_name = None;
                }
            }
            if let Some((result, name)) = prior {
                frame.locals.last = result;
                frame.locals.result_name = name;
            } else if frame.locals.last.is_some() {
                previous_site = start;
            }
            if !boundaries.is_empty()
                && let Form::Define {
                    name,
                    mutable: true,
                    ..
                } = &stmt.form
            {
                frame.locals.bindings.get_mut(name).unwrap().new_version();
            }
        }
        let mut direct = BTreeSet::new();
        if let Some(used) = frame.reads.take() {
            let used = used.into_inner();
            for (input, _) in &self.host_inputs {
                if self.external_definitions.contains(input) && !used.locals.contains(input) {
                    return Err(format!("requested live input {input} is not used").into());
                }
            }
            direct = used.locals;
        }
        let writes = frame.flow.writes();
        let mut requirements = frame.flow.actions.clone();
        let observations = std::mem::take(&mut frame.flow.observations);
        requests.append(&mut frame.specializations);
        self.checked = frame.finish()?;
        self.prior_inputs = prior_inputs;
        // A machine body is checked even if it is never activated. Materialize
        // its ports only at a call unless the document itself needs them.
        if self.handlers.is_empty() && !self.machines.is_empty() {
            self.host_inputs.retain(|(name, _)| {
                !self.declared_inputs.contains_key(name)
                    || direct.contains(name)
                    || self.selections.iter().any(|(item, _)| item == name)
            });
        }
        // An inner operand can settle a type before the outer input.
        // Allocate each slot at its first occurrence in the source.
        let mut seen = BTreeSet::new();
        for input in &inferred {
            if seen.insert(input) {
                let kind = self
                    .storage_kind(input)
                    .ok_or_else(|| format!("missing inferred input {input}"))?;
                self.host_inputs.push((input.clone(), kind.clone()));
            }
        }
        self.writes = writes;
        // Publish the root result before looking up its requested
        // exports. A dependency may legitimately export only declarations.
        if self.infer_peer_inputs
            && self.ordered.is_none()
            && !self.selections.is_empty()
            && !self.has_executable_body()
        {
            return Err(crate::SourceSemanticError::empty_document(
                crate::SourceSemanticAnchor::for_node(&self.source),
            )
            .into());
        }
        for (item, site) in &self.selections {
            if let Some(name) = bracketed(item) {
                self.exports
                    .kinds
                    .insert(name.into(), self.kinds.export(name)?);
            } else if let Some(binding) = self.checked.bindings.get(item) {
                if binding.moved.is_some() || binding.value.kind.affine() {
                    return Err(format!("cannot export owned value {item} as a shared edge").into());
                }
                let port = ValuePort::publish(binding, self.kinds.bound_event(item));
                self.exports
                    .values
                    .insert(item.clone(), Export::Value(port));
            } else if !self.symbols.contains_key(item)
                && let Ok(alias) = self.kinds.export(item)
            {
                // File exports can name an alias without angle brackets.
                // Publishing an alias grants no constructor or value.
                self.exports.kinds.insert(item.clone(), alias);
            } else {
                let symbol = self.symbols.get(item).ok_or_else(|| {
                    crate::SourceSemanticError::unknown_export(item, site.syntax())
                })?;
                if let Export::Constructor(decl) = symbol {
                    self.exports.kinds.insert(item.clone(), decl.clone());
                }
                self.exports.values.insert(item.clone(), symbol.clone());
            }
        }
        self.global_observations = observations;
        self.global_count = requirements.len();
        self.handler_contracts = self.check_handlers(&mut requests, &mut requirements)?;
        self.resolve_schedule(aliases);
        self.requirements = requirements;
        self.specializations = requests;
        self.exports.version = self.exports.required_version();
        self.exports.validate().map_err(Into::into)
    }
}

pub(super) trait Closed {
    fn constant(&self, frame: &Frame) -> bool;
}
impl Closed for Expr {
    fn constant(&self, frame: &Frame) -> bool {
        let closed = |e: &Expr| e.constant(frame);
        match self {
            Expr::Empty(..)
            | Expr::Literal(..)
            | Expr::Key(_)
            | Expr::IndexLiteral(_)
            | Expr::Number(..)
            | Expr::Kind(..) => true,
            Expr::Name(key) => {
                if let Some(local) = frame.locals.bindings.get(key) {
                    return local.constant;
                }
                if let Some(capture) = frame.captures.get(key) {
                    return capture.is_some();
                }
                frame.depth > 0 && frame.module.constants.contains_key(key)
            }
            Expr::Tag { value, .. } => value.as_deref().is_none_or(closed),
            Expr::Negate(x, _) => closed(x),
            Expr::Binary(x, _, y, _) => closed(x) && closed(y),
            Expr::Tuple(xs) | Expr::Set(xs, _) | Expr::Range(xs, _, _) => xs.iter().all(closed),
            Expr::Record(xs) => xs.iter().all(|(_, _, x)| closed(x)),
            Expr::Map { entries, .. } => entries.iter().all(|(k, v)| closed(k) && closed(v)),
            Expr::Matrix(rows, _) | Expr::Table { rows, .. } => rows.iter().flatten().all(closed),
            _ => false,
        }
    }
}

// Graph specialization reads the already resolved declarations. Keep the
// module and its validated contracts immutable after linking.
impl Module {
    /// A declaration retains its kind after a move. Lowering its producer
    /// needs the declaration, never the right to read its former value.
    pub(crate) fn storage_kind(&self, name: &str) -> Option<&Kind> {
        self.checked
            .bindings
            .get(name)
            .map(|binding| binding.value.kind())
    }

    pub(crate) fn retained_intervals(&self) -> &BTreeMap<String, Arc<ReceiverSizes>> {
        &self.checked.retained_intervals
    }

    pub(crate) fn context_for_provider(&self, provider: &str) -> Option<&str> {
        self.contexts
            .keys()
            .find(|name| self.context_provider(name) == Some(provider))
            .map(String::as_str)
    }

    pub(crate) fn context_provider(&self, name: &str) -> Option<&str> {
        match &self.contexts.get(name)?.data {
            Data::Context(provider) => Some(provider),
            _ => None,
        }
    }

    pub(crate) fn linked_callables(&self) -> impl Iterator<Item = &Callable> {
        #[cfg(test)]
        super::callback_probes::resolution("linked inventory");
        #[cfg(test)]
        super::decision_probes::selector_lookup("linked inventory");
        self.symbols.values().filter_map(|s| match s {
            Export::Function(f) => Some(f),
            _ => None,
        })
    }

    /// Resolve an implementation leaf only against its owner's declarations.
    /// Imported aliases and the catalog cannot supply an implementation.
    pub(crate) fn implementation_name(&self, leaf: &str) -> Option<&str> {
        let decoded;
        let name = if leaf.contains('_') {
            decoded = leaf.replace('_', "/");
            decoded.as_str()
        } else {
            leaf
        };
        self.functions.get(name).map(|f| f.name.as_str())
    }

    pub(crate) fn callable(&self, name: &str) -> Option<&Callable> {
        #[cfg(test)]
        super::callback_probes::resolution(name);
        #[cfg(test)]
        super::decision_probes::selector_lookup(name);
        match self.symbols.get(name)? {
            Export::Function(f) => Some(f),
            _ => None,
        }
    }

    /// Keep the source order and anchors of live value exports. Type and
    /// callable exports are interface entries and consume no output slots.
    pub(crate) fn value_exports(&self) -> impl Iterator<Item = &ExportDeclarationSyntax> {
        self.selections.iter().filter_map(|(name, site)| {
            matches!(self.exports.values.get(name), Some(Export::Value(_))).then_some(site)
        })
    }

    pub(crate) fn is_recursive(&self, name: &str) -> bool {
        self.recursive.contains(name)
    }

}
