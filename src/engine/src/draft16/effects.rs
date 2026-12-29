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

fn recovery(access: &Access) -> Result<Recovery> {
    match access.operation.as_str() {
        ":write" => Ok(Recovery::Deferred),
        ":read" => Ok(Recovery::Observe),
        ":consume" => Ok(Recovery::Prepared),
        op => Err(format!("missing recovery contract for {op}")),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    pub writes: Bound,
    pub requires: Vec<Requirement>,
    pub may_fail: bool,
}

/// A terminal stream supports ordered sends. An assignment would also
/// replace the readable sample and requires a different host protocol.
pub(super) fn check_protocol(provider: &str, assignment: bool) -> Result<()> {
    if assignment
        && matches!(
            provider,
            "cli/stdout"
                | "cli://stdout"
                | "cli://cli/stdout"
                | "cli/stderr"
                | "cli://stderr"
                | "cli://cli/stderr"
        )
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

    pub(crate) fn observations(&self) -> impl Iterator<Item = &Requirement> {
        self.requires
            .iter()
            .filter(|req| req.recovery == Recovery::Observe)
    }

    pub(super) fn empty() -> Self {
        Self {
            writes: Bound::ZERO,
            requires: vec![],
            may_fail: false,
        }
    }

    /// In an open call every operation in every view may occur. A zero
    /// contract eliminates mutation requirements, never the read grants.
    pub(super) fn open(sig: &Signature) -> Result<Self> {
        let mut summary = Self::empty();
        summary.may_fail = true;
        for (input, param) in sig.inputs.iter().enumerate() {
            if let Kind::Context(view) = &param.kind {
                for access in view {
                    let recovery = recovery(access)?;
                    if recovery != Recovery::Observe {
                        if sig.writes == Some(0) {
                            continue;
                        }
                        summary.writes = sig.writes.map_or(Bound::Unknown, Bound::Finite);
                    }
                    if access.payload.is_none() {
                        return Err(format!(
                            "unresolved schema on open context path {}",
                            access.path
                        ));
                    }
                    summary.requires.push(Requirement {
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
                summary.writes = sig.writes.map_or(Bound::Unknown, Bound::Finite);
            }
        }
        Ok(summary)
    }

    pub(super) fn validate(&self, sig: &Signature) -> Result<()> {
        if sig.writes != self.writes.limit() {
            return Err("write evidence disagrees with signature".into());
        }
        if self.writes != Bound::ZERO {
            if sig.open_write_bound() == Some(0) {
                return Err("write evidence has no writable input".into());
            }
            let direct=sig.inputs.iter().any(|p| matches!(&p.kind, Kind::Context(view) if view.iter().any(|a| a.operation!=":read")));
            if direct
                && !self
                    .requires
                    .iter()
                    .any(|r| r.recovery != Recovery::Observe)
            {
                return Err("missing typed path for a possible provider mutation".into());
            }
        }
        for req in &self.requires {
            let Some(Param {
                kind: Kind::Context(view),
                ..
            }) = sig.inputs.get(req.input)
            else {
                return Err("effect requires a missing context input".into());
            };
            if req.assignment && req.recovery != Recovery::Deferred
                || req.access.payload.is_none()
                || !view.iter().any(|c| c.covers(&req.access))
                || recovery(&req.access)? != req.recovery
                || self.writes == Bound::ZERO && req.recovery != Recovery::Observe
            {
                return Err(format!("invalid access evidence for {}", req.access.path));
            }
        }
        Ok(())
    }
}

/// Typed accesses after substitution of the entry module's context bindings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderAccess {
    pub provider: String,
    pub access: Access,
    pub assignment: bool,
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
    pub actions: Vec<ProviderAccess>,
    /// Names of lexical observations in first-use order. The capability
    /// manifest is deduplicated by provider and cannot recover aliases.
    pub observations: Vec<String>,
    bound: Option<Bound>,
    pub sites: Vec<WriteSite>,
    pub calls: BTreeSet<String>,
    pub may_fail: bool,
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
            let (line, column) = node
                .source()
                .line_index()
                .line_and_byte_column(node.range().start);
            (line + 1, Some(column.0 as usize + 1))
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
    pub fn access(&mut self, name: &str, access: Access, assignment: bool) {
        let action = ProviderAccess {
            provider: name.to_owned(),
            access,
            assignment,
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
    pub fn include(&mut self, other: Self) {
        for name in &other.observations {
            self.observe(name);
        }
        self.calls.extend(other.calls);
        for action in other.actions {
            self.access(&action.provider, action.access, action.assignment);
        }
        self.may_fail |= other.may_fail;
    }
    pub fn summary(&self, sig: &Signature) -> Result<Summary> {
        let mut requires = vec![];
        for ProviderAccess {
            provider: name,
            access,
            assignment,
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
                recovery: recovery(access)?,
                assignment: *assignment,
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
        Ok(Summary {
            writes: self.writes(),
            requires,
            may_fail: self.may_fail,
        })
    }
}
