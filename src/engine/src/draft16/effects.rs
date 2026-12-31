//! Counts apply to logical actions, before staging or coalescing. Overflow
//! cannot satisfy any representable finite slot, including u64::MAX.
use super::*;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialOrd, PartialEq, Serialize, Deserialize)]
pub enum Bound {
    Finite(u64),
    Unknown,
}

impl Bound {
    pub const ZERO: Self = Self::Finite(0);

    pub fn sequence(self, rhs: Self) -> Self {
        match (self, rhs) {
            (Self::Finite(a), Self::Finite(b)) => {
                a.checked_add(b).map_or(Self::Unknown, Self::Finite)
            }
            _ => Self::Unknown,
        }
    }
    pub fn times(self, rhs: Self) -> Self {
        match (self, rhs) {
            (Self::ZERO, _) | (_, Self::ZERO) => Self::ZERO,
            (Self::Finite(a), Self::Finite(b)) => {
                a.checked_mul(b).map_or(Self::Unknown, Self::Finite)
            }
            _ => Self::Unknown,
        }
    }
    /// A loop executes its test once more than its body.
    pub fn repetition(setup: Self, test: Self, trips: Self, body: Self) -> Self {
        setup
            .sequence(test)
            .sequence(trips.times(test.sequence(body)))
    }
    pub(super) fn limit(self) -> Option<u64> {
        match self {
            Self::Finite(n) => Some(n),
            Self::Unknown => None,
        }
    }
}
impl std::fmt::Display for Bound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Finite(n) => write!(f, "{n}"),
            Self::Unknown => f.write_str("unknown"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Requirement {
    /// Zero-based index of the context input in the exported signature.
    pub input: usize,
    pub access: Access,
    pub recovery: Recovery,
    /// Assignment changes the current sample. A send only captures a payload.
    pub assignment: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Recovery {
    Observe,
    Deferred,
    Prepared,
}

/// The input and clause address the grant in the declared signature. The
/// corresponding requirement carries the effective (possibly narrower)
/// path and the exact port kind. Both vectors use requirement order, not
/// execution order. A grant can cover many dynamic invocations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ProviderPort {
    input: usize,
    clause: usize,
    action: ProviderAction,
}

/// The payload of a sample or take is a reply. A send or assignment has
/// a request and no reply. Assignment also changes the next observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderAction {
    Sample,
    Send,
    Assign,
    Take,
}

impl ProviderAction {
    fn resolve(access: &Access, assignment: bool) -> Result<Self> {
        match (access.operation.as_str(), assignment) {
            (":read", false) => Ok(Self::Sample),
            (":write", false) => Ok(Self::Send),
            (":write", true) => Ok(Self::Assign),
            (":consume", false) => Ok(Self::Take),
            (op, true) => Err(format!("invalid assignment protocol for {op}")),
            (op, false) => Err(format!("missing recovery contract for {op}")),
        }
    }

    pub(super) fn operation(self) -> &'static str {
        match self {
            Self::Sample => ":read",
            Self::Send | Self::Assign => ":write",
            Self::Take => ":consume",
        }
    }

    /// A consuming input needs a participant. It cannot be represented
    /// by a read, an assignment or a deferred send.
    pub fn intent(self) -> mech_core::ResourceIntent {
        use mech_core::ResourceIntent;
        match self {
            Self::Sample => ResourceIntent::Read,
            Self::Send => ResourceIntent::Send,
            Self::Assign => ResourceIntent::Assign,
            Self::Take => ResourceIntent::Consume,
        }
    }

    fn recovery(self) -> Recovery {
        match self {
            Self::Sample => Recovery::Observe,
            Self::Send | Self::Assign => Recovery::Deferred,
            Self::Take => Recovery::Prepared,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum ResultOwnership {
    Copy,
    Owner,
    Specialize,
}

impl ResultOwnership {
    fn of(result: &Kind) -> Self {
        if result.affine() {
            Self::Owner
        } else if result.has_parameters() {
            Self::Specialize
        } else {
            Self::Copy
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Schedule {
    Pure,
    Ordered,
    InTurn,
    Isolated,
}

/// A call depends conservatively on all argument versions, including
/// callback selection and otherwise unused size witnesses. Read keeps an
/// owner live until entry. Consume ends that version and obliges the
/// caller to replace a retained place on every committing path. Only an
/// owned result can supply a successor. Which place receives it belongs
/// to the caller, never to the export.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct CallObligations {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    temporal: Vec<(usize, mech_core::type_system::kind::Contract)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    guarantees: Vec<mech_core::type_system::kind::Contract>,
    inputs: Box<[mech_core::AccessMode]>,
    result: ResultOwnership,
    ports: Box<[ProviderPort]>,
    schedule: Schedule,
}

impl CallObligations {
    fn resolve(
        sig: &Signature,
        writes: Bound,
        requires: &[Requirement],
        may_fail: bool,
        checks_before_return: bool,
    ) -> Result<Self> {
        use mech_core::AccessMode;
        let mut schedule = if writes != Bound::ZERO || !requires.is_empty() {
            Schedule::InTurn
        } else if may_fail
            || checks_before_return
            || sig.inputs.iter().any(|p| p.consume)
            || sig.result.affine()
        {
            Schedule::Ordered
        } else {
            Schedule::Pure
        };
        let mut ports = Vec::with_capacity(requires.len());
        for req in requires {
            let Some(Param {
                kind: Kind::Context(view),
                ..
            }) = sig.inputs.get(req.input)
            else {
                return Err("effect requires a missing context input".into());
            };
            let action = ProviderAction::resolve(&req.access, req.assignment)?;
            let invalid = || format!("invalid access evidence for {}", req.access.path);
            let clause = view
                .iter()
                .position(|c| c.covers(&req.access))
                .ok_or_else(invalid)?;
            if action.recovery() != req.recovery {
                return Err(format!(
                    "{}: {action:?} requires {:?} recovery, got {:?}",
                    invalid(),
                    action.recovery(),
                    req.recovery
                ));
            }
            if req.access.payload.is_none()
                || writes == Bound::ZERO && action != ProviderAction::Sample
            {
                return Err(invalid());
            }
            if !may_fail {
                return Err("missing provider failure obligation".into());
            }
            if action == ProviderAction::Take {
                schedule = Schedule::Isolated;
            }
            ports.push(ProviderPort {
                input: req.input,
                clause,
                action,
            });
        }
        Ok(Self {
            inputs: sig
                .inputs
                .iter()
                .map(|p| {
                    if p.consume {
                        AccessMode::Consume
                    } else {
                        AccessMode::Read
                    }
                })
                .collect(),
            result: ResultOwnership::of(&sig.result),
            ports: ports.into_boxed_slice(),
            temporal: sig
                .inputs
                .iter()
                .enumerate()
                .filter(|(_, p)| !p.temporal.unrestricted())
                .map(|(i, p)| (i, p.temporal.clone()))
                .collect(),
            guarantees: sig.guarantees.clone(),
            schedule,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) output: Option<Box<Signal>>,
    pub writes: Bound,
    pub requires: Vec<Requirement>,
    pub may_fail: bool,
    /// A lexical assertion must precede the consumer of the result.
    /// A fallible arithmetic operation already orders its own data edge.
    pub(crate) checks_before_return: bool,
    obligations: CallObligations,
}

/// Keep source names for checking and link identity. Only the compiled
/// request carries the terminal provider's canonical base and stream.
fn cli_port(provider: &str) -> Option<(&str, &str)> {
    let (base, endpoint) = match provider.strip_prefix("cli://") {
        Some(uri) => match uri.split_once('/') {
            Some(("", _)) => return None,
            Some((_, endpoint)) => (Some(provider), endpoint),
            None => (None, uri),
        },
        None => (None, provider.strip_prefix("cli/")?),
    };
    let default = match endpoint {
        "args" => "cli://cli/args",
        "env" => "cli://cli/env",
        "stdin" => "cli://cli/stdin",
        "stdout" => "cli://cli/stdout",
        "stderr" => "cli://cli/stderr",
        _ => return None,
    };
    Some((base.unwrap_or(default), endpoint))
}

pub(super) fn cli_endpoint(provider: &str) -> Option<&str> {
    cli_port(provider).map(|(_, endpoint)| endpoint)
}

pub(super) fn cli_payload(path: &str) -> Kind {
    if path == "bytes" {
        Kind::Matrix(
            Box::new(Kind::Numeric(NumericKind::scalar(Repr::U8))),
            // Both dimensions belong to the turn. The provider
            // validates the row count on the schema or actual payload.
            vec![Size::Any, Size::Any],
        )
    } else {
        Kind::String
    }
}

pub(super) fn cli_output_payload(provider: &str, path: &str) -> Option<Kind> {
    matches!(cli_endpoint(provider), Some("stdout" | "stderr")).then(|| cli_payload(path))
}

/// A terminal stream supports ordered sends. An assignment would also
/// replace the readable sample and requires a different host protocol.
pub(super) fn check_protocol(provider: &str, action: ProviderAction) -> Result<()> {
    if action == ProviderAction::Assign
        && matches!(cli_endpoint(provider), Some("stdout" | "stderr"))
    {
        return Err(format!(
            "{provider} is send-only. Use <- instead of assignment"
        ));
    }
    Ok(())
}

impl Summary {
    // The public open writer contract carries deferred sends only. Keep
    // assignment requirements on concrete calls and reject any conversion
    // that would discard the protocol bit, even at an unlimited count.
    pub(crate) fn check_slot_protocol(&self) -> Result<()> {
        if let Some(action) = self.requires.iter().find(|req| req.assignment) {
            return Err(format!(
                "assignment to {} cannot fill a send-only callback slot",
                action.access.path
            ));
        }
        Ok(())
    }

    /// Checked at interface admission and again before graph emission.
    /// Forwarding changes the binding, never the access protocol.
    pub(super) fn accesses(&self) -> impl Iterator<Item = (&Requirement, ProviderAction)> {
        self.requires
            .iter()
            .zip(&self.obligations.ports)
            .map(|(req, port)| (req, port.action))
    }

    pub(crate) fn observations(&self) -> impl Iterator<Item = &Requirement> {
        self.accesses()
            .filter_map(|(req, op)| (op == ProviderAction::Sample).then_some(req))
    }

    fn checked(
        sig: &Signature,
        writes: Bound,
        requires: Vec<Requirement>,
        may_fail: bool,
        checks_before_return: bool,
    ) -> Result<Self> {
        let obligations =
            CallObligations::resolve(sig, writes, &requires, may_fail, checks_before_return)?;
        Ok(Self {
            output: None,
            writes,
            requires,
            may_fail,
            checks_before_return,
            obligations,
        })
    }

    pub(super) fn local(sig: &Signature, may_fail: bool) -> Result<Self> {
        Self::checked(sig, Bound::ZERO, Vec::new(), may_fail, false)
    }

    pub(super) fn consumes(&self, input: usize) -> bool {
        self.obligations.inputs[input] == mech_core::AccessMode::Consume
    }

    /// In an open call every operation in every view may occur. A zero
    /// contract eliminates mutation requirements, never the read grants.
    pub(super) fn open(sig: &Signature) -> Result<Self> {
        let mut writes = Bound::ZERO;
        let mut requires = Vec::new();
        for (input, param) in sig.inputs.iter().enumerate() {
            if let Kind::Context(view) = &param.kind {
                for access in view {
                    let recovery = ProviderAction::resolve(access, false)?.recovery();
                    if recovery != Recovery::Observe {
                        if sig.writes == Some(0) {
                            continue;
                        }
                        writes = sig.writes.map_or(Bound::Unknown, Bound::Finite);
                    }
                    if access.payload.is_none() {
                        return Err(format!(
                            "unresolved schema on open context path {}",
                            access.path
                        ));
                    }
                    requires.push(Requirement {
                        input,
                        access: access.clone(),
                        recovery,
                        assignment: false,
                    });
                }
            }
            if let Kind::Function(callback) = &param.kind
                && Self::open(callback)?.writes != Bound::ZERO
            {
                writes = sig.writes.map_or(Bound::Unknown, Bound::Finite);
            }
        }
        // An open target may assert before returning, even in a quiet slot.
        Self::checked(sig, writes, requires, true, true)
    }

    pub(super) fn validate(&self, sig: &Signature) -> Result<()> {
        if sig.writes != self.writes.limit() {
            return Err("write evidence disagrees with signature".into());
        }
        if self.writes != Bound::ZERO && sig.open_write_bound() == Some(0) {
            return Err("write evidence has no writable input".into());
        }
        self.verify_obligations(sig)
    }

    /// The implementation may need fewer permissions than the public
    /// contract. Compare the whole operation, including its protocol.
    pub(crate) fn permits(&self, actual: &Self) -> bool {
        self.obligations.inputs == actual.obligations.inputs
            && (self.obligations.result == ResultOwnership::Specialize
                || self.obligations.result == actual.obligations.result)
            && (self.may_fail || !actual.may_fail)
            && (self.checks_before_return || !actual.checks_before_return)
            && self.writes >= actual.writes
            && actual.requires.iter().all(|r| {
                self.requires.iter().any(|allowed| {
                    allowed.input == r.input
                        && allowed.recovery == r.recovery
                        && allowed.assignment == r.assignment
                        && allowed.access.covers(&r.access)
                })
            })
    }

    pub(super) fn verify_obligations(&self, sig: &Signature) -> Result<()> {
        if let Some(output) = &self.output {
            output.verify_output(sig)?;
        }
        let expected = CallObligations::resolve(
            sig,
            self.writes,
            &self.requires,
            self.may_fail,
            self.checks_before_return,
        )?;
        // Inspect the resolved actions only after validating the path,
        // protocol and recovery of every supplied requirement.
        if self.writes != Bound::ZERO
            && sig.inputs.iter().any(|p| {
                matches!(&p.kind, Kind::Context(view)
                if view.iter().any(|a| a.operation != ":read"))
            })
            && !expected
                .ports
                .iter()
                .any(|p| p.action != ProviderAction::Sample)
        {
            return Err("missing typed path for a possible provider mutation".into());
        }
        if expected.inputs != self.obligations.inputs {
            return Err("call obligations disagree with transfer modes".into());
        }
        if expected
            .ports
            .iter()
            .zip(&self.obligations.ports)
            .any(|(active, saved)| {
                active.action == ProviderAction::Assign && saved.action == ProviderAction::Send
            })
        {
            return Err("assignment conflicts with send-only provider obligations".into());
        }
        if expected != self.obligations {
            return Err("inconsistent provider, result or scheduling obligations".into());
        }
        Ok(())
    }
}

/// Typed accesses after substitution of the entry module's context bindings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderAccess {
    pub provider: String,
    pub access: Access,
    pub protocol: ProviderAction,
}

impl ProviderAccess {
    pub(crate) fn matches_port(
        &self,
        provider: &str,
        path: &str,
        operation: &str,
        intent: mech_core::ResourceIntent,
        kind: &Kind,
    ) -> bool {
        self.provider == provider
            && self.protocol.intent() == intent
            && self.access.operation == operation
            && self.permits_operation()
            && self.access.path == path
            && self.access.payload.as_ref().is_some_and(|declared| {
                // A checked receiver retains the producer's concrete extents
                // for wildcard axes. Only dimensions may specialize here.
                declared == kind
                    || matches!((declared, kind),
                    (Kind::Matrix(a, _), Kind::Matrix(b, _)) if a == b && declared.accepts(kind))
            })
    }

    fn permits_operation(&self) -> bool {
        self.access
            .operation
            .strip_prefix(':')
            .is_some_and(|operation| {
                mech_core::type_system::context_path::permits_operation(
                    self.protocol.intent(),
                    operation,
                )
            })
    }

    /// Form the requirement from the verified protocol, including an
    /// unselected target whose grant must still be present at admission.
    pub(crate) fn request(
        &self,
        alias: &str,
        registered: &BTreeSet<String>,
    ) -> Result<mech_core::ExecutionResourceRequest> {
        use mech_core::ResourceDelivery;
        if !self.permits_operation() {
            return Err("provider operation differs from its checked protocol".into());
        }
        check_protocol(&self.provider, self.protocol)?;
        let name = if matches!(self.protocol, ProviderAction::Send | ProviderAction::Assign)
            && self.provider.contains("://")
        {
            mech_core::type_system::context_path::provider_context_name(&self.provider)
        } else {
            alias.trim_start_matches('@')
        };
        let source = (self.provider.as_str(), name);
        let (base, name) = match (self.protocol, cli_port(&self.provider)) {
            (ProviderAction::Send, Some(port @ (_, "stdout" | "stderr")))
            | (ProviderAction::Sample, Some(port @ (_, "args" | "env" | "stdin"))) => port,
            _ => source,
        };
        Ok(mech_core::ExecutionResourceRequest {
            base_uri: if registered.contains(&self.provider) {
                self.provider.clone()
            } else {
                base.into()
            },
            path: self.access.path.clone(),
            context_name: name.into(),
            operation: self.access.operation.trim_start_matches(':').into(),
            intent: self.protocol.intent(),
            delivery: match self.protocol {
                ProviderAction::Sample => ResourceDelivery::Live,
                _ => ResourceDelivery::Snapshot,
            },
        })
    }
}

/// One contributor to the bound on a maximal path. The public requirements
/// are a set of permissions, so two writes to one path cannot be recovered
/// from them. Keep occurrences local to the checked specialization.
#[derive(Clone, Debug)]
pub(super) struct WriteSite {
    action: &'static str,
    name: Box<str>,
    line: usize,
    column: Option<usize>,
    count: Bound,
}

impl std::fmt::Display for WriteSite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.action, self.name)?;
        if self.line > 0 {
            write!(f, " at line {}", self.line)?;
            if let Some(column) = self.column {
                write!(f, ", byte {column}")?;
            }
        }
        if self.count != Bound::Finite(1) {
            write!(f, " (bound {})", self.count)?;
        }
        Ok(())
    }
}

impl Frame<'_> {
    // Attribute only the contract actually checked. In particular, the
    // current value of a widened slot is not evidence for its next caller.
    pub(super) fn write_limit_error(
        &self,
        limit: u64,
        candidate: &Signature,
        value: &Value,
        source: Option<&Expr>,
    ) -> String {
        let bound = candidate.writes.map_or(Bound::Unknown, Bound::Finite);
        let binding = match source {
            Some(Expr::Name(name)) => Some(name.as_str()),
            _ => None,
        };
        let target = match &value.data {
            Data::Function(f) if f.signature.writes == candidate.writes => Some(f.as_ref()),
            _ => None,
        };
        let name = target
            .map(|f| f.origin.as_str())
            .or(binding)
            .unwrap_or("callback");
        let reason = format!("write limit {limit} exceeded by {name}, bound {bound}");
        if let Some(f) = target
            && let Some((home, key)) = f.origin.rsplit_once('/')
            && home == self.module.name
            && let Some(key) = self.module.implementation_name(key)
            && let Ok(entries) = self.module.instances.read()
            && let Some(instance) = entries
                .get(key)
                .and_then(|versions| versions.resolve(&f.signature))
            && instance.summary.writes == bound
            && !instance.writes.is_empty()
        {
            let path = instance
                .writes
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" then ");
            return format!("{reason} from {path}");
        }
        // Interfaces expose requirements, never private source locations.
        // Label this as a view, not as a count of duplicate-free operations.
        let contract = target.and_then(|f| {
            self.module
                .linked_callables()
                .find(|c| c.origin == f.origin)
        });
        let open;
        let summary = if let Some(c) = contract {
            &c.summary
        } else if let Ok(s) = Summary::open(candidate) {
            open = s;
            &open
        } else {
            return reason;
        };
        let paths = summary
            .requires
            .iter()
            .filter(|r| r.recovery != Recovery::Observe)
            .map(|r| format!("{}({})", r.access.operation, r.access.path))
            .collect::<Vec<_>>();
        if paths.is_empty() {
            reason
        } else {
            format!("{reason} with possible {}", paths.join(", "))
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Flow {
    pub fresh_inputs: BTreeSet<mech_core::type_system::kind::Event>,
    pub output: Option<Box<Signal>>,
    pub actions: Vec<ProviderAccess>,
    /// Names of lexical observations in first-use order. The capability
    /// manifest is deduplicated by provider and cannot recover aliases.
    pub observations: Vec<String>,
    bound: Option<Bound>,
    pub sites: Vec<WriteSite>,
    pub calls: BTreeSet<String>,
    pub may_fail: bool,
    pub checks_before_return: bool,
}
impl Flow {
    pub fn writes(&self) -> Bound {
        self.bound.unwrap_or(Bound::ZERO)
    }
    pub fn add_write(
        &mut self,
        count: Bound,
        action: &'static str,
        name: &str,
        line: usize,
        source: Option<&mech_syntax::document::SyntaxNode>,
    ) {
        if count == Bound::ZERO {
            return;
        }
        let (line, column) = source.map_or((line, None), |node| {
            let (line, column) = super::instruction::location(node);
            (line, Some(column))
        });
        self.bound = Some(self.writes().sequence(count));
        self.sites.push(WriteSite {
            action,
            name: name.into(),
            line,
            column,
            count,
        });
    }
    pub fn access(&mut self, name: &str, access: Access, protocol: ProviderAction) {
        let action = ProviderAccess {
            provider: name.to_owned(),
            access,
            protocol,
        };
        if !self.actions.contains(&action) {
            self.actions.push(action);
        }
    }
    pub fn observe(&mut self, name: &str) {
        if !self.observations.iter().any(|p| p == name) {
            self.observations.push(name.to_owned());
        }
    }
    /// Keep one path attaining the maximum. Grants and dependency evidence
    /// still cover all alternatives, including shorter failing prefixes.
    pub fn join(&mut self, mut other: Self) {
        if other.writes() > self.writes() {
            self.bound = other.bound;
            self.sites = std::mem::take(&mut other.sites);
        }
        self.include(other);
    }
    /// A selected branch follows the already checked prefix exactly once.
    pub fn sequence(&mut self, mut next: Self) {
        self.bound = Some(self.writes().sequence(next.writes()));
        self.sites.append(&mut next.sites);
        self.include(next);
    }

    pub fn include(&mut self, other: Self) {
        self.fresh_inputs.extend(other.fresh_inputs);
        if let Some(output) = other.output {
            if let Some(existing) = &mut self.output {
                existing.join(&output);
            } else {
                self.output = Some(output);
            }
        }
        for name in &other.observations {
            self.observe(name);
        }
        self.calls.extend(other.calls);
        for action in other.actions {
            self.access(&action.provider, action.access, action.protocol);
        }
        self.may_fail |= other.may_fail;
        self.checks_before_return |= other.checks_before_return;
    }
    pub fn summary(&self, sig: &Signature) -> Result<Summary> {
        let mut requires = vec![];
        for ProviderAccess {
            provider: name,
            access,
            protocol,
        } in &self.actions
        {
            let input = sig
                .inputs
                .iter()
                .position(|p| p.name.as_ref() == Some(name))
                .ok_or_else(|| format!("pass {name} as an explicit context input"))?;
            let req = Requirement {
                input,
                access: access.clone(),
                recovery: protocol.recovery(),
                assignment: *protocol == ProviderAction::Assign,
            };
            if !requires.contains(&req) {
                requires.push(req);
            }
        }
        requires.sort_by(|a, b| {
            (a.input, &a.access.operation, &a.access.path).cmp(&(
                b.input,
                &b.access.operation,
                &b.access.path,
            ))
        });
        let mut summary = Summary::checked(
            sig,
            self.writes(),
            requires,
            self.may_fail,
            self.checks_before_return,
        )?;
        summary.output = self.output.clone();
        Ok(summary)
    }
}
