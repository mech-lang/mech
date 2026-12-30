//! Static evidence for a particular value version. The provider and turn
//! authorize the use of a live sample independently of its numeric kind.
use std::collections::BTreeSet;
use std::fmt;

#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Event {
    Tick,
    Named { module: String, name: String },
}

impl Event {
    pub fn name(&self) -> &str {
        match self {
            Self::Tick => "tick",
            Self::Named { name, .. } => name,
        }
    }
}

#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Contract {
    #[default]
    Any,
    Constant,
    Fixed,
    On(Events),
    Fresh(Event),
    /// A normalized conjunction. Single requirements keep their original
    /// representation, including in older serialized signatures.
    Combined {
        on: Option<Events>,
        fresh: Events,
    },
}

/// Keep declaration order for formatting. Equality and implication use
/// producer identity, independent of the source order.
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, Eq)]
pub struct Events(Vec<Event>);

impl Events {
    fn as_set(&self) -> BTreeSet<Event> {
        self.0.iter().cloned().collect()
    }
    pub fn contains(&self, event: &Event) -> bool {
        self.0.contains(event)
    }
}

impl PartialEq for Events {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 || self.as_set() == other.as_set()
    }
}

impl<const N: usize> From<[Event; N]> for Events {
    fn from(values: [Event; N]) -> Self {
        Self(values.into())
    }
}

impl Contract {
    pub fn resolve(
        clauses: &[crate::type_system::temporal::Clause<'_>],
        mut lookup: impl FnMut(&str) -> Result<Event, String>,
    ) -> Result<Self, String> {
        use crate::type_system::temporal::Clause;
        let mut on = None;
        let mut fresh = Vec::new();
        for clause in clauses {
            match clause {
                Clause::Constant | Clause::Fixed if clauses.len() != 1 => {
                    return Err("redundant or contradictory temporal requirement".into());
                }
                Clause::Constant => return Ok(Self::Constant),
                Clause::Fixed => return Ok(Self::Fixed),
                Clause::Fresh(name) => fresh.push(lookup(name)?),
                Clause::On(_) => {
                    let events =
                        Events(clause.events().map(&mut lookup).collect::<Result<_, _>>()?);
                    if on.replace(events).is_some() {
                        return Err("specify one :on bound for this value".into());
                    }
                }
            }
        }
        let contract = match (on, fresh.len()) {
            (None, 0) => return Err("empty temporal requirement".into()),
            (Some(events), 0) => Self::On(events),
            (None, 1) => Self::Fresh(fresh.pop().unwrap()),
            (on, _) => Self::Combined {
                on,
                fresh: Events(fresh),
            },
        };
        contract.validate()?;
        Ok(contract)
    }

    pub fn fresh_inputs(&self) -> &[Event] {
        match self {
            Self::Fresh(event) => std::slice::from_ref(event),
            Self::Combined { fresh, .. } => &fresh.0,
            _ => &[],
        }
    }

    pub fn change_bound(&self) -> Option<&Events> {
        match self {
            Self::On(events)
            | Self::Combined {
                on: Some(events), ..
            } => Some(events),
            _ => None,
        }
    }

    pub fn on(events: Vec<Event>) -> Result<Self, String> {
        let value = Self::On(Events(events));
        value.validate()?;
        Ok(value)
    }
}

impl fmt::Display for Contract {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            &self
                .format_with(|event| Ok(event.name().to_owned()))
                .map_err(|_| fmt::Error)?,
        )
    }
}

impl Contract {
    pub fn unrestricted(&self) -> bool {
        matches!(self, Self::Any)
    }

    pub fn validate(&self) -> Result<(), String> {
        let valid = |event: &Event| match event {
            Event::Tick => true,
            Event::Named { module, name } => !module.is_empty() && !name.is_empty(),
        };
        if let Some(events) = self.change_bound() {
            if events.as_set().len() != events.0.len() {
                return Err("duplicate temporal producer".into());
            }
            if events.0.is_empty() || !events.0.iter().all(valid) {
                return Err("empty or invalid temporal bound".into());
            }
        }
        let fresh = self.fresh_inputs();
        if matches!(self, Self::Combined { on, .. } if fresh.is_empty() || (fresh.len() == 1 && on.is_none()))
        {
            return Err("noncanonical temporal conjunction".into());
        }
        if fresh.iter().collect::<BTreeSet<_>>().len() != fresh.len() {
            return Err("duplicate temporal producer".into());
        }
        if !fresh.iter().all(valid) {
            return Err("invalid temporal producer".into());
        }
        Ok(())
    }

    /// Resolution and printing are inverses only in the same lexical scope.
    pub(crate) fn format_with(
        &self,
        mut visible: impl FnMut(&Event) -> Result<String, String>,
    ) -> Result<String, String> {
        match self {
            Self::Any => return Ok("unrestricted".into()),
            Self::Constant => return Ok(":constant".into()),
            Self::Fixed => return Ok(":fixed".into()),
            _ => (),
        }
        let mut terms = Vec::new();
        if let Some(events) = self.change_bound() {
            let names = events
                .0
                .iter()
                .map(&mut visible)
                .collect::<Result<Vec<_>, _>>()?;
            terms.push(format!(":on({})", names.join(", ")));
        }
        for event in self.fresh_inputs() {
            terms.push(format!(":fresh({})", visible(event)?));
        }
        Ok(match terms.as_slice() {
            [single] => single.clone(),
            _ => format!("{{{}}}", terms.join(", ")),
        })
    }

    pub fn implies(&self, requirement: &Self) -> bool {
        Facts::from_contract(self).satisfies(requirement)
    }
}

/// Possible historical contributions are independent of current ones.
/// An unspecified argument, including a fresh one, can also contain history.
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Eq)]
enum Held {
    Only(BTreeSet<Event>),
    Any,
}

impl Held {
    fn contains(&self, event: &Event) -> bool {
        match self {
            Self::Only(held) => held.contains(event),
            Self::Any => true,
        }
    }

    fn union(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::Only(a), Self::Only(b)) => Self::Only(a | b),
            _ => Self::Any,
        }
    }
}

#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    // The payload stays in the typed value or constant pool.
    known: bool,
    changes: Option<BTreeSet<Event>>,
    current: BTreeSet<Event>,
    held: Held,
}

impl Default for Facts {
    fn default() -> Self {
        Self {
            known: false,
            changes: None,
            current: BTreeSet::new(),
            held: Held::Any,
        }
    }
}

impl Facts {
    pub fn from_contract(contract: &Contract) -> Self {
        let mut facts = Self::default();
        match contract {
            Contract::Any => (),
            Contract::Constant => {
                facts.known = true;
                facts.changes = Some(BTreeSet::new());
                facts.held = Held::Only(BTreeSet::new());
            }
            Contract::Fixed => facts.changes = Some(BTreeSet::new()),
            _ => {
                facts.changes = contract.change_bound().map(Events::as_set);
                facts
                    .current
                    .extend(contract.fresh_inputs().iter().cloned());
            }
        }
        facts
    }

    /// A direct input whose activation contract requires a new observation.
    pub fn sample(event: Event) -> Self {
        Self {
            known: false,
            changes: Some([event.clone()].into()),
            current: [event].into(),
            held: Held::Only(BTreeSet::new()),
        }
    }

    pub fn may_have_history(&self, event: &Event) -> bool {
        self.held.contains(event)
    }

    pub fn clear_current(&mut self) {
        self.current.clear();
    }

    pub fn satisfies(&self, requirement: &Contract) -> bool {
        match requirement {
            Contract::Any => true,
            Contract::Constant => self.known,
            Contract::Fixed => self.changes.as_ref().is_some_and(BTreeSet::is_empty),
            _ => {
                requirement.change_bound().is_none_or(|events| {
                    self.changes
                        .as_ref()
                        .is_some_and(|actual| actual.is_subset(&events.as_set()))
                }) && requirement
                    .fresh_inputs()
                    .iter()
                    .all(|event| self.current.contains(event))
            }
        }
    }

    /// A diagnostic can name only producers guaranteed on every path.
    pub fn current_origins(&self) -> impl Iterator<Item = &Event> {
        self.current.iter()
    }

    pub fn stability(&self) -> Contract {
        match &self.changes {
            None => Contract::Any,
            Some(_) if self.known => Contract::Constant,
            Some(events) if events.is_empty() => Contract::Fixed,
            Some(events) => Contract::On(Events(events.iter().cloned().collect())),
        }
    }

    /// Selection changes the result, without supplying sample data.
    pub fn select(&mut self, selector: &Self) {
        self.known &= selector.known;
        match (&mut self.changes, &selector.changes) {
            (Some(a), Some(b)) => a.extend(b.iter().cloned()),
            _ => self.changes = None,
        }
    }

    pub fn combine(&mut self, other: &Self) {
        self.select(other);
        self.current.extend(other.current.iter().cloned());
        self.held = self.held.union(&other.held);
    }

    pub fn join(&mut self, alternative: &Self) {
        self.select(alternative);
        self.current.retain(|e| alternative.current.contains(e));
        self.held = self.held.union(&alternative.held);
    }

    /// Crossing a retained store overwrites the change bound with all
    /// committing triggers. A sample from an earlier attempt is now held.
    pub fn retain(&mut self, writers: Option<BTreeSet<Event>>) {
        self.known = false;
        self.changes = writers;
        self.held = self
            .held
            .union(&Held::Only(std::mem::take(&mut self.current)));
    }
}
