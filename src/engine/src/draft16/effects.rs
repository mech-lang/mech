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

#[derive(Clone, Debug, Default)]
pub(super) struct Flow {
    pub actions: Vec<ProviderAccess>,
    /// Names of lexical observations in first-use order. The capability
    /// manifest is deduplicated by provider and cannot recover aliases.
    pub observations: Vec<String>,
    pub bound: Option<Bound>,
    pub calls: BTreeSet<String>,
    pub may_fail: bool,
}
impl Flow {
    pub fn writes(&self) -> Bound {
        self.bound.unwrap_or(Bound::ZERO)
    }
    pub fn add(&mut self, count: Bound) {
        self.bound = Some(self.writes().sequence(count));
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
    pub fn join(&mut self, other: Self) {
        for name in &other.observations {
            self.observe(name);
        }
        self.bound = Some(self.writes().max(other.writes()));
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
