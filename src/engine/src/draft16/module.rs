use super::*;

fn bracketed(text: &str) -> Option<&str> {
    text.strip_prefix('<')?.strip_suffix('>')
}

impl Module {
    // Import discovery and binding must agree on which canonical paths
    // come from the host catalog rather than another source module.
    pub(crate) fn catalog_exports(module: &str) -> &'static [&'static str] {
        match module {
            "map" => &["map/keys"],
            "sequence" => &["sequence/length"],
            "set" => &["set/proper-subset", "set/not-equals"],
            "math" => mech_core::DIMENSIONLESS_MATH_FUNCTIONS,
            "combinatorics" => &["combinatorics/n-choose-k"],
            _ => &[],
        }
    }

    pub(super) fn empty(name: &str) -> Result<Self> {
        identifier(name)?;
        Ok(Self {
            name: name.into(),
            kinds: Kinds::new(name),
            exports: Interface {
                version: 16,
                module: name.into(),
                kinds: BTreeMap::new(),
                values: BTreeMap::new(),
            },
            functions: BTreeMap::new(),
            instances: Default::default(),
            symbols: BTreeMap::new(),
            dependencies: BTreeMap::new(),
            specializations: vec![],
            selections: vec![],
            locations: BTreeMap::new(),
            builtins: BTreeMap::new(),
            handlers: BTreeMap::new(),
            handler_positions: BTreeMap::new(),
            handler_contracts: BTreeMap::new(),
            schedule: None,
            #[cfg(test)]
            instance: Arc::new(()),
            contexts: BTreeMap::new(),
            requirements: vec![],
            globals: vec![],
            constants: BTreeMap::new(),
            checked: State::default(),
            writes: Bound::ZERO,
        })
    }

    #[cfg(feature = "compiler")]
    pub(super) fn collect(
        name: &str,
        statements: Vec<syntax::Statement>,
        imports: &[Interface],
    ) -> Result<Self> {
        use syntax::Form;
        let mut m = Self::empty(name)?;
        let mut kinds = vec![];
        let mut declarations = BTreeMap::new();
        let mut contexts = vec![];
        let mut handlers = BTreeMap::new();
        let mut globals = vec![];
        let mut functions = vec![];
        for stmt in statements {
            let line = stmt.line;
            match stmt.form {
                Form::Import { selector, alias } => m
                    .import(&selector, alias.as_deref(), imports, line)
                    .map_err(|e| format!("{name}:{line}: {e}"))?,
                Form::Export(s) => m.selections.push(s),
                Form::Handler { event, statements } => {
                    m.handler_positions.insert(event.clone(), globals.len());
                    if handlers.insert(event.clone(), statements).is_some() {
                        return Err(format!("duplicate handler {event}"));
                    }
                }
                Form::Kind {
                    name: lhs,
                    value,
                    nominal,
                } => {
                    let key = m
                        .kinds
                        .reserve_declaration(&lhs)
                        .map_err(|e| format!("{name}:{line}: {e}"))?;
                    if let Some(previous) = declarations.insert(key.clone(), line) {
                        return Err(format!(
                            "{name}:{line}: duplicate kind '{key}' first declared on line {previous}"
                        ));
                    }
                    kinds.push((key, lhs, value, nominal, line));
                }
                Form::Function(f) => functions.push((f, line)),
                Form::Context {
                    name,
                    provider,
                    view,
                } => contexts.push((name, provider, view, line)),
                _ => globals.push(stmt),
            }
        }
        // Resolve alias dependencies only in the defining module. A pass with
        // no successful declaration leaves a cycle or a missing dependency.
        while !kinds.is_empty() {
            let before = kinds.len();
            let mut retry = vec![];
            let mut diagnostics = Vec::new();
            for (key, lhs, rhs, nominal, line) in kinds {
                if let Err(error) = m.kinds.declare(&lhs, &rhs, nominal) {
                    diagnostics.push(format!("{name}:{line}: {lhs}: {error}"));
                    retry.push((key, lhs, rhs, nominal, line));
                    continue;
                }
                if nominal {
                    let key = key.as_str();
                    let decl = m.kinds.export(key)?;
                    if stores_context(&decl.kind) {
                        return Err(format!("{lhs} cannot store a context"));
                    }
                    if key.contains('/')
                        && matches!(decl.kind, Kind::Nominal { .. } | Kind::Dimension(_))
                    {
                        return Err(format!(
                            "line {line}: declaration {key} would alias a qualified origin"
                        ));
                    }
                    if matches!(decl.kind, Kind::Nominal { .. }) {
                        m.add_symbol(key, Export::Constructor(decl), line)?;
                    }
                }
            }
            if retry.len() == before {
                return Err(diagnostics.join("\n"));
            }
            kinds = retry;
        }
        // Payloads may name units or aliases declared in this module.
        for (key, provider, view, line) in contexts {
            m.context(&key, &provider, &view)
                .map_err(|e| format!("{name}:{line}: {e}"))?;
        }
        for (f, line) in functions {
            let f = m.lower_function(f, line)?;
            m.register_function(f, line)?;
        }
        m.globals = m.lower_block(globals)?;
        for (event, body) in handlers {
            let body = m.lower_block(body)?;
            m.handlers.insert(event, body);
        }
        Ok(m)
    }

    pub(super) fn register_function(&mut self, f: Function, line: usize) -> Result<()> {
        // Qualified call spellings belong to imports. The last component
        // of an implementation origin always names one local declaration.
        if f.name.contains('/') {
            return Err(format!(
                "line {line}: function declaration {} cannot contain /",
                f.name
            ));
        }
        let symbol = Callable {
            origin: format!("{}/{}", self.name, f.name),
            signature: f.signature.clone(),
            summary: Summary::empty(),
        };
        if self.functions.contains_key(&f.name) {
            return Err(format!("duplicate function {} on line {line}", f.name));
        }
        self.add_symbol(&f.name, Export::Function(symbol), line)?;
        self.functions.insert(f.name.clone(), f);
        Ok(())
    }

    #[cfg(feature = "compiler")]
    pub(super) fn signature(&self, f: &syntax::Function, line: usize) -> Result<Signature> {
        let name = &self.name;
        let mut scope = self.kinds.clone();
        let mut inputs = vec![];
        for (key, k) in &f.inputs {
            let p = scope.parameter(key, k)?;
            if key.starts_with('@') != matches!(p.kind, Kind::Context(_)) {
                return Err(format!(
                    "{name}:{line}: context inputs must use @ and a context view"
                ));
            }
            scope.bind_parameters(&p.kind)?;
            inputs.push(p);
        }
        let result = scope.resolve(&f.result)?;
        if stores_context(&result) {
            return Err("a context cannot escape a call".into());
        }
        let signature = Signature {
            inputs,
            result: Box::new(result),
            writes: Some(0),
        };
        signature
            .validate()
            .map_err(|e| format!("{name}:{line}: {e}"))?;
        Ok(signature)
    }

    fn add_symbol(&mut self, name: &str, item: Export, line: usize) -> Result<()> {
        identifier(name)?;
        if let Some(origin) = self.builtins.get(name) {
            return Err(format!(
                "{}:{line}: {name} conflicts with {origin} on line {}",
                self.name, self.locations[name]
            ));
        }
        if let Some(other) = self.symbols.get(name) {
            if other != &item {
                let origin = |s: &Export| match s {
                    Export::Constructor(d) => format!("constructor from {}", d.origin()),
                    Export::Function(f) => format!("function {}", f.origin),
                };
                return Err(format!(
                    "{}:{line}: {} conflicts with {} on line {}. Qualify or rename {name}.",
                    self.name,
                    origin(&item),
                    origin(other),
                    self.locations[name]
                ));
            }
            return Ok(());
        }
        self.locations.insert(name.into(), line);
        self.symbols.insert(name.into(), item);
        Ok(())
    }

    #[cfg(feature = "compiler")]
    fn context(&mut self, name: &str, provider: &str, view: &str) -> Result<()> {
        identifier(name.trim_start_matches('@'))?;
        let Kind::Context(access) = self.kinds.resolve(&format!("<@{view}>"))? else {
            return Err("expected a context view".into());
        };
        self.bind_view(name, provider, access)
    }

    pub(super) fn bind_view(
        &mut self,
        name: &str,
        provider: &str,
        mut access: Vec<Access>,
    ) -> Result<()> {
        let origin = self
            .contexts
            .get(provider)
            .and_then(|v| match &v.data {
                Data::Context(id) => Some(id.as_str()),
                _ => None,
            })
            .unwrap_or(provider);
        if matches!(origin, "cli/args" | "cli://cli/args" | "cli://args")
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
                let allowed = parent
                    .iter()
                    .find(|c| {
                        if a.payload.is_none() {
                            let mut x = a.clone();
                            x.payload = c.payload.clone();
                            c.covers(&x)
                        } else {
                            c.covers(a)
                        }
                    })
                    .ok_or_else(|| format!("{provider} does not authorize {}", a.path))?;
                a.payload = allowed.payload.clone();
            }
            id.clone()
        } else {
            for a in &mut access {
                if a.payload.is_none() {
                    a.payload = match (provider, a.operation.as_str()) {
                        ("cli://cli/args" | "cli://args", ":read")
                        | (
                            "cli/stdout" | "cli://cli/stdout" | "cli://stdout" | "cli://cli/stderr",
                            ":write",
                        ) => Some(Kind::String),
                        ("time://clock/clock", ":read") => {
                            Some(Kind::Numeric(NumericKind::scalar(Repr::F64)))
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
        if matches!(id.as_str(), "cli/args" | "cli://cli/args" | "cli://args") {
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

    pub(super) fn import(
        &mut self,
        selector: &str,
        alias: Option<&str>,
        imports: &[Interface],
        line: usize,
    ) -> Result<()> {
        if let Some(name) = alias.filter(|a| a.starts_with('@')) {
            identifier(&name[1..])?;
            let port = |operation: &str, path: &str| Access {
                operation: operation.into(),
                path: path.into(),
                payload: Some(Kind::String),
            };
            let view = match selector {
                "cli/stdout" | "cli/stderr" => vec![port(":write", "line"), port(":write", "text")],
                "cli/args" | "cli/env" => vec![port(":read", "*")],
                _ => return Err(format!("unresolved provider {selector}")),
            };
            return self.bind_view(name, selector, view);
        }
        // A local call alias changes only the call spelling. Projection
        // resolution still uses the member of the canonical export.
        let (module, selection) = selector.split_once('/').unwrap_or((selector, ""));
        let catalog = Self::catalog_exports(module);
        if !catalog.is_empty() {
            let group = selection
                .strip_prefix('{')
                .and_then(|x| x.strip_suffix('}'));
            if alias.is_some() && (group.is_some() || matches!(selection, "" | "*")) {
                return Err("rename one selected item at a time".into());
            }
            let exports = if matches!(selection, "" | "*") {
                catalog.to_vec()
            } else {
                group
                    .unwrap_or(selection)
                    .split(',')
                    .map(|key| {
                        catalog
                            .iter()
                            .copied()
                            .find(|path| path.rsplit('/').next() == Some(key))
                            .ok_or_else(|| format!("missing export {module}/{key}"))
                    })
                    .collect::<Result<Vec<_>>>()?
            };
            for path in exports {
                let local = alias.unwrap_or_else(|| {
                    if selection.is_empty() {
                        path
                    } else {
                        path.rsplit('/').next().unwrap()
                    }
                });
                identifier(local)?;
                if self.symbols.contains_key(local)
                    || self.builtins.get(local).is_some_and(|old| *old != path)
                {
                    return Err(format!(
                        "{}:{line}: {path} conflicts with {local} on line {}",
                        self.name, self.locations[local]
                    ));
                }
                self.builtins.insert(local.into(), path);
                self.locations.entry(local.into()).or_insert(line);
            }
            return Ok(());
        }
        let external = imports
            .iter()
            .filter(|i| {
                selector == i.module
                    || selector
                        .strip_prefix(&i.module)
                        .is_some_and(|s| s.starts_with('/'))
            })
            .max_by_key(|i| i.module.len())
            .ok_or_else(|| format!("missing module for {selector}"))?;
        external.validate()?;
        self.dependencies
            .insert(external.module.clone(), external.clone());
        let suffix = &selector[external.module.len()..];
        let mut items = vec![];
        if matches!(suffix, "" | "/*") {
            if alias.is_some() {
                return Err("rename one selected item at a time".into());
            }
            for k in external.kinds.keys() {
                items.push(format!("<{k}>"));
            }
            items.extend(external.values.keys().cloned());
        } else if let Some(group) = suffix.strip_prefix("/{").and_then(|s| s.strip_suffix('}')) {
            if alias.is_some() {
                return Err("rename one selected item at a time".into());
            }
            items.extend(group.split(',').map(str::to_owned));
        } else {
            items.push(suffix[1..].into());
        }
        for entry in items {
            let kind = bracketed(&entry);
            let key = kind.unwrap_or(&entry);
            let local = match alias {
                Some(text) if kind.is_some() != bracketed(text).is_some() => {
                    return Err(format!("selector role mismatch for {text}"));
                }
                Some(text) => bracketed(text).unwrap_or(text).to_owned(),
                None if suffix.is_empty() => format!("{}/{key}", external.module),
                None => key.to_owned(),
            };
            identifier(&local)?;
            if kind.is_some() {
                self.kinds.import(
                    &local,
                    external
                        .kinds
                        .get(key)
                        .ok_or_else(|| format!("missing export <{key}>"))?
                        .clone(),
                )?;
            } else {
                let value = external
                    .values
                    .get(key)
                    .ok_or_else(|| format!("missing export {key}"))?
                    .clone();
                if let Export::Constructor(d) = &value {
                    self.kinds.import(&local, d.clone())?;
                }
                self.add_symbol(&local, value, line)?;
            }
        }
        Ok(())
    }

    pub(super) fn check(&mut self) -> Result<()> {
        self.schedule = self.resolve_schedule();
        // Only immutable, closed initializers can enter the lexical environment
        // of a named function. Never capture a context or a sampled value.
        let mut frame = Frame::new(self, 0);
        // This preparatory walk discovers captures. The definitive pass
        // records calls only after recursive effect summaries stabilize.
        frame.recording = false;
        for stmt in &self.globals {
            if let Form::Define {
                mutable: false,
                value,
                ..
            } = &stmt.form
                && value.constant(&frame)
            {
                frame.statement(stmt, None)?;
            }
        }
        let mut constants = BTreeMap::new();
        for (key, b) in frame.locals.bindings {
            if !b.value.kind.affine() && b.value.materialized() {
                constants.insert(key, b.value);
            }
        }
        self.constants = constants;
        let mut graph = BTreeMap::<String, BTreeSet<String>>::new();
        let mut stable = false;
        let mut requests = vec![];
        for _ in 0..=self.functions.len() * 2 + 2 {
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
                    changes.push((name.clone(), Summary::open(&open)?));
                    continue;
                }
                frame
                    .check_instance(body, sig)
                    .map_err(|e| format!("{} in {name}: {e}", self.locations[name]))?;
                requests.extend(frame.specializations);
                graph.insert(name.clone(), frame.flow.calls.clone());
                let mut summary = frame.flow.summary(sig)?;
                if summary.writes != Bound::ZERO && recursive(&graph, name) {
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
                break;
            }
        }
        if !stable {
            return Err("unable to establish recursive function effects".into());
        }
        let mut frame = Frame::new(self, 0);
        // Resolve mutable reads against the declared kind. The dependency
        // pass determines which equations consume the new version.
        // Neither is fixed at the value used to initialize the state.
        let boundaries = self
            .handler_positions
            .values()
            .copied()
            .collect::<BTreeSet<_>>();
        for (i, stmt) in self.globals.iter().enumerate() {
            if boundaries.contains(&i) {
                frame.enter_turn();
            }
            frame.block(std::slice::from_ref(stmt), None)?;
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
        let writes = frame.flow.writes();
        let mut requirements = frame.flow.actions.clone();
        requests.append(&mut frame.specializations);
        self.checked = frame.finish()?;
        self.writes = writes;
        for item in &self.selections {
            if let Some(name) = bracketed(item) {
                self.exports
                    .kinds
                    .insert(name.into(), self.kinds.export(name)?);
            } else {
                let symbol = self
                    .symbols
                    .get(item)
                    .ok_or_else(|| format!("cannot export unknown value {item}"))?;
                if let Export::Constructor(decl) = symbol {
                    self.exports.kinds.insert(item.clone(), decl.clone());
                }
                self.exports.values.insert(item.clone(), symbol.clone());
            }
        }
        self.handler_contracts = self.check_handlers(&mut requests, &mut requirements)?;
        for (name, contract) in &self.handler_contracts {
            self.handler_positions.insert(name.clone(), contract.entry);
        }
        self.requirements = requirements;
        self.specializations = requests;
        self.exports.validate()
    }
}

fn recursive(graph: &BTreeMap<String, BTreeSet<String>>, root: &str) -> bool {
    let mut visited = BTreeSet::new();
    let mut stack = vec![root];
    while let Some(name) = stack.pop() {
        if let Some(calls) = graph.get(name) {
            if calls.contains(root) {
                return true;
            }
            stack.extend(
                calls
                    .iter()
                    .filter(|k| visited.insert(k.as_str()))
                    .map(String::as_str),
            );
        }
    }
    false
}

pub(super) trait Closed {
    fn constant(&self, frame: &Frame) -> bool;
}
impl Closed for Expr {
    fn constant(&self, frame: &Frame) -> bool {
        let closed = |e: &Expr| e.constant(frame);
        match self {
            Expr::Empty | Expr::Text(_) | Expr::Number(..) | Expr::Kind(_) | Expr::Bool(_) => true,
            Expr::Name(key) => {
                if let Some(local) = frame.locals.bindings.get(key) {
                    return local.constant;
                }
                if let Some(capture) = frame.captures.get(key) {
                    return capture.is_some();
                }
                frame.depth > 0 && frame.module.constants.contains_key(key)
            }
            Expr::Negate(x) => closed(x),
            Expr::Binary(x, _, y, _) => closed(x) && closed(y),
            Expr::Tuple(xs) | Expr::Set(xs) => xs.iter().all(closed),
            Expr::Record(xs) => xs.iter().all(|(_, x)| closed(x)),
            Expr::Map(xs) => xs.iter().all(|(k, v)| closed(k) && closed(v)),
            Expr::Matrix(rows) | Expr::Table { rows, .. } => rows.iter().flatten().all(closed),
            _ => false,
        }
    }
}

// Graph specialization reads the already resolved declarations. Keep the
// module and its validated contracts immutable after linking.
#[cfg(feature = "compiler")]
impl Module {
    pub(crate) fn straight_line_entry(&self) -> Option<&[Statement]> {
        self.handlers.is_empty().then_some(self.globals.as_slice())
    }

    /// A declaration retains its kind after a move. Lowering its producer
    /// needs the declaration, never the right to read its former value.
    pub(crate) fn storage_kind(&self, name: &str) -> Option<&Kind> {
        self.checked
            .bindings
            .get(name)
            .map(|binding| binding.value.kind())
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
        self.symbols.values().filter_map(|s| match s {
            Export::Function(f) => Some(f),
            _ => None,
        })
    }

    pub(crate) fn callable(&self, name: &str) -> Option<&Callable> {
        match self.symbols.get(name)? {
            Export::Function(f) => Some(f),
            _ => None,
        }
    }

    pub(crate) fn callable_origin(&self, name: &str) -> Option<&str> {
        Some(&self.callable(name)?.origin)
    }
}
