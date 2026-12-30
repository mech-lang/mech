//! Emit the checked module in declaration order into the ordinary source graph.
//! Contexts and callees remain compile-time references. Fixed-scale arithmetic
//! and deferred sends use the same operations as unannotated source.
use super::*;
use crate::artifact::CallbackSelector;
use crate::draft16::{
    Body, Bound, CheckedOperation, Destination, Dispatch, Expr, Form, Kind, Module, NumericKind,
    Program, ProviderAction, Repr, Size, Statement,
};
use crate::draft16::{HostCallback, Optimizations, Signature};
use mech_core::{ExecutionResourceRequest, ResourceIntent};
use sha2::{Digest, Sha256};

#[derive(Clone)]
enum Operand<'a> {
    // Static magnitude evidence belongs to this exact immutable binding.
    Value(PendingValue, &'a Kind, Option<&'a crate::draft16::Number>),
    Function(&'a str, Option<&'a crate::draft16::Signature>),
    Lambda(
        &'a Module,
        &'a crate::draft16::CheckedLambda,
        Box<Closure<'a>>,
    ),
    Selector(Slot<'a>),
    Context {
        provider: &'a str,
        name: &'a str,
    },
}

/// Lexical data available when a function literal is formed. Never copy
/// the caller's slot, context, or retained state environment into a body.
type Closure<'a> = Scope<'a>;

impl<'a> Operand<'a> {
    fn lambda(
        home: &'a Module,
        checked: &'a crate::draft16::CheckedLambda,
        scope: &Scope<'a>,
        syntax: &SyntaxNode,
    ) -> Result<Self, SourceSemanticError> {
        let mut closure = Closure::default();
        for name in &checked.constants {
            let key = name.as_str();
            let Some(value @ Operand::Value(..)) = scope.get(key) else {
                return Err(internal(
                    SourceSemanticAnchor::for_node(syntax),
                    format!("missing checked capture {name}"),
                ));
            };
            closure.insert(key, value.clone());
        }
        Ok(Self::Lambda(home, checked, Box::new(closure)))
    }

    fn function(target: &'a crate::draft16::SelectedFunction) -> Self {
        Self::Function(&target.origin, Some(&target.signature))
    }

    // The checker only supplies a target for an immutable closed binding.
    // Neither the presence of a handler nor a call's result type can turn
    // such a binding into a replaceable host selector.
    fn declared(
        module: &'a Module,
        statement: &'a Statement,
        value: &'a Expr,
        scope: &Scope<'a>,
        syntax: &SyntaxNode,
    ) -> Result<Option<Self>, SourceSemanticError> {
        if let Expr::Lambda(_, _, site) = value {
            let literal = site.get().ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "missing checked function literal".into(),
                )
            })?;
            return Self::lambda(module, literal, scope, syntax).map(Some);
        }
        let Some(checked) = statement.checked.get() else {
            return Err(internal(
                SourceSemanticAnchor::for_node(syntax),
                "missing checked receiver".into(),
            ));
        };
        if !matches!(checked.kind, Kind::Function(_)) {
            return Ok(None);
        }
        if let Expr::Name(key) = value
            && let Some(local) = scope.get(key.as_str())
        {
            // Retain the actual version. A subsequent selector assignment
            // updates the original binding, never this saved edge.
            return Ok(Some(local.clone()));
        }
        checked
            .function
            .as_deref()
            .map(Self::function)
            .map(Some)
            .ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "missing checked function binding".into(),
                )
            })
    }

    fn binding(edge: PendingValue, checked: &'a crate::draft16::CheckedValue) -> Self {
        Self::Value(edge, &checked.kind, checked.constant.as_deref())
    }
}

#[path = "typed_scalar.rs"]
mod scalar;
use scalar::{Scalar, Scalars};

#[path = "typed_aggregates.rs"]
pub(super) mod aggregates;

#[derive(Clone)]
struct Slot<'a> {
    selected: PendingValue,
    targets: Arc<[Target<'a>]>,
}

/// The same resident selector chooses between compiled bodies and registered
/// operations. Only a linked source name may be assigned from Mech itself.
#[derive(Clone, Copy)]
enum Target<'a> {
    Source(&'a str),
    Host(&'a HostCallback),
}

// Preserve the existing serialized source identities. A tagged host
// identity can never alias an identically spelled source declaration.
impl serde::Serialize for Target<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Source(name) => serializer.serialize_str(name),
            Self::Host(host) => {
                serializer.serialize_newtype_variant("Target", 1, "Host", &host.operation)
            }
        }
    }
}

type Scope<'a> = BTreeMap<&'a str, Operand<'a>>;

/// A handler starts with the document's lexical environment. Working
/// bindings are private to this activation and only the final value of
/// each written state can escape. Host selectors follow the same rule.
#[derive(Clone, Default)]
struct Bindings<'a> {
    values: Scope<'a>,
    states: BTreeMap<&'a str, u32>,
}

impl<'a> Bindings<'a> {
    fn bind_edge(&mut self, name: &'a str, edge: PendingValue, kind: &'a Kind) {
        self.values.insert(name, Operand::Value(edge, kind, None));
    }

    fn check_publication(
        &self,
        builder: &mut SemanticBuilder,
        program: &crate::draft16::Verified<'_>,
        emission: &mut Emission,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        for (name, plan) in std::mem::take(&mut emission.pending) {
            let mut graph = Scalars {
                depth: 0,
                scope: &self.values,
                builder,
                program,
                syntax,
                emission,
            };
            let Some(Operand::Value(edge, ..)) = self.values.get(name.as_str()) else {
                return Err(graph.error("missing retained interval value"));
            };
            graph.require_receiver(*edge, &plan)?;
        }
        Ok(())
    }

    /// Resolve each operation from the checked statement, including when
    /// the receiving place is an indexed update or a replaceable function.
    fn statement(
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
        let mut graph = Scalars {
            depth: 0,
            scope: &self.values,
            builder,
            program,
            syntax,
            emission,
        };
        if graph.provider_update(module, statement)? {
            return Ok(None);
        }
        let (name, expr) = match &statement.form {
            Form::Evaluate(v) | Form::Destructure { value: v, .. } => (None, v),
            Form::Define {
                name,
                value,
                mutable,
                ..
            } => {
                if *mutable && graph.emission.trigger.is_some() {
                    return Err(SourceSemanticError {
                        code: "source-semantics/activation-mutable-definition",
                        message: "an activation body cannot declare mutable state".into(),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    });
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
                    SemanticBuilder::check_trigger_write(root, &trigger.name, syntax)?;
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
                        .position(|t| matches!(t, Target::Source(n) if Some(*n) == module.callable_origin(key)))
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
                let next = graph.builder.retained_storage(next, kind, syntax)?;
                writes.insert(state, next);
                self.bind_edge(root, next, kind);
                return Ok(Some(Operand::Value(next, kind, None)));
            }
            _ => return Err(graph.error("an unresolved statement")),
        };
        let checked = statement
            .checked
            .get()
            .ok_or_else(|| graph.error("missing checked receiver"))?;
        let value = if let Some(target) =
            Operand::declared(module, statement, expr, &self.values, syntax)?
        {
            target
        } else {
            let edge = match initializer {
                Some(edge) => edge,
                // The seed is used once. A live check must read the actual
                // state slot, never compare the seed with a later bound.
                None if checked.witnesses.checks.interval.is_some()
                    && matches!(statement.form, Form::Define { mutable: true, .. }) =>
                {
                    graph.value(module, expr, &checked.kind, checked.site)?
                }
                None => graph.checked_value(module, expr, checked)?,
            };
            // A declaration initialized from a retained cell observes its
            // current version. Aliasing the slot would expose later writes
            // and cannot serve as another cell's activation initializer.
            let edge = if name.is_some() {
                graph
                    .builder
                    .read_document_binding(PendingBinding::Value(edge), syntax)?
            } else {
                edge
            };
            Operand::binding(edge, checked)
        };
        if let Some(name) = name {
            self.values.insert(name, value.clone());
        } else if matches!(statement.form, Form::Destructure { .. }) {
            let members = graph.tuple_bindings(module, statement, &value)?;
            self.values.extend(members);
        }
        Ok(Some(value))
    }
}

/// Compiler evidence for the active entry. Physical resource nodes remain
/// ordinary graph operations. Calls share the specialization budget.
struct Emission {
    remaining: usize,
    requirements: Vec<crate::draft16::ProviderAccess>,
    used: BTreeSet<usize>,
    samples: BTreeMap<String, PendingValue>,
    pending: BTreeMap<String, Arc<crate::draft16::ReceiverSizes>>,
    writes: Bound,
    guard: Option<PendingValue>,
    trigger: Option<Trigger>,
}

struct Trigger {
    name: String,
    edge: PendingValue,
}

impl Emission {
    fn new() -> Self {
        Self {
            remaining: numeric_emission::SPECIALIZATION_BUDGET,
            requirements: Vec::new(),
            used: BTreeSet::new(),
            samples: BTreeMap::new(),
            pending: BTreeMap::new(),
            writes: Bound::ZERO,
            guard: None,
            trigger: None,
        }
    }
}

/// One graph keeps state identities and producer edges for every requested
/// document. Only single-document projections expose interactive symbols.
#[derive(Default)]
struct DocumentEdges<'a> {
    root: Option<usize>,
    state_keys: BTreeMap<u32, SemanticIdentity>,
    selectors: BTreeMap<u32, CallbackSelector>,
    observed: BTreeMap<String, (PendingValue, &'a Kind, ExecutionResourceRequest)>,
    bindings: Vec<(&'a str, PendingValue, Option<[u8; 32]>)>,
    retained: Option<SemanticIdentity>,
    slots: Vec<(
        SourceDocumentOutputKind,
        &'a SyntaxNode,
        PendingValue,
        &'a Kind,
    )>,
}

enum Publication<'p> {
    Document(
        &'p BTreeSet<String>,
        &'p [mech_syntax::document::ExportDeclarationSyntax],
    ),
    Ordered,
}

struct Inliner<'a, 'd> {
    modules: &'a crate::draft16::Verified<'a>,
    interactive: bool,
    hosts: Vec<&'a HostCallback>,
    builder: SemanticBuilder,
    source: &'d SyntaxNode,
    emission: Emission,
    options: Optimizations,
}

impl CanonicalSourceFrontend {
    /// Expose lexical bindings of a single interactive document. This is
    /// independent of retaining a prior result at an edit boundary.
    pub fn with_interactive_bindings(mut self) -> Self {
        self.interactive_bindings = true;
        self
    }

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

    /// Explicit host values enter checking through their closed schemas.
    /// Only projection binding sees samples. Never run host effects to find
    /// a declaration default or a requested static symbol.
    pub fn compile_checked_document_with_inputs(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        schemas: &BTreeMap<String, SchemaDraft>,
        external: &BTreeSet<String>,
        published: &BTreeSet<String>,
        options: Optimizations,
    ) -> Result<(CanonicalSourceProgram, Option<CanonicalSourceProgram>), String> {
        self.compile_checked_document_with_observations(
            document,
            catalog,
            schemas,
            external,
            published,
            options,
            &BTreeMap::new(),
            |_, _| Ok(None),
        )
    }

    /// Keep admitted observations as input edges until the caller splits
    /// the live graph from its detached defaults or static selection.
    pub fn compile_checked_document_with_observations(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        schemas: &BTreeMap<String, SchemaDraft>,
        external: &BTreeSet<String>,
        published: &BTreeSet<String>,
        options: Optimizations,
        reads: &BTreeMap<String, ExecutionResourceRequest>,
        resolve: impl FnMut(&str, &str) -> Result<Option<(String, BuiltinScalarKind)>, String>,
    ) -> Result<(CanonicalSourceProgram, Option<CanonicalSourceProgram>), String> {
        self.compile_document_projection(
            "main",
            document,
            catalog,
            schemas,
            external,
            published,
            options,
            Some(reads),
            None,
            resolve,
        )
    }

    /// A snapshot has a closed value namespace supplied by the resolver.
    /// Check the original declarations and retain every exported edge.
    pub fn compile_document_projection(
        &self,
        entry: &str,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        schemas: &BTreeMap<String, SchemaDraft>,
        external: &BTreeSet<String>,
        published: &BTreeSet<String>,
        options: Optimizations,
        reads: Option<&BTreeMap<String, ExecutionResourceRequest>>,
        value_modules: Option<&BTreeSet<String>>,
        resolve: impl FnMut(&str, &str) -> Result<Option<(String, BuiltinScalarKind)>, String>,
    ) -> Result<(CanonicalSourceProgram, Option<CanonicalSourceProgram>), String> {
        self.compile_document_projection_with_schemas(
            entry,
            document,
            catalog,
            schemas,
            external,
            published,
            options,
            reads,
            value_modules,
            document_lowering::scalar_read_schemas(resolve),
        )
    }

    /// Keep the provider's exact schema through both static and live projections.
    pub fn compile_document_projection_with_schemas(
        &self,
        entry: &str,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        schemas: &BTreeMap<String, SchemaDraft>,
        external: &BTreeSet<String>,
        published: &BTreeSet<String>,
        options: Optimizations,
        reads: Option<&BTreeMap<String, ExecutionResourceRequest>>,
        value_modules: Option<&BTreeSet<String>>,
        resolve: impl FnMut(&str, &str) -> Result<Option<(String, SchemaDraft)>, String>,
    ) -> Result<(CanonicalSourceProgram, Option<CanonicalSourceProgram>), String> {
        self.compile_document_projection_with_grants(
            entry, document, catalog, schemas, external, published, options,
            reads, None, value_modules, resolve,
        )
    }

    /// A live input projection can retain a deferred write in the artifact.
    /// A detached snapshot has no write grants, even for an inactive arm.
    pub fn compile_document_projection_with_grants(
        &self,
        entry: &str,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        schemas: &BTreeMap<String, SchemaDraft>,
        external: &BTreeSet<String>,
        published: &BTreeSet<String>,
        options: Optimizations,
        reads: Option<&BTreeMap<String, ExecutionResourceRequest>>,
        writes: Option<&BTreeMap<String, ExecutionResourceRequest>>,
        value_modules: Option<&BTreeSet<String>>,
        resolve: impl FnMut(&str, &str) -> Result<Option<(String, SchemaDraft)>, String>,
    ) -> Result<(CanonicalSourceProgram, Option<CanonicalSourceProgram>), String> {
        let mut module = Module::empty(
            entry,
            document.syntax(),
            CatalogScope::new(Some(catalog.clone()))?,
        )?;
        module.external_definitions.clone_from(external);
        module.planning_reads = reads.cloned();
        let mut exports = Vec::new();
        let module = self.collect_checked_module(
            document,
            Default::default(),
            module,
            Some(schemas),
            value_modules,
            (reads.is_some() && value_modules.is_some()).then_some(&mut exports),
            resolve,
        )?;
        if reads.is_some() {
            for action in module.requirements() {
                if action.protocol == ProviderAction::Sample {
                    continue;
                }
                let context = module
                    .context_for_provider(&action.provider)
                    .ok_or("missing provider context")?;
                let request = action.request(context)?;
                if action.protocol == ProviderAction::Take
                    || !writes.is_some_and(|grants| grants.values().any(|grant| *grant == request))
                {
                    return Err("explicit host projections cannot detach an effect".into());
                }
            }
        }
        let mut program = Program::default();
        program.link(module)?;
        let mut projection = (!external.is_empty()).then(output_projection::InputDefaults::default);
        let graph = self
            .emit_checked_graph(
                &[(0, entry, document.clone())],
                1,
                &program,
                catalog,
                options,
                Publication::Document(published, &exports),
                projection.as_mut(),
            )
            .map_err(|e| e.to_string())?;
        // Host samples store the representation alone. A synthetic output
        // can carry a unit even when the caller selected no named quantity.
        for name in published {
            if let Some(output) = graph.named_output(name)
                && graph.output_keys.contains_key(&(output as u32))
            {
                return Err(format!("host port {name} would lose its checked kind"));
            }
        }
        if let Some(projection) = projection {
            let (live, init) = projection.split(graph).map_err(|e| e.to_string())?;
            Ok((live, Some(init)))
        } else {
            Ok((graph, None))
        }
    }

    pub fn compile_checked_graph(
        &self,
        document: &DocumentSyntax,
        program: &Program,
        entry: &str,
        catalog: Arc<mech_core::FunctionCatalog>,
        options: crate::draft16::Optimizations,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_checked_roots(&[(0, entry, document.clone())], program, catalog, options)
    }

    /// Requested roots in caller order. Hidden modules are linked through
    /// the same program and only contribute their checked declarations.
    pub fn compile_checked_roots(
        &self,
        roots: &[(usize, &str, DocumentSyntax)],
        program: &Program,
        catalog: Arc<mech_core::FunctionCatalog>,
        options: Optimizations,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_resolved_sources(roots, roots.len(), program, catalog, options)
    }

    /// The retained source graph is in dependency order. Request indices
    /// identify the public documents and their order in the product.
    pub fn compile_resolved_sources(
        &self,
        roots: &[(usize, &str, DocumentSyntax)],
        requested: usize,
        program: &Program,
        catalog: Arc<mech_core::FunctionCatalog>,
        options: Optimizations,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        let empty = BTreeSet::new();
        let publication = if requested == 1
            && roots.iter().any(|(id, name, _)| {
                *id == 0 && program.module(name).is_some_and(|m| m.ordered.is_none())
            }) {
            Publication::Document(&empty, &[])
        } else {
            Publication::Ordered
        };
        self.emit_checked_graph(
            roots,
            requested,
            program,
            catalog,
            options,
            publication,
            None,
        )
    }

    fn emit_checked_graph(
        &self,
        roots: &[(usize, &str, DocumentSyntax)],
        requested: usize,
        program: &Program,
        catalog: Arc<mech_core::FunctionCatalog>,
        options: Optimizations,
        publication: Publication<'_>,
        projection: Option<&mut output_projection::InputDefaults>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        let source =
            document_lowering::first_retained_root(roots.iter().find(|r| r.0 == 0).map(|r| &r.2))?;
        let anchor = SourceSemanticAnchor::for_node(source);
        let mut entries = Vec::with_capacity(roots.len());
        let mut identities = BTreeSet::new();
        let mut previous = None;
        let mut live = BTreeSet::new();
        // A callable alone uses the defining module's checked body. A value
        // also needs its producer in the live graph, once per resolved URI.
        for (id, name, _) in roots.iter().rev() {
            if *id < requested || live.contains(name) {
                let module = program
                    .module(name)
                    .ok_or_else(|| internal(anchor, format!("unlinked entry {name}")))?;
                live.insert(*name);
                live.extend(
                    module
                        .value_imports
                        .values()
                        .map(|(owner, _)| owner.as_str()),
                );
            }
        }
        if requested == 0 || requested > roots.len() {
            return Err(internal(
                anchor,
                "invalid number of requested sources".into(),
            ));
        }
        let mut emitted = BTreeSet::new();
        for (identity, name, document) in roots {
            if *identity >= roots.len() || !identities.insert(*identity) {
                return Err(internal(anchor, "invalid resolved source identity".into()));
            }
            reject_recovered_syntax(document)?;
            let site = SourceSemanticAnchor::for_node(document.syntax());
            let module = program
                .module(name)
                .ok_or_else(|| internal(site, format!("unlinked entry {name}")))?;
            if !module.matches_source(document.syntax())
                || module.ieee_intermediates != self.ieee_intermediates
            {
                return Err(SourceSemanticError {
                    code: "source-semantics/stale-module",
                    message: format!("recheck {name} after changing its source or float policy"),
                    anchor: site,
                });
            }
            if !live.contains(name) {
                continue;
            }
            let publish = *identity < requested;
            if publish {
                match publication {
                    Publication::Ordered
                        if module.follows(previous) && self.retained_result_boundary.is_none() => {}
                    Publication::Document(..) if module.ordered.is_none() => {}
                    _ => return Err(internal(site, format!("inconsistent ordered root {name}"))),
                }
                previous = Some(module);
            } else if module.ordered.is_some() && !module.follows(None) {
                return Err(internal(
                    site,
                    format!("dependency {name} inherited root scope"),
                ));
            }
            if !module
                .value_imports
                .values()
                .all(|(owner, _)| emitted.contains(owner.as_str()))
                || !emitted.insert(*name)
            {
                return Err(internal(
                    site,
                    format!("invalid value dependency order at {name}"),
                ));
            }
            entries.push((*identity, publish, module, document));
        }
        if matches!(publication, Publication::Ordered) {
            program
                .ordered_dependencies(&emitted)
                .map_err(|e| internal(anchor, e))?;
        }
        let verified = program.verify_checked(|site, message| {
            internal(
                site.map(SourceSemanticAnchor::for_node).unwrap_or(anchor),
                message,
            )
        })?;
        let mut inliner = Inliner {
            modules: &verified,
            interactive: self.interactive_bindings,
            hosts: catalog
                .resident_factories()
                .filter_map(|(_, entry)| entry.lowering_witness::<HostCallback>())
                .collect(),
            builder: SemanticBuilder::with_function_catalog(anchor, catalog.clone())?,
            source,
            emission: Emission::new(),
            options,
        };
        // Retain declarations at their defining document, including those
        // reached only through a dependency or re-export.
        inliner
            .builder
            .declaration_schemas
            .extend(program.declarations().cloned());
        inliner.builder.collection_identities = options.tagging;
        inliner.builder.ieee_intermediates = self.ieee_intermediates;
        inliner.builder.retained_result_boundary = self.retained_result_boundary;
        inliner.emit_documents(&entries, publication, projection)
    }
}

impl<'a, 'd> Inliner<'a, 'd> {
    fn callback_slot(
        &mut self,
        module: &'a Module,
        name: &str,
        signature: &'a Signature,
        initial: &str,
    ) -> Result<(u32, Slot<'a>, CallbackSelector), SourceSemanticError> {
        // Resolve transfer modes at the call boundary, before selecting
        // the implementation. The alternatives share those argument edges.
        // The selector must preserve the declared modes even for a target
        // that never reads a consuming input.
        let first = module
            .callable_origin(initial)
            .ok_or_else(|| self.unsupported("unknown initial callback"))?;
        let mut choices = Vec::new();
        let mut targets = Vec::new();
        let mut seen = BTreeSet::new();
        let linked = module
            .linked_callables()
            .map(|f| (f, Target::Source(f.origin.as_str())));
        let registered = self
            .hosts
            .iter()
            .filter(|host| host.slot == name)
            .map(|&host| (&host.callable, Target::Host(host)));
        for (f, target) in linked.chain(registered) {
            let origin = f.origin.as_str();
            let (home, key) = origin
                .rsplit_once('/')
                .ok_or_else(|| self.unsupported("missing callback origin"))?;
            let public = match target {
                Target::Host(_) => {
                    if self.modules.module(home).is_some() || !seen.insert(origin) {
                        return Err(self.unsupported("ambiguous host callback origin"));
                    }
                    true
                }
                Target::Source(_) => {
                    if !seen.insert(origin) {
                        continue;
                    }
                    let public = self.modules.module(home).is_some_and(|m| {
                        m.implementation_name(key).is_some_and(|name| {
                            m.interface()
                                .function(name)
                                .is_ok_and(|d| d.origin == origin)
                        })
                    });
                    let assigned = module.handlers.values().flatten().any(|s| {
                        matches!(&s.form, Form::Update {
                            target: Expr::Name(n), value: Expr::Name(v), ..
                        } if n == name && module.callable_origin(v) == Some(origin))
                    });
                    if origin != first && !assigned && !public {
                        continue;
                    }
                    public
                }
            };
            // Name resolution precedes type compatibility. An incompatible
            // duplicate must not redirect a request to its namesake.
            if !f.fits_slot(signature) {
                continue;
            }
            choices.push(target);
            targets.push(public.then(|| (home.to_owned(), key.to_owned())));
        }
        let start = choices
            .iter()
            .position(|v| matches!(v, Target::Source(origin) if *origin == first))
            .ok_or_else(|| self.unsupported("a callback without a compatible contract"))?;
        choices.swap(0, start);
        targets.swap(0, start);
        // A migrated selector must keep the signature, alternative order and
        // registered effects even when all physical value layouts coincide.
        let contract = Sha256::digest(
            serde_json::to_vec(&(signature, &choices))
                .map_err(|e| self.unsupported(&e.to_string()))?,
        )
        .into();
        let index = self
            .builder
            .constant_exact(SchemaBody::Index, ValueDataDraft::Index(1));
        let selected = self.builder.declare_state(name, index, self.source)?;
        let PendingValue::State(id) = selected else {
            unreachable!()
        };
        Ok((
            id,
            Slot {
                selected,
                targets: choices.into(),
            },
            CallbackSelector {
                name: name.into(),
                contract,
                targets: targets.into_boxed_slice(),
            },
        ))
    }

    /// The producer's physical value continues through the graph, including
    /// normal argument binding. Apply privacy only on its public projection.
    fn output_identity(
        kind: &Kind,
        syntax: &SyntaxNode,
    ) -> Result<Option<SemanticIdentity>, SourceSemanticError> {
        if kind.affine() {
            return Err(SourceSemanticError {
                code: "source-semantics/affine-output",
                message: "export of an affine owner requires a transfer boundary".into(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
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
            match action.protocol {
                ProviderAction::Sample => continue,
                ProviderAction::Take | ProviderAction::Assign | ProviderAction::Send => {
                    self.emission.requirements.push(action.clone());
                }
            }
        }
        Ok(())
    }

    /// A dormant target cannot discharge the public grant obligation.
    /// A disabled site contributes a typed requirement but no live intent.
    fn finish_effects(&mut self, module: &Module, limit: Bound) -> Result<(), SourceSemanticError> {
        if self.emission.writes > limit {
            return Err(self.unsupported("more actions than the checked write bound"));
        }
        for (site, action) in self.emission.requirements.iter().enumerate() {
            if self.emission.used.contains(&site) {
                continue;
            }
            let provider = action.provider.as_str();
            let alias = module
                .context_for_provider(provider)
                .ok_or_else(|| self.unsupported("a writer without a resolved provider"))?;
            let disabled = self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(false));
            if action.protocol == ProviderAction::Take {
                self.builder
                    .checked_take(action, alias, disabled, self.source)?;
                continue;
            }
            let kind = action
                .access
                .payload
                .as_ref()
                .ok_or_else(|| self.unsupported("a write without a checked payload"))?;
            let schema = SemanticBuilder::checked_payload_schema(kind, self.source)?;
            let payload = self.builder.inactive_edge(&schema, self.source)?;
            self.builder
                .checked_write(action, alias, payload, Some(disabled), self.source)?;
        }
        self.emission.trigger = None;
        Ok(())
    }

    /// A closed literal may use the declaration's checked value. Never
    /// substitute a later state sample or skip an extent obligation.
    fn literal_initializer(
        &mut self,
        module: &'a Module,
        stmt: &'a Statement,
    ) -> Option<PendingValue> {
        if !self.options.folding {
            return None;
        }
        let Form::Define { name, value, .. } = &stmt.form else {
            return None;
        };
        let receiver = stmt.checked.get()?;
        if !receiver.witnesses.is_empty() {
            return None;
        }
        let known = module.checked().initializer(name)?;
        let data = match (&receiver.kind, value) {
            // An interval literal carries its declared schema endpoint in
            // addition to the normalized arithmetic domain.
            (Kind::Numeric(k), Expr::Number(..)) if k.interval.is_none() => {
                crate::numeric_storage::data(known.number()?)?
            }
            (Kind::Matrix(element, axes), Expr::Matrix(rows, _))
                if matches!(**element, Kind::Numeric(_))
                    && axes.len() == 2
                    && axes.iter().all(|a| matches!(a, Size::Fixed(_)))
                    && rows
                        .iter()
                        .flatten()
                        .all(|cell| matches!(cell, Expr::Number(..))) =>
            {
                let items = known.items()?;
                // The checker indexes its values in column-major order.
                // A constant is serialized as logical rows. Its resident
                // reader performs the one conversion to physical lanes.
                let columns = rows.first().map_or(0, Vec::len);
                if rows.len().checked_mul(columns)? != items.len()
                    || rows.iter().any(|r| r.len() != columns)
                {
                    return None;
                }
                let mut cells = Vec::with_capacity(items.len());
                for row in 0..rows.len() {
                    for column in 0..columns {
                        let item = &items[column * rows.len() + row];
                        cells.push(crate::numeric_storage::data(item.number()?)?);
                    }
                }
                ValueDataDraft::Matrix(cells.into_boxed_slice())
            }
            _ => return None,
        };
        let schema = SemanticBuilder::checked_payload_schema(&receiver.kind, self.source).ok()?;
        Some(self.builder.constant_draft(schema, data))
    }

    fn emit_documents(
        mut self,
        entries: &[(usize, bool, &'a Module, &'d DocumentSyntax)],
        publication: Publication<'_>,
        projection: Option<&mut output_projection::InputDefaults>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        let mut env = Bindings::default();
        let mut edges = DocumentEdges::default();
        let mut results = BTreeMap::new();
        let mut exports = BTreeMap::new();
        let mut presentation = BTreeMap::new();
        let mut output_keys = BTreeMap::new();
        let mut document_outputs = Vec::new();
        let mut document_exports = Vec::new();
        let empty = BTreeSet::new();
        let published = match publication {
            Publication::Document(names, _) => names,
            Publication::Ordered => &empty,
        };
        self.builder.input_defaults = projection.as_ref().map(|_| Default::default());
        let (_, _, root, document_root) = *entries
            .iter()
            .find(|e| e.0 == 0)
            .ok_or_else(|| self.unsupported("missing root"))?;
        for &(identity, publish, module, document) in entries {
            let saved = (!publish).then(|| {
                (
                    std::mem::take(&mut env),
                    std::mem::take(&mut self.emission.samples),
                    edges.bindings.len(),
                    edges.retained.take(),
                )
            });
            edges.root =
                (!publish || matches!(publication, Publication::Ordered)).then_some(identity);
            if publish && matches!(publication, Publication::Ordered) {
                // Match the ordered checker's data scope. A selector stays
                // in the graph for replacement through its original targets,
                // but the next file cannot read or write it by alias.
                env.values.retain(|name, operand| {
                    !name.starts_with('@') && matches!(operand, Operand::Value(..))
                });
                env.states.retain(|name, _| env.values.contains_key(*name));
                self.emission
                    .samples
                    .retain(|name, _| !name.starts_with('@'));
            }
            self.source = document.syntax();
            self.builder.anchor = SourceSemanticAnchor::for_node(self.source);
            self.builder.local_fsms.clear();
            self.builder.install_machines(module);
            for (local, (owner, key)) in &module.value_imports {
                let edge = exports
                    .get(&(owner.as_str(), key.as_str()))
                    .copied()
                    .ok_or_else(|| self.unsupported("missing producer edge"))?;
                let kind = module
                    .checked()
                    .get(local)
                    .ok_or_else(|| self.unsupported("missing imported value type"))?
                    .kind();
                env.bind_edge(local, edge, kind);
            }
            // Resolving imports established their schemas. With no executable
            // statement there is no consumer and no resident input to bind.
            if self.interactive
                && edges.root.is_none()
                && module.declaration_preparation
                && module.globals.is_empty()
                && module.handlers.is_empty()
                && published.is_empty()
                && projection.is_none()
                && self.builder.retained_result_boundary.is_none()
            {
                return document_lowering::finish_declarations(
                    self.builder,
                    document_root.scope_id(),
                );
            }
            let last = self.emit_body(
                module,
                if publish { published } else { &empty },
                &mut env,
                &mut edges,
            )?;
            for (key, export) in &module.interface().values {
                if let crate::draft16::Export::Value(expected) = export {
                    let Some(Operand::Value(edge, kind, _)) = env.values.get(key.as_str()) else {
                        return Err(self.unsupported("missing exported binding"));
                    };
                    if *kind != expected {
                        return Err(
                            self.unsupported("exported binding differs from its declared kind")
                        );
                    }
                    exports.insert((module.interface().module.as_str(), key.as_str()), *edge);
                }
            }
            if let Some((outer, samples, count, retained)) = saved {
                env = outer;
                self.emission.samples = samples;
                edges.bindings.truncate(count);
                edges.retained = retained;
                edges.slots.clear();
                continue;
            }
            presentation.insert(identity, std::mem::take(&mut edges.slots));
            let (value, key, syntax, visible) = match last {
                Some((edge, kind, site, visible)) => {
                    (edge, Self::output_identity(kind, &site)?, site, visible)
                }
                None if matches!(publication, Publication::Ordered) => {
                    return Err(internal(
                        self.builder.anchor,
                        "ordered root has no executable source unit".into(),
                    ));
                }
                None => (
                    self.builder
                        .pack_activation_values(Vec::new(), self.source)?,
                    None,
                    self.source.clone(),
                    true,
                ),
            };
            match publication {
                Publication::Ordered => {
                    let name = document_lowering::ordered_result_name(identity, &syntax, |name| {
                        env.values.contains_key(name)
                    })?;
                    results.insert(identity, (name, value, key, syntax, visible));
                    for local in module.value_imports.keys() {
                        env.values.remove(local.as_str());
                    }
                }
                Publication::Document(_, exports) => {
                    if let Some(identity) = edges.retained.take() {
                        output_keys.insert(0, identity);
                    }
                    let retained = self.builder.retained_result_boundary.is_some();
                    let result = self.builder.publish_program_result(
                        value,
                        &syntax,
                        visible,
                        self.interactive,
                        retained,
                    )?;
                    if let Some(key) = key {
                        output_keys.insert(result.output, key);
                    }
                    document_outputs.push(result);
                    document_exports = document_lowering::publish_document_exports(
                        &mut self.builder,
                        exports,
                        |_, name, site| match env.values.get(name) {
                            Some(Operand::Value(edge, kind, _))
                                if !kind.affine() && aggregates::storage_key(kind).is_none() =>
                            {
                                Ok(Some(*edge))
                            }
                            Some(_) => Err(SourceSemanticError {
                                code: "source-semantics/unrepresentable-value-export",
                                message: format!(
                                    "value export {name} cannot preserve its unit, type or ownership in a snapshot"
                                ),
                                anchor: SourceSemanticAnchor::for_node(site),
                            }),
                            None => Ok(None),
                        },
                    )?;
                }
            }
        }
        if matches!(publication, Publication::Ordered) {
            // Constraint queries remain constraints only. Result slots and
            // their semantic identities are both indexed in caller order.
            self.builder.outputs.clear();
            for (name, edge, key, site, visible) in results.into_values() {
                let result = self
                    .builder
                    .publish_ordered_result(&name, edge, &site, visible);
                if let Some(key) = key {
                    output_keys.insert(result.output, key);
                }
                document_outputs.push(result);
            }
        }
        for (role, owner, edge, kind) in presentation.into_values().flatten() {
            let key = Self::output_identity(kind, owner)?;
            let value = self
                .builder
                .read_document_binding(PendingBinding::Value(edge), owner)?;
            let slot = self.builder.publish_document_slot(
                role,
                value,
                owner,
                matches!(publication, Publication::Ordered),
            );
            if let Some(key) = key {
                output_keys.insert(slot.output, key);
            }
            document_outputs.push(slot);
        }
        // Presentation slots keep their source order and precede lexical
        // symbols. Ordered roots expose only the requested document results.
        if matches!(publication, Publication::Document(..)) {
            for (name, edge, key) in edges.bindings {
                if let Some(key) = key {
                    output_keys.insert(
                        self.builder.outputs.len() as u32,
                        SemanticIdentity::Public(key),
                    );
                }
                self.builder
                    .publish_interactive_binding(name, edge, document_root.syntax());
            }
        }
        self.builder
            .project_observation_guards(edges.observed.values().map(|(edge, ..)| *edge));
        self.builder.publish_input_defaults()?;
        self.builder.order_document_state_writers();
        let mut graph = self.builder.finish_with_projection(projection)?;
        for (name, (_, kind, request)) in edges.observed {
            if let Some(key) = aggregates::storage_key(kind) {
                graph.observation_units.insert(name.clone(), key);
            }
            if root.planning_reads.is_none() {
                graph = graph.bind_resource_input(&name, request)?;
            }
        }
        graph.state_keys = edges.state_keys;
        graph.callback_selectors = edges.selectors;
        graph.output_keys = output_keys;
        if matches!(publication, Publication::Document(..)) {
            graph.document_owner = Some(document_root.scope_id());
        }
        graph.document_outputs = document_outputs.into_boxed_slice();
        graph.document_exports = document_exports.into_boxed_slice();
        Ok(graph)
    }

    fn emit_body(
        &mut self,
        module: &'a Module,
        published: &BTreeSet<String>,
        env: &mut Bindings<'a>,
        edges: &mut DocumentEdges<'a>,
    ) -> Result<Option<(PendingValue, &'a Kind, SyntaxNode, bool)>, SourceSemanticError> {
        let source = self.source;
        // Hidden dependencies and ordered roots never publish local symbols.
        let interactive = self.interactive && edges.root.is_none();
        let mut fences = module.fences.iter().peekable();
        let mut slots = BTreeMap::new();
        let points = module.inline_capture_points();
        let mut snapshots = BTreeMap::new();
        let mut writes = BTreeMap::new();
        let mut last: Option<(PendingValue, &'a Kind, SyntaxNode, bool)> = None;
        let mut retained_kind = None;
        self.builder
            .external_definitions
            .clone_from(&module.external_definitions);
        for (name, kind) in &module.host_inputs {
            let schema = SemanticBuilder::checked_payload_schema(kind, source)?;
            self.builder
                .input_schema_overrides
                .insert(name.clone(), schema);
            let edge = self.builder.input_for_name(name.clone(), source)?;
            env.bind_edge(name, edge, kind);
            if published.contains(name) {
                edges.bindings.push((name.as_str(), edge, None));
            }
        }
        let mut handlers = module.scheduled_handlers().peekable();
        let mut covered = module.global_requirements().to_vec();
        self.begin_effects(module.global_requirements(), None)?;
        self.bind_observations(
            module,
            module.global_requirements(),
            &module.global_observations,
            env,
            edges,
            source,
        )?;
        for i in 0..=module.globals.len() {
            while let Some((_, event, syntax)) = handlers.next_if(|(position, _, _)| *position == i)
            {
                let required = module
                    .handler_requirements(event)
                    .ok_or_else(|| self.unsupported("missing handler grant evidence"))?;
                let mut frame = env.clone();
                let mut outer = std::mem::replace(&mut self.emission, Emission::new());
                let inputs = self.bind_observations(
                    module,
                    required,
                    module.handler_observations(event),
                    &mut frame,
                    edges,
                    syntax,
                )?;
                let trigger = self.activation_trigger(event, &frame, inputs, syntax)?;
                self.emission.remaining = outer.remaining;
                self.begin_effects(
                    required,
                    Some(Trigger {
                        name: event.into(),
                        edge: trigger,
                    }),
                )?;
                self.activation_block(module, event, syntax, trigger, frame)?;
                self.finish_effects(
                    module,
                    module
                        .handler_writes(event)
                        .ok_or_else(|| self.unsupported("missing handler write bound"))?,
                )?;
                outer.remaining = self.emission.remaining;
                self.emission = outer;
                covered.extend_from_slice(required);
            }
            let Some(stmt) = module.globals.get(i) else {
                break;
            };
            let syntax = stmt.checked.source.as_ref().unwrap_or(source);
            let inline = module.inlines.get(&syntax.range().start);
            for &name in points.get(&i).into_iter().flatten() {
                let (edge, kind) = if name == "ans" {
                    last.as_ref()
                        .map(|(edge, kind, ..)| (*edge, *kind))
                        .ok_or_else(|| {
                            self.unsupported("ans requires a preceding interactive value")
                        })?
                } else if let Some(Operand::Value(edge, kind, _)) = env.values.get(name) {
                    (*edge, *kind)
                } else {
                    return Err(self.unsupported("missing inline capture"));
                };
                let edge = self
                    .builder
                    .read_document_binding(PendingBinding::Value(edge), syntax)?;
                snapshots.insert((i, name), Operand::Value(edge, kind, None));
            }
            if let Form::Define {
                name,
                mutable: true,
                value,
                ..
            } = &stmt.form
                && let Kind::Function(sig) = self.binding_kind(module, stmt)?
            {
                let Expr::Name(initial) = value else {
                    return Err(self.unsupported("an anonymous callback initializer"));
                };
                let (id, slot, selector) = self.callback_slot(module, name, sig, initial)?;
                edges.selectors.insert(id, selector);
                env.states.insert(name, id);
                env.values.insert(name, Operand::Selector(slot));
                continue;
            }
            let start = (
                self.builder.nodes.len(),
                self.builder.states.len(),
                self.builder.constraints.len(),
                self.builder.outputs.len(),
            );
            let initializer = self.literal_initializer(module, stmt);
            let mut restore = Vec::new();
            if let Some(site) = inline {
                for (name, &point) in &site.captures {
                    let saved = snapshots
                        .get(&(point, name.as_str()))
                        .ok_or_else(|| self.unsupported("missing presentation capture"))?;
                    restore.push((name.as_str(), env.values.insert(name, saved.clone())));
                }
            } else if !env.values.contains_key("ans")
                && let Some((edge, kind, ..)) = &last
                && stmt.accepts_answer(kind)
            {
                env.bind_edge("ans", *edge, kind);
                restore.push(("ans", None));
            }
            let operand = env.statement(
                module,
                stmt,
                &mut self.builder,
                self.modules,
                &mut self.emission,
                syntax,
                &mut writes,
                initializer,
            )?;
            for (name, value) in restore {
                if let Some(value) = value {
                    env.values.insert(name, value);
                } else {
                    env.values.remove(name);
                }
            }
            let Some(mut operand) = operand else {
                continue;
            };
            for (name, mutable, _) in stmt.definitions() {
                let value = env
                    .values
                    .get(name.as_str())
                    .ok_or_else(|| self.unsupported("missing checked binding"))?;
                let &Operand::Value(mut edge, declared, _) = value else {
                    if matches!(stmt.form, Form::Destructure { .. }) {
                        return Err(self.unsupported("missing tuple member"));
                    }
                    continue;
                };
                let kind = if mutable {
                    self.binding_kind(module, stmt)?
                } else {
                    declared
                };
                let key = aggregates::storage_key(kind);
                let external = module.external_definitions.contains(name);
                if (external || published.contains(name)) && (kind.affine() || key.is_some()) {
                    return Err(
                        self.unsupported(&format!("host port {name} would lose its checked kind"))
                    );
                }
                // Destructured defaults apply to individual projections.
                // Their producer remains the document result.
                if external && matches!(stmt.form, Form::Define { .. }) {
                    edge = self.builder.external_definition(
                        name, edge, syntax, syntax, start.0, start.1, start.2, start.3,
                    )?;
                    env.bind_edge(name, edge, kind);
                    operand = Operand::Value(edge, kind, None);
                } else if mutable {
                    edge = self.retained_value(name, edge, kind)?;
                    let PendingValue::State(id) = edge else {
                        unreachable!()
                    };
                    env.states.insert(name, id);
                    env.bind_edge(name, edge, kind);
                    if let Some(plan) = module.retained_intervals().get(name) {
                        let mut graph = Scalars {
                            depth: 0,
                            scope: &env.values,
                            builder: &mut self.builder,
                            program: self.modules,
                            syntax,
                            emission: &mut self.emission,
                        };
                        graph.retain_interval(name, edge, plan)?;
                    }
                    self.emission.samples.insert(name.to_owned(), edge);
                    operand = Operand::Value(edge, kind, None);
                    if let Some(key) = key {
                        let identity = if kind.has_nominal_payload() {
                            SemanticIdentity::Opaque(key)
                        } else {
                            SemanticIdentity::Public(key)
                        };
                        edges.state_keys.insert(id, identity);
                    }
                }
                if !kind.has_nominal_payload()
                    && !kind.affine()
                    && (interactive
                        || published.contains(name)
                        || (mutable && module.planning_reads.is_some())
                        || (!module.handlers.is_empty()
                            && (mutable || module.global_observations.is_empty())))
                {
                    edges.bindings.push((name.as_str(), edge, key));
                }
            }
            if let Operand::Value(edge, kind, _) = operand {
                // A deferred expression can run after a later definition.
                // Keep presentation in written order and the aggregate result
                // at its latest non-comment site.
                let site = if let Some(inline) = inline {
                    let owner = &inline.owner;
                    slots.insert(
                        owner.range().start,
                        (SourceDocumentOutputKind::Inline, owner, edge, kind),
                    );
                    if inline.comment && last.is_some() {
                        continue;
                    }
                    owner
                } else {
                    syntax
                };
                if self.builder.retain_document_result(edge, site) {
                    retained_kind = Some((kind, site));
                }
                if last
                    .as_ref()
                    .is_some_and(|(_, _, previous, _)| previous.range().start > site.range().start)
                {
                    continue;
                }
                while fences
                    .next_if(|(owner, _)| owner.range().end <= site.range().start)
                    .is_some()
                {}
                let fence = fences
                    .peek()
                    .filter(|(owner, _)| owner.range().contains_range(site.range()));
                if let Some((owner, true)) = fence {
                    slots.insert(
                        owner.range().start,
                        (SourceDocumentOutputKind::Fence, owner, edge, kind),
                    );
                }
                last = Some((
                    edge,
                    kind,
                    site.clone(),
                    inline.is_none() && fence.is_none(),
                ));
            } else if inline.is_some() {
                return Err(self.unsupported("a presentation expression without a value"));
            }
        }
        if interactive {
            // Match document publication order. The result alias refers to
            // the final expression, never an imported or retained prefix.
            edges.bindings.retain(|(name, ..)| *name != "ans");
            if let Some((edge, kind, ..)) = &last
                && !kind.has_nominal_payload()
                && !kind.affine()
            {
                edges
                    .bindings
                    .push(("ans", *edge, aggregates::storage_key(kind)));
            }
            edges.bindings.sort_by_key(|(name, ..)| *name);
        }
        edges.slots.extend(slots.into_values());
        if handlers.next().is_some() || module.requirements().iter().any(|r| !covered.contains(r)) {
            return Err(self.unsupported("unaccounted activation or provider access"));
        }
        env.check_publication(&mut self.builder, self.modules, &mut self.emission, source)?;
        for (state, edge) in writes {
            let writer = self.builder.states[state as usize].producer_node as usize;
            self.builder.nodes[writer].inputs[0] = edge;
        }
        self.finish_effects(module, module.writes())?;
        // Check only the selected prefix result. A nominal capture stays
        // opaque, and an affine owner may not escape through the prefix.
        if let Some((kind, site)) = retained_kind {
            edges.retained = Self::output_identity(kind, site)?;
        }
        Ok(last)
    }

    /// Bind every read through its checked view before looking up an
    /// existing input edge. An observation belongs to its own source path.
    fn bind_observations(
        &mut self,
        module: &'a Module,
        required: &'a [crate::draft16::ProviderAccess],
        names: &'a [String],
        env: &mut Bindings<'a>,
        edges: &mut DocumentEdges<'a>,
        syntax: &SyntaxNode,
    ) -> Result<Vec<PendingValue>, SourceSemanticError> {
        let mut inputs = Vec::new();
        let mut reads = BTreeSet::new();
        for name in names {
            let (ctx, path) = name
                .split_once('/')
                .ok_or_else(|| self.unsupported("missing observation path"))?;
            let provider = module
                .context_provider(ctx)
                .ok_or_else(|| self.unsupported("unknown observation context"))?;
            let (site, access) = required
                .iter()
                .enumerate()
                .find(|(_, r)| {
                    r.provider == provider
                        && r.protocol == ProviderAction::Sample
                        && r.access.path == path
                })
                .ok_or_else(|| self.unsupported("an observation outside its checked view"))?;
            let kind = access
                .access
                .payload
                .as_ref()
                .ok_or_else(|| self.unsupported("an untyped observation"))?;
            // The host matrix carrier supplies rows and columns. An
            // unranked view takes both from the sample. Never turn a
            // different explicit rank into that carrier by flattening.
            if matches!(kind, Kind::Matrix(_, axes) if !axes.is_empty() && axes.len() != 2) {
                return Err(SourceSemanticError {
                    code: "source-semantics/matrix-observation-rank",
                    message: format!("the observation {name} requires two matrix axes"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            if required.iter().any(|other| {
                other.protocol == ProviderAction::Assign
                    && other.provider == provider
                    && other.access.path == path
                    && other.access.payload.as_ref() != Some(kind)
            }) {
                return Err(SourceSemanticError {
                    code: "source-semantics/context-payload",
                    message: format!(
                        "incompatible assigned and observed kinds for {provider}/{path}"
                    ),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            let resolved = module
                .read_schemas
                .get(&(provider.to_owned(), path.to_owned()));
            let schema = match resolved {
                Some((_, inferred, schema)) if inferred == kind => schema.clone(),
                Some(_) => return Err(self.unsupported("inconsistent observation contracts")),
                None => SemanticBuilder::checked_payload_schema(kind, syntax)?,
            };
            let input = edges.root.map_or_else(
                || name.clone(),
                |id| document_lowering::ordered_input_name(id, name),
            );
            let edge = if let Some((edge, previous, request)) = edges.observed.get(&input) {
                if *previous != kind || request.base_uri != provider {
                    return Err(self.unsupported("inconsistent observation contracts"));
                }
                *edge
            } else {
                let edge = self.builder.observation_edge(&input, schema, syntax)?;
                let grant = module
                    .planning_reads
                    .as_ref()
                    .map(|reads| {
                        reads.get(name).ok_or_else(|| {
                            self.unsupported("observation outside the admitted resource reads")
                        })
                    })
                    .transpose()?;
                let context = grant
                    .map(|r| r.context_name.as_str())
                    .or_else(|| resolved.map(|(context, _, _)| context.as_str()))
                    .unwrap_or(ctx);
                let request = access
                    .request(context)
                    .map_err(|message| internal(SourceSemanticAnchor::for_node(syntax), message))?;
                if grant.is_some_and(|g| g != &request) {
                    return Err(
                        self.unsupported("observation differs from the admitted resource read")
                    );
                }
                edges.observed.insert(input, (edge, kind, request));
                edge
            };
            env.bind_edge(name, edge, kind);
            self.emission.samples.insert(name.to_owned(), edge);
            inputs.push(edge);
            reads.insert(site);
        }
        if required
            .iter()
            .enumerate()
            .any(|(i, r)| r.protocol == ProviderAction::Sample && !reads.contains(&i))
        {
            return Err(self.unsupported("a read without checked observation evidence"));
        }
        Ok(inputs)
    }

    fn activation_trigger(
        &mut self,
        event: &str,
        env: &Bindings<'_>,
        inputs: Vec<PendingValue>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if let Some(&Operand::Value(trigger, ..)) = env.values.get(event) {
            return Ok(trigger);
        }
        match inputs.as_slice() {
            [] if event == "tick" => Ok(self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true))),
            [] => Err(SourceSemanticError {
                code: "source-semantics/invalid-activation-trigger",
                message: format!("unbound activation trigger {event}"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            }),
            [edge] => Ok(*edge),
            _ => self.builder.pack_activation_values(inputs, syntax),
        }
    }

    fn activation_block(
        &mut self,
        module: &'a Module,
        event: &'a str,
        syntax: &SyntaxNode,
        trigger: PendingValue,
        mut frame: Bindings<'a>,
    ) -> Result<(), SourceSemanticError> {
        let mut candidates = BTreeMap::new();
        let mut shifted = Vec::new();
        let activation =
            self.builder
                .ordered_region(Region::Activation(event, trigger), syntax, |builder| {
                    for stmt in &module.handlers[event] {
                        frame.statement(
                            module,
                            stmt,
                            builder,
                            self.modules,
                            &mut self.emission,
                            syntax,
                            &mut candidates,
                            None,
                        )?;
                    }
                    frame.check_publication(builder, self.modules, &mut self.emission, syntax)?;
                    builder.claim_activation_states(
                        &candidates.keys().copied().collect::<Vec<_>>(),
                        syntax,
                    )?;
                    if self.options.history {
                        candidates.retain(|state, edge| {
                            if matches!(edge, PendingValue::State(_)) {
                                shifted.push((*state, *edge));
                                false
                            } else {
                                true
                            }
                        });
                    }
                    builder.pack_activation_values(candidates.values().copied().collect(), syntax)
                })?;
        for (_, edge) in &mut shifted {
            *edge = self.builder.event_value(event, trigger, *edge, syntax)?;
        }
        self.builder.publish_activation_states(
            activation,
            &candidates.keys().copied().collect::<Vec<_>>(),
            &shifted,
            syntax,
        )
    }
}

impl SemanticBuilder {
    /// Observation guards precede all declarations and can be shared
    /// between defaults and live code. Keep a guard in the live graph
    /// whenever any non-initializer edge still reads it.
    fn project_observation_guards(&mut self, inputs: impl Iterator<Item = PendingValue>) {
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

    fn observation_edge(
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

    fn checked_take(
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
            .request(alias)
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

    fn checked_write(
        &mut self,
        action: &crate::draft16::ProviderAccess,
        alias: &str,
        payload: PendingValue,
        guard: Option<PendingValue>,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        let request = action
            .request(alias)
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
        self.emit_resource_effect(
            &format!("@{}/{}", request.context_name, request.path),
            payload,
            syntax,
            request,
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
    fn port_value<'a>(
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

    fn take_value(
        &mut self,
        provider: &str,
        name: &str,
        path: &str,
        kind: &Kind,
    ) -> Result<PendingValue, SourceSemanticError> {
        let site = self.effect_site(provider, path, ResourceIntent::Consume, kind)?;
        let guard = self.emission.guard.unwrap_or_else(|| {
            self.builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true))
        });
        let guard = self.triggered(guard)?;
        self.builder
            .checked_take(&self.emission.requirements[site], name, guard, self.syntax)
    }

    fn observed_value(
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

    fn provider_update(
        &mut self,
        module: &Module,
        statement: &Statement,
    ) -> Result<bool, SourceSemanticError> {
        let Form::Update { value, .. } = &statement.form else {
            return Ok(false);
        };
        let Some(checked) = statement.checked.get() else {
            return Ok(false);
        };
        let Some(write) = &checked.write else {
            return Ok(false);
        };
        let payload = self.checked_value(module, value, checked)?;
        let Operand::Context { provider, name } = self.context(module, &write.context)? else {
            unreachable!()
        };
        self.stage_write(
            provider,
            name,
            &write.path,
            write.intent,
            &checked.kind,
            payload,
        )?;
        Ok(true)
    }

    fn stage_write(
        &mut self,
        provider: &str,
        name: &str,
        path: &str,
        intent: ResourceIntent,
        kind: &Kind,
        payload: PendingValue,
    ) -> Result<(), SourceSemanticError> {
        let site = self.effect_site(provider, path, intent, kind)?;
        let payload = self.triggered(payload)?;
        self.builder.checked_write(
            &self.emission.requirements[site],
            name,
            payload,
            self.emission.guard,
            self.syntax,
        )
    }

    fn triggered(&mut self, value: PendingValue) -> Result<PendingValue, SourceSemanticError> {
        if let Some(trigger) = &self.emission.trigger {
            self.builder
                .event_value(&trigger.name, trigger.edge, value, self.syntax)
        } else {
            Ok(value)
        }
    }

    fn effect_site(
        &mut self,
        provider: &str,
        path: &str,
        intent: ResourceIntent,
        kind: &Kind,
    ) -> Result<usize, SourceSemanticError> {
        let site = self
            .emission
            .requirements
            .iter()
            .position(|r| r.matches_port(provider, path, intent, kind))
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
