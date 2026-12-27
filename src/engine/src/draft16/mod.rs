//! Draft 16 compiler. Checking a client requires only the interfaces of its
//! dependencies. Implementations are linked separately and only run in a turn.
mod backend;
pub use backend::{ExecutionStats, FloatOp, FloatOutput, FloatSlice, NumericBackend, Optimizations};
mod effects;
mod guards;
mod replacement;
pub use replacement::{HostBody, SendIntent};
mod aggregate;
mod call;
mod eval;
pub use eval::schema as provider_schema;
mod instruction;
mod module;
mod turn;

use effects::Flow;
pub use effects::{Bound, ProviderAccess, Recovery, Requirement, Summary};
pub(crate) use instruction::{Body, Expr, Form, Function, Statement};
use mech_core::type_system::kind::identifier;
pub use mech_core::type_system::kind::{Access, Kind, KindDeclaration, Kinds, Param, Signature, Size};
pub use mech_core::type_system::quantity::{Destination, Number, NumericKind, Repr, Unit};
use mech_core::type_system::turn::Turn;
pub use mech_core::type_system::turn::{Capability, Delivery, Host, Operation};
#[cfg(feature = "compiler")]
use mech_syntax::draft16 as syntax;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Callable {
    pub origin: String,
    pub signature: Signature,
    pub summary: Summary,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Export {
    Function(Callable),
    Constructor(KindDeclaration),
}

/// Body-free data. The host must establish the provenance of an interface;
/// linking rechecks its contents against the producing module.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Interface {
    version: u8,
    pub module: String,
    pub kinds: BTreeMap<String, KindDeclaration>,
    pub values: BTreeMap<String, Export>,
}

impl Interface {
    pub fn function(&self, name: &str) -> Result<&Callable> {
        match self.values.get(name) {
            Some(Export::Function(f)) => Ok(f),
            _ => Err(format!("missing function {name}")),
        }
    }
    fn validate(&self) -> Result<()> {
        if self.version != 16 {
            return Err("unsupported Platform interface version".into());
        }
        identifier(&self.module)?;
        for name in self.kinds.keys() {
            identifier(name)?;
        }
        for (name, export) in &self.values {
            identifier(name)?;
            match export {
                Export::Function(f) => {
                    if !f.origin.contains('/') || stores_context(&f.signature.result) {
                        return Err(format!("invalid function export {name}"));
                    }
                    f.signature.validate()?;
                    f.summary.validate(&f.signature)?;
                }
                Export::Constructor(d)
                    if self.kinds.get(name) == Some(d)
                        && matches!(&d.kind,Kind::Nominal{origin,..} if origin==d.origin()) =>
                {
                    ()
                }
                _ => return Err(format!("invalid constructor export {name}")),
            }
        }
        Ok(())
    }
    #[cfg(feature = "artifact-codec")]
    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        serde_json::to_vec(self).map_err(|e| e.to_string())
    }
    #[cfg(feature = "artifact-codec")]
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let interface: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        interface.validate()?;
        Ok(interface)
    }
}

#[derive(Clone, Debug)]
struct HandlerContract {
    writes: Bound,
    required: Vec<ProviderAccess>,
}

#[derive(Clone, Debug)]
pub struct Module {
    name: String,
    kinds: Kinds,
    exports: Interface,
    selections: Vec<String>,
    locations: BTreeMap<String, usize>,
    builtins: BTreeMap<String, &'static str>,
    symbols: BTreeMap<String, Export>,
    functions: BTreeMap<String, Function>,
    dependencies: BTreeMap<String, Interface>,
    specializations: Vec<(String, Signature)>,
    contexts: BTreeMap<String, Value>,
    requirements: Vec<ProviderAccess>,
    pub(crate) globals: Vec<Statement>,
    pub(crate) handlers: BTreeMap<String, Vec<Statement>>,
    handler_contracts: BTreeMap<String, HandlerContract>,
    instance: Arc<()>,
    constants: BTreeMap<String, Value>,
    checked: State,
    writes: Bound,
}

#[derive(Clone, Debug, Default)]
pub struct State {
    instance: Option<Arc<()>>,
    bindings: BTreeMap<String, Binding>,
    last: Option<Value>,
    result_name: Option<String>,
}
impl State {
    pub fn bindings(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.bindings
            .iter()
            .filter(|(_, b)| b.moved.is_none())
            .map(|(key, b)| (key.as_str(), &b.value))
    }
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.bindings
            .get(name)
            .filter(|b| b.moved.is_none())
            .map(|b| &b.value)
    }
    pub fn result_binding(&self) -> Option<&str> {
        self.result_name
            .as_deref()
            .filter(|name| self.get(name).is_some())
    }
    pub fn last(&self) -> Option<&Value> {
        self.last.as_ref()
    }
}

#[derive(Clone, Debug)]
struct Binding {
    value: Value,
    // Keep the destination independent of the most recently observed axes.
    // This is needed when a mutable <[T]> is initialized by a concrete row.
    dynamic_matrix: Option<Kind>,
    mutable: bool,
    borrowed: bool,
    constant: bool,
    moved: Option<String>,
    line: usize,
}

#[derive(Clone, Debug)]
pub struct Value {
    kind: Kind,
    data: Data,
}
#[derive(Clone, Debug)]
enum Data {
    Unknown,
    Number(Number),
    Bool(bool),
    Text(String),
    Items(Vec<Value>),
    // Only mutable numeric matrix slots qualify for retained sharing. All
    // writers detach before mutation, including through aliases and snapshots.
    SharedMatrix(Arc<Vec<Value>>),
    Context(String),
    Function(String),
    Lambda(Arc<Inline>),
    Host(Arc<replacement::Foreign>),
    Kind,
}
#[derive(Clone, Debug)]
struct Inline {
    captures: Captures,
    module: String,
    signature: Signature,
    body: Function,
}

fn stores_context(k: &Kind) -> bool {
    match k {
        Kind::Context(_) => true,
        Kind::Nominal { repr, .. }
        | Kind::Matrix(repr, _)
        | Kind::Option(repr)
        | Kind::Set(repr) => stores_context(repr),
        Kind::Map(k, v) => stores_context(k) || stores_context(v),
        Kind::Tuple(fields) => fields.iter().any(stores_context),
        Kind::Record(fields) | Kind::Table(fields, _) => {
            fields.iter().any(|(_, k)| stores_context(k))
        }
        // Parameter contexts in a closed signature are not captured values.
        _ => false,
    }
}

impl Value {
    pub fn kind(&self) -> &Kind {
        &self.kind
    }
    pub fn text(&self) -> Option<&str> {
        if let Data::Text(s) = &self.data {
            Some(s)
        } else {
            None
        }
    }
    pub fn boolean(&self) -> Option<bool> {
        if let Data::Bool(b) = self.data {
            Some(b)
        } else {
            None
        }
    }
    pub fn number(&self) -> Option<&Number> {
        if let Data::Number(n) = &self.data {
            Some(n)
        } else {
            None
        }
    }
    pub fn items(&self) -> Option<&[Value]> {
        match &self.data {
            Data::Items(xs) => Some(xs),
            Data::SharedMatrix(xs) => Some(xs),
            _ => None,
        }
    }

    /// Construct a typed one-row provider sample, including width zero.
    /// The caller supplies already represented numbers. This checks the
    /// schema without implicitly narrowing or rescaling a host value.
    pub fn numeric_row(kind: NumericKind, values: Vec<Number>) -> Result<Self> {
        kind.validate()?;
        if values
            .iter()
            .any(|x| !x.is_known() || x.kind() != Some(&kind))
        {
            return Err("invalid or mismatched numeric row element".into());
        }
        let width = u64::try_from(values.len()).map_err(|_| "row width overflow")?;
        Ok(Self {
            kind: Kind::Matrix(
                Box::new(Kind::Numeric(kind)),
                vec![Size::Fixed(1), Size::Fixed(width)],
            ),
            data: Data::Items(values.into_iter().map(Self::numeric).collect()),
        })
    }

    /// Use the checked element kind to exclude owners and other values
    /// whose transfer cannot be implemented by sharing their representation.
    fn share_matrix(&mut self) {
        if matches!(&self.kind, Kind::Matrix(k, _) if matches!(**k, Kind::Numeric(_)))
            && let Data::Items(xs) = &mut self.data
        {
            self.data = Data::SharedMatrix(Arc::new(std::mem::take(xs)));
        }
    }

    pub fn string(s: impl Into<String>) -> Self {
        Self {
            kind: Kind::String,
            data: Data::Text(s.into()),
        }
    }
    pub fn numeric(n: Number) -> Self {
        Self {
            kind: n.kind().cloned().map(Kind::Numeric).unwrap_or(Kind::Any),
            data: Data::Number(n),
        }
    }
    fn bool(b: bool) -> Self {
        Self {
            kind: Kind::Bool,
            data: Data::Bool(b),
        }
    }
    fn unknown(kind: &Kind) -> Self {
        if let Kind::Numeric(k) = kind {
            return Self::numeric(Number::unknown(k.clone()));
        }
        Self {
            kind: kind.clone(),
            data: Data::Unknown,
        }
    }
    /// A symbolic value is useful to the checker, but it cannot replace a
    /// runtime evaluation, even when the outer aggregate has a fixed size.
    fn materialized(&self) -> bool {
        match &self.data {
            Data::Items(xs) => xs.iter().all(Self::materialized),
            Data::SharedMatrix(xs) => xs.iter().all(Self::materialized),
            Data::Number(n) => n.is_known(),
            Data::Text(_) | Data::Bool(_) | Data::Kind => true,
            _ => false,
        }
    }
    fn fixed(mut self) -> Result<Self> {
        if self.kind == Kind::Any
            && let Data::Number(n) = self.data
        {
            self = Self::numeric(n.resolve(None)?);
        }
        Ok(self)
    }
}

impl Module {
    pub fn interface(&self) -> &Interface {
        &self.exports
    }
    pub fn checked(&self) -> &State {
        &self.checked
    }
    pub fn requirements(&self) -> &[ProviderAccess] {
        &self.requirements
    }
    pub fn format_kind(&self, kind: &Kind) -> Result<String> {
        self.kinds.format(kind)
    }
    /// Views are checked independently of actions. A silent callback can
    /// require a compatible logger without demanding a live write grant.
    pub fn views(&self) -> impl Iterator<Item = (&str, &[Access])> {
        self.contexts
            .values()
            .filter_map(|v| match (&v.data, &v.kind) {
                (Data::Context(id), Kind::Context(view)) => Some((id.as_str(), view.as_slice())),
                _ => None,
            })
    }
    pub fn providers(&self) -> impl Iterator<Item = &str> {
        self.contexts.values().filter_map(|v| match &v.data {
            Data::Context(id) => Some(id.as_str()),
            _ => None,
        })
    }
    /// Computed from the handler and declared callback slots, independently
    /// of current installations and of the chosen executor.
    pub fn handler_writes(&self, event: &str) -> Option<Bound> {
        self.handler_contracts.get(event).map(|c| c.writes)
    }
    pub(crate) fn handler_requirements(&self, event: &str) -> Option<&[ProviderAccess]> {
        self.handler_contracts
            .get(event)
            .map(|c| c.required.as_slice())
    }
    pub fn has_handler(&self, event: &str) -> bool {
        self.handlers.contains_key(event)
    }
    pub fn statement_count(&self) -> usize {
        self.globals.len()
    }
    pub fn writes(&self) -> Bound {
        self.writes
    }
    /// Resolve and check without granting access or loading a provider.
    #[cfg(feature = "compiler")]
    pub fn compile(name: &str, source: &str, imports: &[Interface]) -> Result<Self> {
        let document = syntax::parse_document(source).map_err(|e| format!("{name}: {e}"))?;
        crate::CanonicalSourceFrontend::default()
            .lower_typed_module(&document)?
            .check(name, imports)
    }

    #[cfg(feature = "compiler")]
    pub(crate) fn from_statements(
        name: &str,
        statements: Vec<syntax::Statement>,
        imports: &[Interface],
    ) -> Result<Self> {
        let mut module = Self::collect(name, statements, imports)?;
        module.check().map_err(|e| format!("{name}: {e}"))?;
        Ok(module)
    }
}

/// An embedding runtime supplies live samples on demand, then validates
/// authorization, limits and output projection before the turn can commit.
pub trait TurnEnvironment {
    fn read(&self, resource: &str, path: &str) -> Result<Value>;
    fn before_write(&self, _assignment: bool) -> Result<()> {
        Ok(())
    }
    fn before_commit(&self, state: &State) -> Result<()>;
    fn charge(&self, _steps: usize) -> Result<()> {
        Ok(())
    }
}

#[derive(Default)]
pub struct Program {
    modules: BTreeMap<String, Module>,
    backend: Option<Box<dyn NumericBackend>>,
    unoptimized: bool,
    optimizations: Optimizations,
    stats: std::cell::Cell<ExecutionStats>,
}
impl Program {
    pub fn link(&mut self, module: Module) -> Result<()> {
        for (name, expected) in &module.dependencies {
            if self.modules.get(name).map(Module::interface) != Some(expected) {
                return Err(format!("missing or incompatible implementation of {name}"));
            }
        }
        if self.modules.contains_key(&module.name) {
            return Err(format!("duplicate module {}", module.name));
        }
        self.verify_specializations(module.specializations.clone())?;
        self.modules.insert(module.name.clone(), module);
        Ok(())
    }
    /// A body-free import fixes the call contract in the client. Check
    /// the requested generic instances in their defining modules at link
    /// time, before the host creates a turn or enters any provider.
    fn verify_specializations(&self, mut requests: Vec<(String, Signature)>) -> Result<()> {
        let mut checked = vec![];
        while let Some((id, signature)) = requests.pop() {
            if checked.contains(&(id.clone(), signature.clone())) {
                continue;
            }
            let (module, _) = id.rsplit_once('/').ok_or("invalid generic origin")?;
            let module = self
                .modules
                .get(module)
                .ok_or_else(|| format!("missing implementation {id}"))?;
            let mut frame = Frame::new(module, None, None, 0);
            let target = Value {
                kind: Kind::Function(signature.clone()),
                data: Data::Function(id.clone()),
            };
            let actual = frame
                .check_specialization(&target, &signature)
                .map_err(|e| format!("specialization of {id}: {e}"))?
                .ok_or("missing implementation")?;
            let contract = Summary::open(&signature)?;
            if actual.writes > contract.writes
                || actual.requires.iter().any(|r| {
                    !contract.requires.iter().any(|allowed| {
                        allowed.input == r.input
                            && allowed.recovery == r.recovery
                            && allowed.assignment == r.assignment
                            && allowed.access.covers(&r.access)
                    })
                })
            {
                return Err(format!(
                    "specialization of {id} exceeds its exported contract"
                ));
            }
            checked.push((id, signature));
            requests.extend(frame.specializations);
        }
        Ok(())
    }

    /// All visible values and pending actions change at the same commit point.
    pub fn run(&self, entry: &str, host: &mut Host<Value>, state: &mut State) -> Result<()> {
        self.run_with_constant_reuse(entry, host, state, self.optimizations.folding)
    }
    /// Disable reuse to compare execution with all initializers evaluated
    /// from source. This option never changes module checking or admission.
    pub fn run_with_constant_reuse(
        &self,
        entry: &str,
        host: &mut Host<Value>,
        state: &mut State,
        reuse: bool,
    ) -> Result<()> {
        self.activate(entry, host, state, reuse, None)
    }

    pub fn module(&self, name: &str) -> Option<&Module> {
        self.modules.get(name)
    }
    pub fn run_in(
        &self,
        entry: &str,
        host: &mut Host<Value>,
        state: &mut State,
        environment: &dyn TurnEnvironment,
    ) -> Result<()> {
        self.activate(
            entry,
            host,
            state,
            self.optimizations.folding,
            Some(environment),
        )
    }
    fn activate(
        &self,
        entry: &str,
        host: &mut Host<Value>,
        state: &mut State,
        reuse: bool,
        environment: Option<&dyn TurnEnvironment>,
    ) -> Result<()> {
        let module = self
            .modules
            .get(entry)
            .ok_or_else(|| format!("unknown module {entry}"))?;
        self.stats.set(ExecutionStats::default());
        let mut tx = host.begin();
        if self.optimizations.staging
            && let Bound::Finite(upper) = module.writes()
        {
            tx.reserve_writes(upper);
        }
        let mut frame = Frame::new(module, Some(self), Some(&mut tx), 0);
        frame.environment = environment;
        for stmt in &module.globals {
            if reuse
                && let Form::Define {
                    name,
                    mutable: false,
                    ..
                } = &stmt.form
                && let Some(value) = module.constants.get(name)
            {
                if let Some(env) = environment {
                    env.charge(1)?;
                }
                self.record(|s| s.folded_initializers += 1);
                frame.line = stmt.line;
                frame.bind(name, value.clone(), false, false)?;
                frame.locals.bindings.get_mut(name).unwrap().constant = true;
                frame.locals.last = Some(value.clone());
                frame.locals.result_name = Some(name.clone());
            } else {
                frame
                    .statement(stmt, None)
                    .map_err(|e| format!("line {}: {e}", stmt.line))?;
            }
        }
        let mut next = frame.finish()?;
        next.instance = Some(module.instance.clone());
        if let Some(env) = environment {
            env.before_commit(&next)?;
        }
        tx.commit(state, next)
    }
}

// A blocked name shadows an outer constant without retaining its value.
type Captures = BTreeMap<String, Option<Value>>;

struct Frame<'a, 't, 'h> {
    captures: Captures,
    module: &'a Module,
    program: Option<&'a Program>,
    environment: Option<&'a dyn TurnEnvironment>,
    tx: Option<&'t mut Turn<'h, Value>>,
    depth: usize,
    selecting: bool,
    optimized: bool,
    active: BTreeMap<String, Vec<Kind>>,
    specializations: Vec<(String, Signature)>,
    facts: guards::Facts,
    line: usize,
    locals: State,
    flow: Flow,
}
