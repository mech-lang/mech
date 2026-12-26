//! Draft 16 turn boundary for compiled sources. The evaluator supplies frozen,
//! schema-checked values and a private successor state. An exclusive host
//! borrow hides staged changes. A separate grant handle permits revocation
//! during evaluation. Decisions and delivery status are kept in memory for
//! the life of the host. Action identities are unique within this process.

mod authority;
mod evidence;
pub mod history;
mod participant;

pub use authority::{Capability, Grants, Operation, is_valid_scope, path_covers};
pub use evidence::Evidence;
pub use participant::{Decision, Participant};

use authority::{Access, View, validate_path};
use participant::Prepared;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct ActionId(u64);

impl ActionId {
    pub fn get(self) -> u64 {
        self.0
    }

    fn fresh() -> Result<Self, String> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        NEXT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map(Self)
            .map_err(|_| "exhausted action identities".into())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Delivery {
    Delivered,
    Denied,
    /// The provider has confirmed no delivery. Retry with a fresh grant is safe.
    Failed,
    /// Delivery may have occurred. Hold this action and its successors.
    Uncertain,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Write {
    Send,
    Assign,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Intent<V> {
    pub id: ActionId,
    pub resource: String,
    pub path: String,
    pub schema: String,
    pub kind: Write,
    pub payload: V,
    pub delivery: Option<Delivery>,
    reserved_bytes: usize,
}

struct QueueBudget<V> {
    max_actions: usize,
    max_bytes: usize,
    bytes: fn(&V) -> usize,
    pending_bytes: usize,
}

impl<V> QueueBudget<V> {
    fn charge(&self, total: &mut usize, payload: &V) -> Result<usize, String> {
        let size = (self.bytes)(payload);
        *total = total
            .checked_add(size)
            .filter(|sum| *sum <= self.max_bytes)
            .ok_or("pending payload byte budget exceeded")?;
        Ok(size)
    }
}

/// Trusted provider contract for retry after an indeterminate outcome.
/// Reusing an action ID must never apply the same mutation twice.
pub trait DeduplicatingProvider<V> {
    fn deliver_once(&mut self, intent: &Intent<V>) -> Delivery;
}

type Samples<V> = BTreeMap<(String, String), (String, V)>;

/// Physical work on the two intent queues during one turn, including any
/// prefix staged before an abort. Payload and participant storage is separate.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StagingStats {
    /// Requested slots successfully made available, including reused space.
    pub reserved_slots: usize,
    /// Actual capacity increases of the staging or delivery queue.
    pub capacity_growths: usize,
    /// Intents moved between backing allocations at publication.
    pub commit_moves: usize,
    /// Logical sends and assignments staged before coalescing or delivery.
    pub staged_actions: usize,
}

/// Provider and grant installation belong to the host, never to the program.
/// Values must be immutable snapshots, including through any shared storage.
pub struct Host<V> {
    views: BTreeMap<String, View>,
    grants: Grants,
    inputs: Samples<V>,
    pending: VecDeque<Intent<V>>,
    staging: StagingStats,
    budget: Option<QueueBudget<V>>,
    recovery: VecDeque<Prepared<V>>,
}

impl<V> Default for Host<V> {
    fn default() -> Self {
        Self {
            views: BTreeMap::new(),
            grants: Grants::default(),
            inputs: BTreeMap::new(),
            pending: VecDeque::new(),
            staging: StagingStats::default(),
            budget: None,
            recovery: VecDeque::new(),
        }
    }
}

impl<V> Host<V> {
    /// Limit outstanding actions and their frozen payloads independently. The
    /// host supplies the payload encoding's byte count. Repricing an existing
    /// queue is atomic, including when the proposed limits are too small.
    pub fn set_budget(
        &mut self,
        max_actions: usize,
        max_bytes: usize,
        bytes: fn(&V) -> usize,
    ) -> Result<(), String> {
        if self.pending.len() > max_actions {
            return Err("pending action budget exceeded".into());
        }
        let mut budget = QueueBudget {
            max_actions,
            max_bytes,
            bytes,
            pending_bytes: 0,
        };
        let mut total = 0;
        let mut charges = Vec::new();
        charges
            .try_reserve_exact(self.pending.len())
            .map_err(|_| "cannot reserve payload charges")?;
        for intent in &self.pending {
            charges.push(budget.charge(&mut total, &intent.payload)?);
        }
        for (intent, charge) in self.pending.iter_mut().zip(charges) {
            intent.reserved_bytes = charge;
        }
        budget.pending_bytes = total;
        self.budget = Some(budget);
        Ok(())
    }

    pub fn pending_bytes(&self) -> Option<usize> {
        self.budget.as_ref().map(|b| b.pending_bytes)
    }

    fn delivered(&mut self) {
        let intent = self.pending.pop_front().expect("confirmed queue front");
        if let Some(budget) = &mut self.budget {
            budget.pending_bytes -= intent.reserved_bytes;
        }
    }

    /// Register a trusted provider view. Overlapping names for one canonical
    /// resource cannot supply different schemas for the same operation.
    pub fn bind(
        &mut self,
        name: &str,
        resource: &str,
        capabilities: Vec<Capability>,
    ) -> Result<(), String> {
        if name.is_empty() || resource.is_empty() || self.views.contains_key(name) {
            return Err(format!("invalid or duplicate context binding `{name}`"));
        }
        for (i, cap) in capabilities.iter().enumerate() {
            cap.validate()?;
            let aliases = self
                .views
                .values()
                .filter(|v| v.resource == resource)
                .flat_map(|v| &v.capabilities);
            if capabilities[..i]
                .iter()
                .chain(aliases)
                .any(|other| cap.conflicts(other))
            {
                return Err(format!(
                    "incompatible schemas on {resource} at {}",
                    cap.path
                ));
            }
        }
        self.views.insert(
            name.into(),
            View {
                resource: resource.into(),
                capabilities,
            },
        );
        Ok(())
    }

    /// Source-level aliases can only inherit or narrow a previously linked view.
    pub fn narrow(
        &mut self,
        name: &str,
        parent: &str,
        mut capabilities: Vec<Capability>,
    ) -> Result<(), String> {
        let view = self.view(parent)?;
        if capabilities.is_empty() {
            capabilities.clone_from(&view.capabilities);
        }
        for cap in &capabilities {
            view.check(cap.operation, &cap.path, &cap.schema)?;
        }
        let resource = view.resource.clone();
        self.bind(name, &resource, capabilities)
    }

    fn view(&self, name: &str) -> Result<&View, String> {
        self.views
            .get(name)
            .ok_or_else(|| format!("unknown context `{name}`"))
    }

    pub fn grants(&self) -> Grants {
        self.grants.clone()
    }

    pub fn grant(
        &self,
        resource: &str,
        op: Operation,
        path: &str,
        max_uses: Option<u64>,
    ) -> Result<(), String> {
        self.grants.grant(resource, op, path, max_uses)
    }

    pub fn revoke(&self, resource: &str, op: Operation, path: &str) -> Result<(), String> {
        self.grants.revoke(resource, op, path)
    }

    /// Install a non-consuming input for subsequent turns. This grants no access.
    pub fn input(
        &mut self,
        resource: &str,
        path: &str,
        schema: &str,
        value: V,
    ) -> Result<(), String> {
        validate_path(path, false)?;
        if !self
            .views
            .values()
            .any(|v| v.resource == resource && v.check(Operation::Read, path, schema).is_ok())
        {
            return Err(format!("undeclared input {resource} at {path}<{schema}>"));
        }
        self.inputs
            .insert((resource.into(), path.into()), (schema.into(), value));
        Ok(())
    }

    /// Last turn, whether committed or aborted. Dispatch does not reset it.
    pub fn staging_stats(&self) -> StagingStats {
        self.staging
    }

    pub fn begin(&mut self) -> Turn<'_, V> {
        self.staging = StagingStats::default();
        let failure = (!self.recovery.is_empty()).then(|| "pending participant recovery".into());
        Turn {
            next_bytes: self.pending_bytes().unwrap_or(0),
            host: self,
            requirements: BTreeSet::new(),
            samples: BTreeMap::new(),
            intents: VecDeque::new(),
            owns_outbox: false,
            prepared: VecDeque::new(),
            failure,
        }
    }

    pub fn pending(&self) -> &VecDeque<Intent<V>> {
        &self.pending
    }

    /// Attempt the first intent only. Failed and denied sends may be retried
    /// in order. The provider must resolve any uncertainty before a retry.
    pub fn dispatch(
        &mut self,
        send: impl FnOnce(&Intent<V>) -> Delivery,
    ) -> Result<Option<Delivery>, String> {
        self.dispatch_front(false, send)
    }

    pub fn dispatch_deduplicated(
        &mut self,
        provider: &mut impl DeduplicatingProvider<V>,
    ) -> Result<Option<Delivery>, String> {
        self.dispatch_front(true, |intent| provider.deliver_once(intent))
    }

    fn dispatch_front(
        &mut self,
        deduplicated: bool,
        send: impl FnOnce(&Intent<V>) -> Delivery,
    ) -> Result<Option<Delivery>, String> {
        if !self.recovery.is_empty() {
            return Err("pending participant recovery".into());
        }
        let Some(intent) = self.pending.front_mut() else {
            return Ok(None);
        };
        let uncertain = intent.delivery == Some(Delivery::Uncertain);
        if uncertain && !deduplicated {
            return Err("resolve uncertain delivery before retry".into());
        }
        let access = Access::new(&intent.resource, Operation::Write, &intent.path);
        if let Err(err) = self.grants.policy()?.authorize(&access) {
            if !uncertain {
                intent.delivery = Some(Delivery::Denied);
            }
            return Err(err);
        }
        // A panic in provider code must not make retry appear safe.
        intent.delivery = Some(Delivery::Uncertain);
        let status = send(intent);
        if status == Delivery::Delivered {
            self.delivered();
        } else if !uncertain || status != Delivery::Denied {
            intent.delivery = Some(status);
        }
        Ok(Some(status))
    }

    /// Trusted confirmation for the exact interrupted action. An undelivered
    /// action retains its identity, payload and position in the queue.
    pub fn confirm(&mut self, id: ActionId, delivered: bool) -> Result<(), String> {
        let Some(intent) = self
            .pending
            .front_mut()
            .filter(|x| x.id == id && x.delivery == Some(Delivery::Uncertain))
        else {
            return Err("no matching uncertain action".into());
        };
        if delivered {
            self.delivered();
        } else {
            intent.delivery = Some(Delivery::Failed);
        }
        Ok(())
    }
}

#[must_use = "dropping a turn aborts it"]
pub struct Turn<'a, V> {
    host: &'a mut Host<V>,
    requirements: BTreeSet<Access>,
    samples: Samples<V>,
    intents: VecDeque<Intent<V>>,
    owns_outbox: bool,
    next_bytes: usize,
    prepared: VecDeque<Prepared<V>>,
    failure: Option<String>,
}

impl<V> Turn<'_, V> {
    /// A finite write bound can size the private staging queue. Borrow only
    /// a drained outbox's allocation, never committed intents. If this turn
    /// is dropped or even forgotten, no staged prefix can become visible.
    /// This hint neither reserves payload bytes nor authorizes any operation.
    pub fn reserve_writes(&mut self, upper: u64) {
        const MAX_SLOTS: u64 = 1024;
        if !(1..=MAX_SLOTS).contains(&upper)
            || self.failure.is_some()
            || self.owns_outbox
            || !self.intents.is_empty()
            || !self.host.pending.is_empty()
        {
            return;
        }
        let slots = upper as usize;
        if self
            .host
            .budget
            .as_ref()
            .is_some_and(|b| slots > b.max_actions)
        {
            return;
        }
        let queue = &mut self.host.pending;
        let capacity = queue.capacity();
        if queue.try_reserve_exact(slots).is_err() {
            return;
        }
        self.host.staging.capacity_growths += usize::from(queue.capacity() > capacity);
        self.host.staging.reserved_slots = slots;
        self.intents = std::mem::take(queue);
        self.owns_outbox = true;
    }

    pub fn staging_stats(&self) -> StagingStats {
        self.host.staging_stats()
    }

    // Poison a failed turn even if an embedding ignores the result.
    fn attempt<T>(
        &mut self,
        action: impl FnOnce(&mut Self) -> Result<T, String>,
    ) -> Result<T, String> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        let result = action(self);
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }

    /// Check the provider contract even for zero-write slots. This operation
    /// alone neither exercises authority nor requires a live grant.
    pub fn check_view(
        &mut self,
        name: &str,
        op: Operation,
        path: &str,
        schema: &str,
    ) -> Result<(), String> {
        self.attempt(|turn| {
            validate_path(path, true)?;
            turn.host.view(name)?.check(op, path, schema)
        })
    }

    fn access(
        &mut self,
        name: &str,
        op: Operation,
        path: &str,
        schema: &str,
        pattern: bool,
    ) -> Result<String, String> {
        validate_path(path, pattern)?;
        let view = self.host.view(name)?;
        view.check(op, path, schema)?;
        let access = Access::new(&view.resource, op, path);
        self.host.grants.policy()?.authorize(&access)?;
        self.requirements.insert(access);
        Ok(view.resource.clone())
    }

    /// Preflight every possible access of an open callback. Actual accesses
    /// revalidate both the view and live grants independently.
    pub fn require(
        &mut self,
        name: &str,
        op: Operation,
        path: &str,
        schema: &str,
    ) -> Result<(), String> {
        self.attempt(|turn| turn.access(name, op, path, schema, true).map(drop))
    }

    fn stage(
        &mut self,
        name: &str,
        path: &str,
        schema: &str,
        payload: V,
        kind: Write,
    ) -> Result<(), String> {
        let resource = self.access(name, Operation::Write, path, schema, false)?;
        let reserved_bytes = if let Some(budget) = &self.host.budget {
            let queued = self.host.pending.len().checked_add(self.intents.len());
            if queued.is_none_or(|count| count >= budget.max_actions) {
                return Err("pending action budget exceeded".into());
            }
            budget.charge(&mut self.next_bytes, &payload)?
        } else {
            0
        };
        // Underestimation is safe: ordinary queue growth and every budget
        // check still apply after the last preallocated slot.
        let capacity = self.intents.capacity();
        self.intents.push_back(Intent {
            id: ActionId::fresh()?,
            resource,
            path: path.into(),
            schema: schema.into(),
            kind,
            payload,
            delivery: None,
            reserved_bytes,
        });
        self.host.staging.capacity_growths += usize::from(self.intents.capacity() > capacity);
        self.host.staging.staged_actions = self.intents.len();
        Ok(())
    }

    pub fn send(&mut self, name: &str, path: &str, schema: &str, payload: V) -> Result<(), String> {
        self.attempt(|turn| turn.stage(name, path, schema, payload, Write::Send))
    }

    /// Validate grants and reserve all queue entries before replacing committed
    /// state. Participant completion is post-acceptance recovery work. Its
    /// failure must never signal that replaying the turn would be safe.
    pub fn commit<S>(mut self, state: &mut S, successor: S) -> Result<(), String> {
        if let Some(error) = self.failure.take() {
            return Err(error);
        }
        if !self.owns_outbox {
            let capacity = self.host.pending.capacity();
            self.host
                .pending
                .try_reserve(self.intents.len())
                .map_err(|_| "cannot reserve delivery queue")?;
            self.host.staging.capacity_growths +=
                usize::from(self.host.pending.capacity() > capacity);
        }
        let policy = self.host.grants.policy()?;
        for requirement in &self.requirements {
            policy.authorize(requirement)?;
        }
        for participant in &mut self.prepared {
            participant.decision = Decision::Commit;
        }
        self.host.recovery = std::mem::take(&mut self.prepared);
        if let Some(budget) = &mut self.host.budget {
            budget.pending_bytes = self.next_bytes;
        }
        if self.owns_outbox {
            self.host.pending = std::mem::take(&mut self.intents);
            self.owns_outbox = false;
        } else {
            self.host.staging.commit_moves = self.intents.len();
            self.host.pending.append(&mut self.intents);
        }
        let previous = std::mem::replace(state, successor);
        drop(policy);
        drop(previous);
        let _ = self.host.recover();
        Ok(())
    }
}

impl<V: Clone> Turn<'_, V> {
    /// A staged assignment shadows the sample for all aliases. A send never does.
    pub fn assign(
        &mut self,
        name: &str,
        path: &str,
        schema: &str,
        payload: V,
    ) -> Result<(), String> {
        self.attempt(|turn| {
            let resource = turn.host.view(name)?.resource.clone();
            turn.stage(name, path, schema, payload.clone(), Write::Assign)?;
            turn.samples
                .insert((resource, path.into()), (schema.into(), payload));
            Ok(())
        })
    }

    pub fn read(&mut self, name: &str, path: &str, schema: &str) -> Result<V, String> {
        self.sample(name, path, schema, |host, key| {
            host.inputs
                .get(key)
                .map(|(_, v)| v.clone())
                .ok_or_else(|| format!("missing input {} at {}", key.0, key.1))
        })
    }

    pub fn read_with(
        &mut self,
        name: &str,
        path: &str,
        schema: &str,
        fetch: impl FnOnce() -> Result<V, String>,
    ) -> Result<V, String> {
        self.sample(name, path, schema, |_, _| fetch())
    }

    fn sample(
        &mut self,
        name: &str,
        path: &str,
        schema: &str,
        fetch: impl FnOnce(&Host<V>, &(String, String)) -> Result<V, String>,
    ) -> Result<V, String> {
        self.attempt(|turn| {
            let resource = turn.access(name, Operation::Read, path, schema, false)?;
            let key = (resource, path.into());
            if let Some((kind, value)) = turn.samples.get(&key) {
                if kind != schema {
                    return Err(format!("incompatible assignment at {path}"));
                }
                return Ok(value.clone());
            }
            let value = fetch(turn.host, &key)?;
            turn.samples.insert(key, (schema.into(), value.clone()));
            Ok(value)
        })
    }
}

#[cfg(test)]
mod tests;
