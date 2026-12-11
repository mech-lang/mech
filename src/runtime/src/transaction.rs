//! Runtime transaction state.
//!
//! `TransactionRecord` is the durable store record.
//! `RuntimeTransaction` is the staged-store component used while runtime work
//! is executing. It stages object, task, actor, message, and event changes.
//!
//! The runtime-private `ActiveRuntimeTransaction` coordinates that store
//! staging with the context baseline, retained-program checkpoints, live
//! runtime state, and explicit or implicit transaction mode. Program and live
//! checkpoints intentionally do not belong to this store-facing type.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use std::collections::HashMap;

use mech_core::{MResult, MechError, MechErrorKind};

use crate::id::{ActorId, EventId, MessageId, ObjectId, TaskId, TransactionId};

use crate::event::RuntimeEvent;
use crate::store::{ActorRecord, MessageRecord, ObjectRecord, TaskRecord, TransactionRecord};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionStatus {
    Open,
    Committed,
    Aborted { reason: String },
}

impl TransactionStatus {
    pub fn is_open(&self) -> bool {
        matches!(self, Self::Open)
    }

    pub fn is_committed(&self) -> bool {
        matches!(self, Self::Committed)
    }

    pub fn is_aborted(&self) -> bool {
        matches!(self, Self::Aborted { .. })
    }
}

#[derive(Clone, Debug)]
pub struct RuntimeTransaction {
    pub id: TransactionId,
    pub subject: String,
    pub read_set: Vec<ObjectId>,
    pub write_set: Vec<ObjectId>,
    pub events: Vec<EventId>,
    pub staged_puts: HashMap<ObjectId, ObjectRecord>,
    pub staged_updates: HashMap<ObjectId, ObjectRecord>,
    pub status: TransactionStatus,
    pub staged_task_updates: HashMap<TaskId, TaskRecord>,
    pub staged_actor_updates: HashMap<ActorId, ActorRecord>,
    pub staged_message_enqueues: HashMap<ActorId, Vec<MessageRecord>>,
    pub staged_message_acks: HashMap<ActorId, Vec<MessageId>>,
    pub staged_events: Vec<RuntimeEvent>,
    pub message_acks: Vec<MessageId>,
    pub message_sends: Vec<MessageId>,
    pub task_updates: Vec<TaskId>,
    pub actor_updates: Vec<ActorId>,
}

impl RuntimeTransaction {
    pub fn new(id: TransactionId, subject: impl Into<String>) -> Self {
        Self {
            id,
            subject: subject.into(),
            read_set: Vec::new(),
            write_set: Vec::new(),
            events: Vec::new(),
            staged_puts: HashMap::new(),
            staged_updates: HashMap::new(),
            status: TransactionStatus::Open,
            staged_task_updates: HashMap::new(),
            staged_actor_updates: HashMap::new(),
            staged_message_enqueues: HashMap::new(),
            staged_message_acks: HashMap::new(),
            staged_events: Vec::new(),
            message_acks: Vec::new(),
            message_sends: Vec::new(),
            task_updates: Vec::new(),
            actor_updates: Vec::new(),
        }
    }

    #[cfg(any(test, feature = "runtime_bench_probes"))]
    pub(crate) fn staged_item_count_for_cost_probe(&self) -> usize {
        self.read_set.len()
            + self.write_set.len()
            + self.events.len()
            + self.staged_puts.len()
            + self.staged_updates.len()
            + self.staged_task_updates.len()
            + self.staged_actor_updates.len()
            + self.staged_message_enqueues.len()
            + self
                .staged_message_enqueues
                .values()
                .map(Vec::len)
                .sum::<usize>()
            + self.staged_message_acks.len()
            + self
                .staged_message_acks
                .values()
                .map(Vec::len)
                .sum::<usize>()
            + self.staged_events.len()
            + self.message_acks.len()
            + self.message_sends.len()
            + self.task_updates.len()
            + self.actor_updates.len()
    }

    pub fn record_message_ack(&mut self, message: MessageId) -> MResult<()> {
        self.ensure_open()?;

        if message.is_zero() {
            return invalid_runtime_transaction("message", "must not be zero");
        }

        self.message_acks.push(message);

        Ok(())
    }

    pub fn record_message_send(&mut self, message: MessageId) -> MResult<()> {
        self.ensure_open()?;

        if message.is_zero() {
            return invalid_runtime_transaction("message", "must not be zero");
        }

        if !self.message_sends.contains(&message) {
            self.message_sends.push(message);
        }

        Ok(())
    }

    pub fn record_task_update(&mut self, task: TaskId) -> MResult<()> {
        self.ensure_open()?;

        if task.is_zero() {
            return invalid_runtime_transaction("task", "must not be zero");
        }

        if !self.task_updates.contains(&task) {
            self.task_updates.push(task);
        }

        Ok(())
    }

    pub fn record_actor_update(&mut self, actor: ActorId) -> MResult<()> {
        self.ensure_open()?;

        if actor.is_zero() {
            return invalid_runtime_transaction("actor", "must not be zero");
        }

        if !self.actor_updates.contains(&actor) {
            self.actor_updates.push(actor);
        }

        Ok(())
    }

    pub fn validate(&self) -> MResult<()> {
        if self.id.is_zero() {
            return Err(MechError::new(
                InvalidRuntimeTransactionError {
                    field: "id",
                    reason: "must not be zero",
                },
                None,
            ));
        }

        if self.subject.trim().is_empty() {
            return Err(MechError::new(
                InvalidRuntimeTransactionError {
                    field: "subject",
                    reason: "must not be empty",
                },
                None,
            ));
        }

        Ok(())
    }

    pub fn ensure_open(&self) -> MResult<()> {
        if !self.status.is_open() {
            return Err(MechError::new(
                InvalidRuntimeTransactionStateError {
                    message: "transaction is not open".to_string(),
                },
                None,
            ));
        }

        Ok(())
    }

    pub fn record_read(&mut self, object: ObjectId) -> MResult<()> {
        self.ensure_open()?;

        if object.is_zero() {
            return invalid_runtime_transaction("object", "must not be zero");
        }

        if !self.read_set.contains(&object) {
            self.read_set.push(object);
        }

        Ok(())
    }

    pub fn record_write(&mut self, object: ObjectId) -> MResult<()> {
        self.ensure_open()?;

        if object.is_zero() {
            return invalid_runtime_transaction("object", "must not be zero");
        }

        if !self.write_set.contains(&object) {
            self.write_set.push(object);
        }

        Ok(())
    }

    pub fn record_event(&mut self, event: EventId) -> MResult<()> {
        self.ensure_open()?;

        if event.is_zero() {
            return invalid_runtime_transaction("event", "must not be zero");
        }

        if !self.events.contains(&event) {
            self.events.push(event);
        }

        Ok(())
    }

    pub fn stage_event(&mut self, event: RuntimeEvent) -> MResult<EventId> {
        self.ensure_open()?;
        event.validate()?;

        let id = event.id;

        if self.staged_events.iter().any(|staged| staged.id == id) {
            return invalid_runtime_transaction("event", "duplicate staged event id");
        }

        self.record_event(id)?;
        self.staged_events.push(event);

        Ok(id)
    }

    pub fn staged_events(&self) -> impl Iterator<Item = &RuntimeEvent> {
        self.staged_events.iter()
    }

    pub fn staged_event_ids(&self) -> Vec<EventId> {
        self.staged_events.iter().map(|event| event.id).collect()
    }

    pub fn stage_put_object(&mut self, object: ObjectRecord) -> MResult<ObjectId> {
        self.ensure_open()?;

        let id = object.id;

        if id.is_zero() {
            return invalid_runtime_transaction("object.id", "must not be zero");
        }

        self.record_write(id)?;
        self.staged_puts.insert(id, object);

        Ok(id)
    }

    pub fn stage_update_object(&mut self, object: ObjectRecord) -> MResult<ObjectId> {
        self.ensure_open()?;

        let id = object.id;

        if id.is_zero() {
            return invalid_runtime_transaction("object.id", "must not be zero");
        }

        self.record_write(id)?;

        if self.staged_puts.contains_key(&id) {
            self.staged_puts.insert(id, object);
        } else {
            self.staged_updates.insert(id, object);
        }

        Ok(id)
    }

    pub fn get_staged_object(&self, id: ObjectId) -> Option<ObjectRecord> {
        self.staged_updates
            .get(&id)
            .cloned()
            .or_else(|| self.staged_puts.get(&id).cloned())
    }

    pub fn has_staged_writes(&self) -> bool {
        !self.staged_puts.is_empty() || !self.staged_updates.is_empty()
    }

    pub fn staged_puts(&self) -> impl Iterator<Item = &ObjectRecord> {
        self.staged_puts.values()
    }

    pub fn staged_updates(&self) -> impl Iterator<Item = &ObjectRecord> {
        self.staged_updates.values()
    }

    pub fn merge_read_set(&mut self, reads: &[ObjectId]) -> MResult<()> {
        for object in reads {
            self.record_read(*object)?;
        }

        Ok(())
    }

    pub fn merge_write_set(&mut self, writes: &[ObjectId]) -> MResult<()> {
        for object in writes {
            self.record_write(*object)?;
        }

        Ok(())
    }

    pub fn merge_events(&mut self, events: &[EventId]) -> MResult<()> {
        for event in events {
            self.record_event(*event)?;
        }

        Ok(())
    }

    pub fn into_record(mut self) -> MResult<TransactionRecord> {
        self.validate()?;
        self.ensure_open()?;

        self.status = TransactionStatus::Committed;

        Ok(TransactionRecord::new(self.id, self.subject)
            .with_read_set(self.read_set)
            .with_write_set(self.write_set)
            .with_message_acks(self.message_acks)
            .with_message_sends(self.message_sends)
            .with_task_updates(self.task_updates)
            .with_actor_updates(self.actor_updates)
            .with_events(self.events))
    }

    // Retain the live transaction for a possible store failure. Only the
    // record's metadata needs a snapshot; staged payloads are copied by the
    // store commit separately.
    pub(crate) fn record_for_commit(&self, event: EventId) -> MResult<TransactionRecord> {
        self.ensure_open()?;
        if event.is_zero() {
            return invalid_runtime_transaction("event", "must not be zero");
        }
        self.validate()?;

        let append_event = !self.events.contains(&event);
        let mut events = Vec::with_capacity(self.events.len() + usize::from(append_event));
        events.extend_from_slice(&self.events);
        if append_event {
            events.push(event);
        }
        Ok(TransactionRecord {
            id: self.id,
            subject: self.subject.clone(),
            read_set: self.read_set.clone(),
            write_set: self.write_set.clone(),
            message_acks: self.message_acks.clone(),
            message_sends: self.message_sends.clone(),
            task_updates: self.task_updates.clone(),
            actor_updates: self.actor_updates.clone(),
            events,
            effects: Vec::new(),
        })
    }

    pub fn abort(mut self, reason: impl Into<String>) -> MResult<Self> {
        self.validate()?;
        self.ensure_open()?;

        self.staged_puts.clear();
        self.staged_updates.clear();

        self.status = TransactionStatus::Aborted {
            reason: reason.into(),
        };
        self.staged_task_updates.clear();
        self.staged_actor_updates.clear();
        self.staged_message_enqueues.clear();
        self.staged_message_acks.clear();
        self.staged_events.clear();
        Ok(self)
    }

    pub fn stage_task_update(&mut self, task: TaskRecord) -> MResult<TaskId> {
        self.ensure_open()?;

        let id = task.id;

        if id.is_zero() {
            return invalid_runtime_transaction("task.id", "must not be zero");
        }

        self.record_task_update(id)?;
        self.staged_task_updates.insert(id, task);

        Ok(id)
    }

    pub fn get_staged_task(&self, id: TaskId) -> Option<TaskRecord> {
        self.staged_task_updates.get(&id).cloned()
    }

    pub fn stage_actor_update(&mut self, actor: ActorRecord) -> MResult<ActorId> {
        self.ensure_open()?;

        let id = actor.id;

        if id.is_zero() {
            return invalid_runtime_transaction("actor.id", "must not be zero");
        }

        self.record_actor_update(id)?;
        self.staged_actor_updates.insert(id, actor);

        Ok(id)
    }

    pub fn get_staged_actor(&self, id: ActorId) -> Option<ActorRecord> {
        self.staged_actor_updates.get(&id).cloned()
    }

    pub fn stage_message_enqueue(
        &mut self,
        actor: ActorId,
        message: MessageRecord,
    ) -> MResult<MessageId> {
        self.ensure_open()?;

        if actor.is_zero() {
            return invalid_runtime_transaction("actor", "must not be zero");
        }

        if message.id.is_zero() {
            return invalid_runtime_transaction("message.id", "must not be zero");
        }

        let id = message.id;

        self.record_message_send(id)?;

        self.staged_message_enqueues
            .entry(actor)
            .or_default()
            .push(message);

        Ok(id)
    }

    pub fn stage_message_ack(&mut self, actor: ActorId, message: MessageId) -> MResult<()> {
        self.ensure_open()?;

        if actor.is_zero() {
            return invalid_runtime_transaction("actor", "must not be zero");
        }

        if message.is_zero() {
            return invalid_runtime_transaction("message", "must not be zero");
        }

        self.record_message_ack(message)?;

        self.staged_message_acks
            .entry(actor)
            .or_default()
            .push(message);

        Ok(())
    }

    pub fn staged_message_ack_occurrences(&self, actor: ActorId, message: MessageId) -> usize {
        self.staged_message_acks
            .get(&actor)
            .map(|messages| {
                messages
                    .iter()
                    .filter(|candidate| **candidate == message)
                    .count()
            })
            .unwrap_or(0)
    }

    pub fn staged_message_acks(&self) -> impl Iterator<Item = (&ActorId, &Vec<MessageId>)> {
        self.staged_message_acks.iter()
    }

    pub fn pop_staged_enqueued_message(&mut self, actor: ActorId) -> Option<MessageRecord> {
        let queue = self.staged_message_enqueues.get_mut(&actor)?;
        if queue.is_empty() {
            None
        } else {
            Some(queue.remove(0))
        }
    }

    pub fn peek_staged_enqueued_message(&self, actor: ActorId) -> Option<MessageRecord> {
        self.staged_message_enqueues
            .get(&actor)
            .and_then(|queue| queue.first())
            .cloned()
    }

    pub fn staged_task_updates(&self) -> impl Iterator<Item = &TaskRecord> {
        self.staged_task_updates.values()
    }

    pub fn staged_actor_updates(&self) -> impl Iterator<Item = &ActorRecord> {
        self.staged_actor_updates.values()
    }

    pub fn staged_message_enqueues(&self) -> impl Iterator<Item = (&ActorId, &Vec<MessageRecord>)> {
        self.staged_message_enqueues.iter()
    }

    pub fn staged_message_enqueue_count(&self, actor: ActorId) -> MResult<u64> {
        self.staged_message_enqueues
            .get(&actor)
            .map(|messages| staged_mailbox_count(messages.len()))
            .unwrap_or(Ok(0))
    }

    pub fn staged_message_ack_count(&self, actor: ActorId) -> MResult<u64> {
        self.staged_message_acks
            .get(&actor)
            .map(|messages| staged_mailbox_count(messages.len()))
            .unwrap_or(Ok(0))
    }
}

fn staged_mailbox_count(len: usize) -> MResult<u64> {
    u64::try_from(len).map_err(|_| {
        MechError::new(
            crate::context::ResourceBudgetExceededError {
                resource: "actor_mailbox",
                used: u64::MAX,
                requested: 1,
                max: None,
            },
            None,
        )
    })
}

#[derive(Debug, Clone)]
pub struct InvalidRuntimeTransactionError {
    pub field: &'static str,
    pub reason: &'static str,
}

impl MechErrorKind for InvalidRuntimeTransactionError {
    fn name(&self) -> &str {
        "InvalidRuntimeTransaction"
    }

    fn message(&self) -> String {
        format!(
            "Invalid runtime transaction field `{}`: {}",
            self.field, self.reason
        )
    }
}

fn invalid_runtime_transaction<T>(field: &'static str, reason: &'static str) -> MResult<T> {
    Err(MechError::new(
        InvalidRuntimeTransactionError { field, reason },
        None,
    ))
}

#[derive(Debug, Clone)]
pub struct InvalidRuntimeTransactionStateError {
    pub message: String,
}

impl MechErrorKind for InvalidRuntimeTransactionStateError {
    fn name(&self) -> &str {
        "InvalidRuntimeTransactionState"
    }

    fn message(&self) -> String {
        self.message.clone()
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeTransactionNotFoundError {
    pub transaction_id: TransactionId,
}

impl MechErrorKind for RuntimeTransactionNotFoundError {
    fn name(&self) -> &str {
        "RuntimeTransactionNotFound"
    }

    fn message(&self) -> String {
        format!("Runtime transaction not found: {}", self.transaction_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::RuntimeEventKind;

    #[test]
    fn transaction_records_read_write_and_event_sets() {
        let mut tx = RuntimeTransaction::new(TransactionId(1), "task:1");

        tx.record_read(ObjectId(1)).unwrap();
        tx.record_read(ObjectId(1)).unwrap();
        tx.record_write(ObjectId(2)).unwrap();
        tx.record_event(EventId(3)).unwrap();

        assert_eq!(tx.read_set, vec![ObjectId(1)]);
        assert_eq!(tx.write_set, vec![ObjectId(2)]);
        assert_eq!(tx.events, vec![EventId(3)]);
    }

    #[test]
    fn stage_event_records_full_event_and_id() {
        let mut tx = RuntimeTransaction::new(TransactionId(1), "task:1");
        let event = RuntimeEvent::new(
            EventId(3),
            0,
            RuntimeEventKind::ObjectCreated {
                object_id: ObjectId(7),
            },
        );

        assert_eq!(tx.stage_event(event.clone()).unwrap(), EventId(3));
        assert_eq!(tx.events, vec![EventId(3)]);
        assert_eq!(tx.staged_event_ids(), vec![EventId(3)]);
        assert_eq!(tx.staged_events().next(), Some(&event));
        assert!(tx.stage_event(event).is_err());
    }

    #[test]
    fn transaction_stages_object_puts() {
        let mut tx = RuntimeTransaction::new(TransactionId(1), "task:1");

        let object = ObjectRecord::text(ObjectId(7), "note", "hello");

        tx.stage_put_object(object).unwrap();

        assert_eq!(tx.write_set, vec![ObjectId(7)]);
        assert!(tx.get_staged_object(ObjectId(7)).is_some());
        assert!(tx.has_staged_writes());
    }

    #[test]
    fn staged_update_replaces_staged_put() {
        let mut tx = RuntimeTransaction::new(TransactionId(1), "task:1");

        tx.stage_put_object(ObjectRecord::text(ObjectId(7), "note", "hello"))
            .unwrap();

        tx.stage_update_object(ObjectRecord::text(ObjectId(7), "note", "updated"))
            .unwrap();

        assert_eq!(tx.staged_puts.len(), 1);
        assert_eq!(tx.staged_updates.len(), 0);

        let object = tx.get_staged_object(ObjectId(7)).unwrap();
        assert_eq!(object.data, b"updated");
    }

    #[test]
    fn transaction_commits_to_record() {
        let mut tx = RuntimeTransaction::new(TransactionId(1), "task:1");

        tx.record_read(ObjectId(1)).unwrap();
        tx.record_write(ObjectId(2)).unwrap();
        tx.record_event(EventId(3)).unwrap();

        let record = tx.into_record().unwrap();

        assert_eq!(record.id, TransactionId(1));
        assert_eq!(record.subject, "task:1");
        assert_eq!(record.read_set, vec![ObjectId(1)]);
        assert_eq!(record.write_set, vec![ObjectId(2)]);
        assert_eq!(record.events, vec![EventId(3)]);
    }

    #[test]
    fn abort_discards_staged_writes() {
        let mut tx = RuntimeTransaction::new(TransactionId(1), "task:1");

        tx.stage_put_object(ObjectRecord::text(ObjectId(7), "note", "hello"))
            .unwrap();

        let tx = tx.abort("boom").unwrap();

        assert!(tx.status.is_aborted());
        assert!(!tx.has_staged_writes());
    }

    #[test]
    fn abort_clears_staged_events() {
        let mut tx = RuntimeTransaction::new(TransactionId(1), "task:1");

        tx.stage_event(RuntimeEvent::new(
            EventId(3),
            0,
            RuntimeEventKind::ObjectCreated {
                object_id: ObjectId(7),
            },
        ))
        .unwrap();

        let tx = tx.abort("boom").unwrap();

        assert!(tx.status.is_aborted());
        assert!(tx.staged_events().next().is_none());
    }

    #[test]
    fn staged_mailbox_count_helpers_return_results() {
        let mut tx = RuntimeTransaction::new(TransactionId(1), "task:1");

        assert_eq!(tx.staged_message_enqueue_count(ActorId(1)).unwrap(), 0);
        assert_eq!(tx.staged_message_ack_count(ActorId(1)).unwrap(), 0);

        tx.stage_message_enqueue(
            ActorId(1),
            MessageRecord::new(MessageId(1), ActorId(1), "ping", Vec::new()),
        )
        .unwrap();
        tx.stage_message_ack(ActorId(1), MessageId(2)).unwrap();

        assert_eq!(tx.staged_message_enqueue_count(ActorId(1)).unwrap(), 1);
        assert_eq!(tx.staged_message_ack_count(ActorId(1)).unwrap(), 1);
    }

    #[test]
    fn runtime_cost_probe_savepoint_item_count_sums_staged_collections() {
        let mut tx = RuntimeTransaction::new(TransactionId(1), "task:1");
        tx.read_set.push(ObjectId(1));
        tx.write_set.push(ObjectId(2));
        tx.events.push(EventId(3));
        tx.staged_puts
            .insert(ObjectId(4), ObjectRecord::text(ObjectId(4), "put", "a"));
        tx.staged_updates
            .insert(ObjectId(5), ObjectRecord::text(ObjectId(5), "update", "b"));
        tx.staged_task_updates
            .insert(TaskId(6), TaskRecord::new(TaskId(6), "task:6"));
        tx.staged_actor_updates
            .insert(ActorId(7), ActorRecord::new(ActorId(7), "actor:7"));
        tx.staged_message_enqueues.insert(
            ActorId(7),
            vec![
                MessageRecord::new(MessageId(8), ActorId(7), "one", Vec::new()),
                MessageRecord::new(MessageId(9), ActorId(7), "two", Vec::new()),
            ],
        );
        tx.staged_message_acks
            .insert(ActorId(7), vec![MessageId(10), MessageId(11)]);
        tx.staged_events.push(RuntimeEvent::new(
            EventId(12),
            0,
            RuntimeEventKind::ObjectCreated {
                object_id: ObjectId(4),
            },
        ));
        tx.message_acks.push(MessageId(13));
        tx.message_sends.push(MessageId(14));
        tx.task_updates.push(TaskId(15));
        tx.actor_updates.push(ActorId(16));

        assert_eq!(tx.staged_item_count_for_cost_probe(), 18);
    }
}
