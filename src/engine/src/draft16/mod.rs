//! Semantic checking, specialization and typed module interfaces.
//! Only resident graph lowering consumes a linked program in production.
mod backend;
pub use backend::{FloatOp, FloatOutput, FloatSlice, NumericBackend, Optimizations};
#[cfg(test)]
#[path = "../../tests/draft16/host/mod.rs"]
mod host;
#[cfg(test)]
#[path = "../../tests/draft16/oracle.rs"]
mod oracle;
#[cfg(test)]
pub use oracle::{ExecutionStats, TurnEnvironment};
mod diagnostic;
pub(crate) use diagnostic::{CheckError, CheckResult};
mod effects;
mod host_callback;
pub(crate) use host_callback::HostCallback;
pub use host_callback::{HostPayload, HostSend};
pub(crate) mod guards;
#[cfg(test)]
#[path = "../../tests/draft16/replacement.rs"]
mod replacement;
#[cfg(test)]
pub use replacement::SendIntent;
mod aggregate;
mod call;
mod catalog;
pub(crate) use catalog::{declared_type, input_kind, platform_kind};
mod eval;
#[cfg(test)]
pub use eval::schema as provider_schema;
mod instruction;
mod machine;
pub(crate) use machine::{MachineArm, MachineValues};
mod module;
mod operands;
mod temporal;
mod turn;
use temporal::Signal;
mod verify;
#[cfg(test)]
pub(crate) mod callback_probes;
#[cfg(test)]
pub(crate) mod decision_probes;
pub(crate) use verify::Verified;

use crate::source_semantics::ApplicationCount;
pub(crate) use crate::source_semantics::CheckedOperation;
use effects::Flow;
pub use effects::{Bound, ProviderAccess, ProviderAction, Recovery, Requirement, Summary};
#[cfg(test)]
pub use host::{Capability, Delivery, Host, Operation};
use instruction::FieldUse;
pub(crate) use instruction::{
    Arm, Body, CallSizes, CastPlan, CheckedAssembly, CheckedBinary, CheckedCall, CheckedCast,
    CheckedCatalog, CheckedIteration, CheckedKey, CheckedKeys, CheckedLambda, CheckedRead,
    CheckedRepeat, CheckedSelector, CheckedTable, CheckedUnary, SelectorId, CheckedValue, Clause, Dispatch, Expr, Extent, Form,
    Function, GeneratorPattern, IterationTarget, MatrixAxis, ReceiverSizes, SizeChecks, Statement,
    TablePlan, UnarySite, payload_kind,
};
use mech_core::type_system::kind::identifier;
pub use mech_core::type_system::kind::{
    Access, Kind, KindDeclaration, Kinds, Param, Signature, Size,
};
pub use mech_core::type_system::quantity::{Destination, Number, NumericKind, Repr, Unit};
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

impl Callable {
    fn validate(&self, name: &str) -> Result<()> {
        if !self.origin.contains('/') || stores_context(&self.signature.result) {
            return Err(format!("invalid function export {name}"));
        }
        for input in &self.signature.inputs {
            input.kind.validate_tags()?;
        }
        self.signature.result.validate_tags()?;
        self.signature.validate()?;
        self.summary.validate(&self.signature)
    }

    pub(crate) fn fits_slot(&self, slot: &Signature) -> bool {
        slot.accepts(&self.signature)
            && self.summary.verify_obligations(&self.signature).is_ok()
            && self.summary.check_slot_protocol().is_ok()
    }
}

/// An immutable target keeps its declaration's labels and concrete type
/// substitutions even after coercion to a wider or renamed slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SelectedFunction {
    /// Two aliases of one implementation can name distinct lexical versions.
    pub binding: Option<crate::SourceSemanticAnchor>,
    pub origin: String,
    pub signature: Signature,
}

impl From<&Callable> for SelectedFunction {
    fn from(f: &Callable) -> Self {
        Self {
            binding: None,
            origin: f.origin.clone(),
            signature: f.signature.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Export {
    Function(Callable),
    Constructor(KindDeclaration),
    /// A graph value grants read access to its producing edge. Ownership,
    /// activation and write handles remain in the defining document.
    Value(ValuePort),
}

/// Legacy value ports describe storage only. Keep absence of a dependency
/// summary distinct from an empty set of change events.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ValuePort {
    Legacy(Kind),
    Checked(Box<PublishedValue>),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishedValue {
    kind: Kind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    producer: Option<mech_core::type_system::kind::Event>,
    signal: Signal,
    number: Option<Number>,
}

impl ValuePort {
    fn publish(binding: &Binding, producer: Option<&mech_core::type_system::kind::Event>) -> Self {
        let number = binding
            .value
            .number()
            .filter(|n| {
                n.is_known()
                    && binding.signal.stability()
                        == mech_core::type_system::kind::Contract::Constant
            })
            .cloned();
        Self::Checked(Box::new(PublishedValue {
            kind: binding.value.kind.clone(),
            producer: producer.cloned(),
            signal: (*binding.signal).clone(),
            number,
        }))
    }

    pub fn kind(&self) -> &Kind {
        match self {
            Self::Legacy(kind) => kind,
            Self::Checked(port) => &port.kind,
        }
    }

    fn producer(&self) -> Option<&mech_core::type_system::kind::Event> {
        match self {
            Self::Checked(port) => port.producer.as_ref(),
            Self::Legacy(_) => None,
        }
    }

    fn value(&self) -> Value {
        let mut value = Value::unknown(self.kind());
        if let Self::Checked(port) = self
            && let Some(number) = &port.number
        {
            value.data = Data::Number(number.clone());
        }
        value
    }

    fn signal(&self) -> Signal {
        match self {
            Self::Legacy(_) => Signal::default(),
            Self::Checked(port) => port.signal.clone(),
        }
    }

    fn validate(&self) -> Result<()> {
        let kind = self.kind();
        if kind.affine() || stores_context(kind) || matches!(kind, Kind::Function(_)) {
            return Err("invalid value export".into());
        }
        if let Self::Checked(port) = self {
            if let Some(event) = &port.producer {
                let mech_core::type_system::kind::Event::Named { module, name } = event else {
                    return Err("a value cannot declare the reserved trigger".into());
                };
                identifier(module)?;
                identifier(name)?;
            }
            if !port.signal.valid_for(0) {
                return Err("unbound formal in exported value".into());
            }
            if let Some(n) = &port.number
                && (!n.is_known()
                    || !matches!(kind,Kind::Numeric(k) if n.kind().is_some_and(|a|a.repr==k.repr && a.unit==k.unit))
                    || port.signal.stability() != mech_core::type_system::kind::Contract::Constant)
            {
                return Err("invalid exported temporal constant".into());
            }
        }
        kind.validate_tags()
    }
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

/// The resolver selected these lexical names at one retained source import.
/// Each item is checked against the decoded producer interface. The label
/// used by the client is independent of the producer's link identity.
pub struct FileImport<'a> {
    pub interface: &'a Interface,
    pub bindings: BTreeMap<String, String>,
}

#[derive(Default)]
pub struct ModuleImports<'a> {
    pub named: &'a [Interface],
    pub files: Vec<FileImport<'a>>,
}

/// A linked source can select multiple producers in one group. Nested
/// occurrences stay in source order, including repeated imports and aliases.
#[derive(Default)]
pub struct LinkedModuleImports<'a> {
    pub imports: ModuleImports<'a>,
    pub nested: Vec<FileImport<'a>>,
}

pub enum ModuleScope<'a> {
    Independent,
    Ordered(Option<&'a Module>),
}

impl Interface {
    // This is the body-free source contract, independent of graph bytecode.
    const VERSION: u8 = 17;
    // Keep the v17 form for callers that exchange only functions and
    // constructors. A live value port requires a reader that understands it.
    const VALUE_VERSION: u8 = 18;
    // A v19 client may assume fresh values contain no older contribution.
    // Rebuild it before linking a producer checked under the revised rule.
    const TEMPORAL_VERSION: u8 = 20;

    fn required_version(&self) -> u8 {
        if self
            .kinds
            .values()
            .any(|d| !d.temporal.unrestricted() || d.kind.has_temporal_contract())
            || self.values.values().any(|export| match export {
                Export::Function(f) => {
                    f.summary.output.is_some()
                        || Kind::Function(f.signature.clone()).has_temporal_contract()
                }
                Export::Value(port) => matches!(port, ValuePort::Checked(_)),
                Export::Constructor(d) => {
                    !d.temporal.unrestricted() || d.kind.has_temporal_contract()
                }
            })
        {
            Self::TEMPORAL_VERSION
        } else if self.values.values().any(|v| matches!(v, Export::Value(_))) {
            Self::VALUE_VERSION
        } else {
            Self::VERSION
        }
    }

    pub fn function(&self, name: &str) -> Result<&Callable> {
        match self.values.get(name) {
            Some(Export::Function(f)) => Ok(f),
            _ => Err(format!("missing function {name}")),
        }
    }
    fn validate(&self) -> Result<()> {
        let version = self.required_version();
        if self.version != version
            && !(self.version == 16
                && version == Self::VERSION
                && self
                    .values
                    .values()
                    .all(|v| matches!(v, Export::Constructor(_))))
        {
            return Err("unsupported Platform interface version, recompile the producer".into());
        }
        identifier(&self.module)?;
        for (name, declaration) in &self.kinds {
            identifier(name)?;
            declaration.kind.validate_tags()?;
            declaration.validate_sizes()?;
        }
        for (name, export) in &self.values {
            identifier(name)?;
            match export {
                Export::Function(f) => {
                    f.validate(name)?;
                    if version == Self::TEMPORAL_VERSION
                        && f.summary.output.is_none()
                        && !Kind::Function(f.signature.clone()).has_parameters()
                    {
                        return Err(format!("missing temporal result summary for {name}"));
                    }
                }
                Export::Value(port) => {
                    if version == Self::TEMPORAL_VERSION && matches!(port, ValuePort::Legacy(_)) {
                        return Err(format!("missing temporal evidence for {name}"));
                    }
                    port.validate()?;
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
        let interface: Self = serde_json::from_slice(bytes)
            .map_err(|e| format!("{e}. Recompile the Platform interface producer"))?;
        interface.validate()?;
        Ok(interface)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct HandlerContract {
    /// Ordered, independently checked packet handlers implementing this
    /// activation. Empty for a handler that executes in its own right.
    pub(super) components: Vec<usize>,
    /// Checked producer and exact port of each required current reading.
    pub live_samples: BTreeMap<mech_core::type_system::kind::Event, String>,
    pub producers: BTreeMap<String, mech_core::type_system::kind::Event>,
    pub payload: Option<Kind>,
    pub entry: usize,
    pub observations: Vec<String>,
    pub writes: Bound,
    pub required: Vec<ProviderAccess>,
}

/// Private lexical input of a pattern handler. Source names cannot contain NUL.
pub(crate) const ACTIVATION_PAYLOAD: &str = "\0activation";

/// A trigger can wake several separately checked lexical bodies. Keep their
/// source positions, captures and effect contracts in declaration order.
#[derive(Clone, Debug)]
pub(crate) struct Handler {
    pub trigger: mech_syntax::document::ActivationTriggerSyntax,
    producers: BTreeMap<String, mech_core::type_system::kind::Event>,
    packet: bool,
    pub syntax: mech_syntax::document::SyntaxNode,
    pub body: Vec<Statement>,
    position: usize,
}

/// A symbolic check is reusable only in the defining module and for the
/// same signature. A cache hit must replay its transitive obligations too.
#[derive(Clone, Debug)]
struct CheckedInstance {
    body: Function,
    summary: Summary,
    writes: Box<[effects::WriteSite]>,
    calls: BTreeSet<String>,
    requests: Vec<(String, Signature)>,
}

/// Normal calls have one checked body per signature. Recursive calls may
/// enter a body at different sizes while sharing all kind and unit choices.
#[derive(Debug, Default)]
struct Specializations {
    bodies: Vec<Arc<CheckedInstance>>,
    entries: Vec<(Signature, Signature)>,
}

impl Specializations {
    fn bind_entry(&mut self, call: &Signature, body: &Signature) -> Result<()> {
        if let Some((_, previous)) = self.entries.iter().find(|(s, _)| s == call) {
            if previous != body {
                return Err("inconsistent recursive specialization".into());
            }
        } else {
            self.entries.push((call.clone(), body.clone()));
        }
        Ok(())
    }

    fn resolve(&self, call: &Signature) -> Option<&Arc<CheckedInstance>> {
        let body = self
            .entries
            .iter()
            .find_map(|(s, body)| (s == call).then_some(body))
            .unwrap_or(call);
        self.bodies
            .iter()
            .find(|instance| &instance.body.signature == body)
    }
}

type Instances = BTreeMap<String, Specializations>;

/// A name alone cannot identify the checked root that supplied a binding.
#[derive(Clone, Debug)]
struct OrderedOwner {
    name: Arc<str>,
    instances: Arc<std::sync::RwLock<Instances>>,
}

/// Resolve captures in lexical order even when two files each define a
/// constant at statement zero. Hidden dependencies have no predecessors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ConstantSource {
    owner: usize,
    index: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct OrderedRoot {
    pub(crate) values: crate::source_semantics::Declarations,
    ordinal: usize,
    previous: Option<OrderedOwner>,
}

#[derive(Clone, Debug)]
pub(crate) struct InlineSite {
    pub(crate) owner: mech_syntax::document::SyntaxNode,
    pub(crate) comment: bool,
    // Capture at entry to the recorded global, before its write replaces
    // the preceding version. Every witness and edge uses this one index.
    pub(crate) captures: BTreeMap<String, usize>,
}

#[derive(Clone, Debug)]
pub struct Module {
    writers: BTreeMap<String, BTreeSet<(mech_core::type_system::kind::Event, usize)>>,
    solving: bool,
    pub(crate) source: mech_syntax::document::SyntaxNode,
    pub(crate) ordered: Option<OrderedRoot>,
    // Participating root fences in source order, including hidden results.
    pub(crate) fences: Vec<(mech_syntax::document::SyntaxNode, bool)>,
    // An evaluated expression keeps its surrounding presentation node.
    // Comments contribute a slot without replacing the preceding result.
    pub(crate) inlines: BTreeMap<mech_syntax::document::TextSize, InlineSite>,
    // Count declarations before resolution consumes imports and aliases.
    pub(crate) declaration_preparation: bool,
    pub(crate) ieee_intermediates: bool,
    // Only the entry has host bindings. Neither a supplied sample nor a
    // declaration default is evidence about a subsequent turn.
    // Retain first-use order for inferred ports. Explicit ports arrive
    // in the schema order chosen by the host.
    pub(crate) host_inputs: Vec<(String, Kind)>,
    // A direct read preceding a state declaration sees an input for
    // that statement alone. The later mutable slot has its own identity.
    pub(crate) prior_inputs: BTreeMap<usize, String>,
    // A physical input carries cardinality, intervals and variant data that
    // its projected argument kind alone cannot reconstruct.
    pub(crate) host_schemas: BTreeMap<String, mech_core::SchemaDraft>,
    // Host-supplied observations remain inputs until the owning product
    // supplies a concrete resource request.
    pub(crate) detached_observations: BTreeMap<String, (Kind, mech_core::SchemaDraft)>,
    // Standalone document graphs may expose untyped inputs and keep
    // unresolved aliases as metadata. A runtime must resolve both.
    pub(crate) open_document: bool,
    // A requested live root can take a peer-typed input from its host.
    pub(crate) infer_peer_inputs: bool,
    // Only source-declared live signals are in scope in a machine body.
    // Imported snapshots and unannotated host samples carry no such grant.
    pub(crate) declared_inputs: BTreeMap<String, Kind>,
    // Only these free, annotated occurrences were validated as host inputs.
    pub(crate) host_input_sites: BTreeSet<mech_syntax::document::NodeId>,
    pub(crate) input_occurrences: BTreeMap<String, mech_syntax::document::SyntaxNode>,
    // Lexical name to (defining module, public export).
    pub(crate) value_imports: BTreeMap<String, (String, String)>,
    pub(crate) external_definitions: BTreeSet<String>,
    // The lexical destination is part of a resolved host binding. Two
    // aliases can share a wire request without sharing a grant.
    pub(crate) resolved_writes: Option<BTreeMap<String, mech_core::ExecutionResourceRequest>>,
    // A detached projection keeps the exact authorized requests until its
    // live and initializer dependencies have been separated.
    pub(crate) planning_reads: Option<BTreeMap<String, mech_core::ExecutionResourceRequest>>,
    name: String,
    pub(crate) kinds: Kinds,
    pub(crate) observation_bindings: BTreeSet<mech_core::type_system::temporal::ObservationBinding>,
    pub(crate) types: crate::source_semantics::DocumentTypes,
    pub(crate) machine_values: MachineValues,
    pub(crate) machines: BTreeMap<String, (crate::source_semantics::DeclaredFsm, Signature)>,
    pub(crate) declarations: Vec<crate::source_semantics::PendingNominalDeclaration>,
    pub(crate) imported_enum_qualifiers: BTreeMap<mech_core::NominalKey, String>,
    exports: Interface,
    selections: Vec<(String, mech_syntax::document::ExportDeclarationSyntax)>,
    locations: BTreeMap<String, usize>,
    pub(crate) catalog: crate::source_semantics::CatalogScope,
    builtins: BTreeMap<String, mech_core::FunctionExport>,
    symbols: BTreeMap<String, Export>,
    functions: BTreeMap<String, Function>,
    recursive: BTreeSet<String>,
    // A template is never annotated in place. Only a symbolic check of a
    // concrete signature can populate the expression records in its copy.
    instances: Arc<std::sync::RwLock<Instances>>,
    dependencies: BTreeMap<String, Interface>,
    specializations: Vec<(String, Signature)>,
    contexts: BTreeMap<String, Value>,
    // Lexical aliases still authorize each occurrence. The provider name
    // used for schema planning must also identify the live binding.
    pub(crate) read_schemas: BTreeMap<(String, String), (String, Kind, mech_core::SchemaDraft)>,
    requirements: Vec<ProviderAccess>,
    global_count: usize,
    pub(crate) global_observations: Vec<String>,
    pub(crate) globals: Vec<Statement>,
    pub(crate) handlers: Vec<Handler>,
    handler_contracts: Vec<HandlerContract>,
    schedule: Vec<usize>,
    #[cfg(test)]
    instance: Arc<()>,
    constants: BTreeMap<String, Value>,
    // Defining declaration and its direct immutable dependencies.
    constant_sources: BTreeMap<String, (ConstantSource, BTreeSet<String>)>,
    checked: State,
    writes: Bound,
}

#[derive(Clone, Debug, Default)]
pub struct State {
    #[cfg(test)]
    instance: Option<Arc<()>>,
    bindings: BTreeMap<String, Binding>,
    // Contracts outlive the sample used at activation. Every handler
    // and the graph builder share these checked receiver plans.
    retained_intervals: BTreeMap<String, Arc<ReceiverSizes>>,
    last: Option<Value>,
    result_name: Option<String>,
}
impl State {
    /// Statically established change bound, independent of this turn's value.
    pub fn stability(&self, name: &str) -> Option<mech_core::type_system::kind::Contract> {
        self.bindings
            .get(name)
            .filter(|b| b.moved.is_none())
            .map(|b| b.signal.stability())
    }

    pub fn bindings(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.bindings
            .iter()
            .filter(|(_, b)| b.moved.is_none())
            .map(|(key, b)| (key.as_str(), b.observed()))
    }
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.bindings
            .get(name)
            .filter(|b| b.moved.is_none())
            .map(Binding::observed)
    }
    /// Activation may use the checked initializer even when the current
    /// turn can no longer assume that value.
    pub(crate) fn initializer(&self, name: &str) -> Option<&Value> {
        let binding = self.bindings.get(name)?;
        if binding.moved.is_some() {
            return None;
        }
        // The last ordinary assignment is not the declaration's seed.
        if binding.mutable {
            binding.initial.as_deref()
        } else {
            Some(&binding.value)
        }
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
struct OwnerMove {
    line: usize,
    receiver: String,
    successor: Option<String>,
}

#[derive(Clone, Debug)]
struct Binding {
    signal: Box<Signal>,
    callback: Option<Arc<instruction::CheckedChoice>>,
    selector: Option<Arc<SelectorId>>,
    value: Value,
    initial: Option<Box<Value>>,
    // A computed first-turn matrix is useful for inspection. Subsequent
    // expressions must read the live version through `value`.
    candidate: Option<Box<Value>>,
    // Keep the destination independent of the most recently observed axes.
    // This is needed when a mutable <[T]> is initialized by a concrete row.
    dynamic_matrix: Option<Kind>,
    mutable: bool,
    borrowed: bool,
    constant: bool,
    // Filtering bare integer lanes preserves their eligibility as ordinals.
    // Its ordinary value still has the default matrix representation.
    integer_grid: bool,
    // A rounding operation can prove that an immutable scalar is whole.
    // Keep its floating representation until an actual ordinal use.
    rounded_position: bool,
    // A live input or arm parameter can supply a checked positional read.
    // State and equations need separate whole-position evidence.
    input_parameter: bool,
    moved: Option<Box<OwnerMove>>,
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
    Id(u64),
    Index(std::num::NonZeroU64),
    Items(Vec<Value>),
    SharedMatrix(Arc<Vec<Value>>),
    Context(String),
    Function(Arc<SelectedFunction>),
    Lambda(Arc<Inline>),
    #[cfg(test)]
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
        | Kind::Set(repr)
        | Kind::ExactSet(repr, _) => stores_context(repr),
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
    fn index(value: std::num::NonZeroU64) -> Self {
        Self {
            kind: Kind::Index,
            data: Data::Index(value),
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
            Data::Text(_) | Data::Id(_) | Data::Index(_) | Data::Bool(_) | Data::Kind => true,
            _ => false,
        }
    }
    /// Keep the core reason alongside the source diagnostic. In particular,
    /// an open literal has not yet acquired a stored representation.
    fn numeric_failure(n: &Number, target: Option<&NumericKind>, reason: String) -> CheckError {
        let code = match target {
            _ if reason == "floating overflow" => "source-semantics/non-finite-result",
            Some(k) if k.interval.is_some() => "source-semantics/integer-interval-violation",
            _ if n.is_open() => "source-semantics/invalid-number-literal",
            Some(k) if k.repr.is_integer() && n.as_rational().is_some_and(|v| !v.is_integer()) => {
                "source-semantics/fractional-integer-store"
            }
            _ => return reason.into(),
        };
        CheckError::new(code, reason)
    }

    fn fixed(mut self) -> CheckResult<Self> {
        if self.kind == Kind::Any
            && let Data::Number(n) = self.data
        {
            self = Self::numeric(
                n.resolve(None)
                    .map_err(|reason| Self::numeric_failure(&n, None, reason))?,
            );
        }
        Ok(self)
    }
}

impl Module {
    pub fn interface(&self) -> &Interface {
        &self.exports
    }
    /// Select the closed initializers required by this body, including their
    /// transitive inputs. Declaration order is topological for constants.
    fn constant_inputs(&self, names: impl Iterator<Item = String>) -> BTreeSet<ConstantSource> {
        let mut pending = names.collect::<Vec<_>>();
        let mut selected = BTreeSet::new();
        while let Some(name) = pending.pop() {
            if let Some((source, inputs)) = self.constant_sources.get(&name)
                && selected.insert(*source)
            {
                pending.extend(inputs.iter().cloned());
            }
        }
        selected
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
    /// Explain the mismatch with names available at the call site. Debug
    /// formatting a nominal declaration would expose its representation.
    fn kind_mismatch(&self, expected: &Kind, actual: &Kind) -> String {
        let describe = |kind: &Kind| {
            self.format_kind(kind).unwrap_or_else(|_| {
                if kind.has_nominal_payload() {
                    "an opaque kind".into()
                } else {
                    "a kind without a visible name".into()
                }
            })
        };
        format!(
            "expected {}, found {}",
            describe(expected),
            describe(actual)
        )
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
        self.handlers
            .iter()
            .zip(&self.handler_contracts)
            .filter_map(|(handler, contract)| {
                (handler.producers.contains_key(event)).then_some(contract.writes)
            })
            .reduce(Bound::sequence)
    }
    pub(crate) fn global_requirements(&self) -> &[ProviderAccess] {
        &self.requirements[..self.global_count]
    }

    pub fn has_handler(&self, event: &str) -> bool {
        self.handlers
            .iter()
            .any(|handler| handler.producers.contains_key(event))
    }
    pub fn statement_count(&self) -> usize {
        self.globals.len()
    }
    pub fn nominal_paths(&self) -> impl Iterator<Item = &[String]> {
        self.declarations.iter().map(|d| d.relative_path.as_ref())
    }
    pub fn writes(&self) -> Bound {
        self.writes
    }
    /// Resolve and check without granting access or loading a provider.
    pub fn compile(name: &str, source: &str, imports: &[Interface]) -> Result<Self> {
        Self::compile_source(name, source, imports, None)
    }

    /// Check a source module against the exact exports selected by the host.
    pub fn compile_with_catalog(
        name: &str,
        source: &str,
        imports: &[Interface],
        catalog: Arc<mech_core::FunctionCatalog>,
    ) -> Result<Self> {
        Self::compile_source(name, source, imports, Some(catalog))
    }

    fn compile_source(
        name: &str,
        source: &str,
        imports: &[Interface],
        catalog: Option<Arc<mech_core::FunctionCatalog>>,
    ) -> Result<Self> {
        let document = syntax::parse_document(source).map_err(|e| format!("{name}: {e}"))?;
        crate::CanonicalSourceFrontend
            .check_module(&document, name, imports, catalog)
            .map_err(|error| format!("{} [{}]", error.message, error.code))
    }
}

/// Linked semantic modules. Lower these into a resident artifact before
/// passing them to an execution host. Linking runs no provider operations.
#[derive(Default)]
pub struct Program {
    modules: BTreeMap<String, Module>,
    #[cfg(test)]
    backend: Option<Box<dyn NumericBackend>>,
    #[cfg(test)]
    unoptimized: bool,
    #[cfg(test)]
    optimizations: Optimizations,
    #[cfg(test)]
    stats: std::cell::Cell<ExecutionStats>,
}
impl Program {
    pub fn link(&mut self, module: Module) -> std::result::Result<(), crate::SourceSemanticError> {
        let diagnostic = |message: String| CheckError::from(message).into_source(&module.source);
        for (name, expected) in &module.dependencies {
            let dependency = self
                .modules
                .get(name)
                .filter(|dep| dep.interface() == expected)
                .ok_or_else(|| {
                    diagnostic(format!("missing or incompatible implementation of {name}"))
                })?;
            // A resident graph has one intermediate arithmetic policy.
            // Validate it before committing any requested specialization.
            if dependency.ieee_intermediates != module.ieee_intermediates {
                return Err(diagnostic(format!(
                    "incompatible float policy for {name} in {}",
                    module.name
                )));
            }
        }
        if self.modules.contains_key(&module.name) {
            return Err(diagnostic(format!("duplicate module {}", module.name)));
        }
        self.verify_specializations(module.specializations.clone())
            .map_err(|error| error.into_source(&module.source))?;
        self.modules.insert(module.name.clone(), module);
        Ok(())
    }
    /// A body-free import fixes the call contract in the client. Check
    /// the requested generic instances in their defining modules at link
    /// time, before the host creates a turn or enters any provider.
    fn verify_specializations(&self, mut requests: Vec<(String, Signature)>) -> CheckResult<()> {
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
            let mut frame = Frame::new(module, 0);
            let actual = frame
                .check_specialization(&id, &signature)
                .map_err(|e| {
                    e.context(format_args!("specialization of {id}"))
                        .at(&module.source)
                })?
                .ok_or("missing implementation")?;
            let contract = Summary::open(&signature)?;
            if !contract.permits(&actual) {
                return Err(format!("specialization of {id} exceeds its exported contract").into());
            }
            checked.push((id, signature));
            requests.extend(frame.specializations);
        }
        Ok(())
    }

    pub(crate) fn declarations(
        &self,
    ) -> impl Iterator<Item = &crate::source_semantics::PendingNominalDeclaration> {
        self.modules
            .values()
            .flat_map(|module| &module.declarations)
    }

    /// Only declarations and closed initializers can be linked without
    /// executing a dependency as a root. Never discard a state or assertion.
    pub(crate) fn ordered_dependencies(&self, requested: &BTreeSet<&str>) -> Result<()> {
        for (name, module) in &self.modules {
            if requested.contains(name.as_str()) {
                continue;
            }
            let closed = |key: &str| module.constant_sources.contains_key(key);
            if (module.ordered.is_some() && !module.follows(None))
                || !module.host_inputs.is_empty()
                || !module.handlers.is_empty()
                || !module.contexts.is_empty()
                || !module.requirements().is_empty()
                || module.globals.iter().any(|stmt| match &stmt.form {
                    Form::Define { name, .. } | Form::Evaluate(Expr::Name(name)) => !closed(name),
                    Form::Destructure { names, .. } => names.iter().any(|(key, _)| !closed(key)),
                    _ => true,
                })
            {
                return Err(format!(
                    "ordered dependency {name} requires live top-level evaluation"
                ));
            }
        }
        Ok(())
    }

    pub fn module(&self, name: &str) -> Option<&Module> {
        self.modules.get(name)
    }
}

// A blocked name shadows an outer constant without retaining its value.
type Captures = BTreeMap<String, Option<Value>>;

/// Preserve the binding selected at the read, even if a later declaration
/// shadows its spelling. Activation planning consumes only local inputs.
#[derive(Default)]
struct Reads {
    locals: BTreeSet<String>,
    captures: BTreeSet<String>,
    module: BTreeSet<String>,
}

struct Frame<'a> {
    activation: Option<mech_core::type_system::kind::Event>,
    formals: Vec<Signal>,
    captures: Captures,
    module: &'a Module,
    #[cfg(test)]
    program: Option<&'a Program>,
    #[cfg(test)]
    environment: Option<&'a dyn TurnEnvironment>,
    #[cfg(test)]
    tx: Option<&'a mut dyn oracle::Transaction>,
    depth: usize,
    // Machine arms have a local frame but can only call synchronous machines.
    enclosing_machine: Option<&'a str>,
    selecting: bool,
    recording: bool,
    reads: Option<std::cell::RefCell<Reads>>,
    // Only the requested document's global check may introduce input slots.
    free_inputs: Option<(
        &'a crate::source_semantics::Declarations,
        &'a mut Vec<String>,
    )>,
    size_axes: BTreeMap<String, (String, MatrixAxis)>,
    #[cfg(test)]
    optimized: bool,
    active: BTreeMap<String, Signature>,
    specializations: Vec<(String, Signature)>,
    facts: guards::Facts,
    line: usize,
    locals: State,
    flow: Flow,
}
