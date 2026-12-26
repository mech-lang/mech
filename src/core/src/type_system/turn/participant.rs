//! Isolated provider participation for destructive reads and transfers.

use super::{ActionId, Host, Operation, Turn};
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Commit,
    Cancel,
}

/// A host may implement this only for isolated preparations. A successful
/// prepare promises readiness for either decision even after grant revocation.
/// Finish must be idempotent per action ID. Cancel must also tolerate a failed
/// or interrupted prepare. Immediate irreversible operations cannot use this API.
pub trait Participant<V> {
    fn prepare(&mut self, id: ActionId, resource: &str, path: &str) -> Result<V, String>;
    fn finish(&mut self, id: ActionId, decision: Decision) -> Result<(), String>;
}

pub(super) struct Prepared<V> {
    id: ActionId,
    pub decision: Decision,
    participant: Box<dyn Participant<V>>,
}

impl<V> Turn<'_, V> {
    pub fn consume(
        &mut self,
        name: &str,
        path: &str,
        schema: &str,
        participant: impl Participant<V> + 'static,
    ) -> Result<V, String> {
        self.attempt(|turn| {
            let resource = turn.access(name, Operation::Consume, path, schema, false)?;
            let id = ActionId::fresh()?;
            turn.prepared.push_back(Prepared {
                id,
                decision: Decision::Cancel,
                participant: Box::new(participant),
            });
            let entry = turn.prepared.back_mut().expect("just inserted");
            catch_unwind(AssertUnwindSafe(|| {
                entry.participant.prepare(id, &resource, path)
            }))
            .map_err(|_| "provider panicked during preparation")?
        })
    }
}

impl<V> Drop for Turn<'_, V> {
    fn drop(&mut self) {
        if !self.prepared.is_empty() {
            // A successful commit already moved all obligations to the host.
            // Otherwise unwind isolated changes in reverse preparation order.
            self.prepared.make_contiguous().reverse();
            self.host.recovery = std::mem::take(&mut self.prepared);
            let _ = self.host.recover();
        }
        if self.owns_outbox {
            // An abort returns only the empty allocation. The host's byte
            // accounting and previously committed state were never changed.
            self.intents.clear();
            self.host.pending = std::mem::take(&mut self.intents);
        }
    }
}

impl<V> Host<V> {
    pub fn outstanding(&self) -> impl Iterator<Item = (ActionId, Decision)> + '_ {
        self.recovery.iter().map(|p| (p.id, p.decision))
    }

    /// Retry only unfinished work under the original decision. A failure
    /// retains the obligation and blocks new turns and dependent dispatch.
    pub fn recover(&mut self) -> Result<(), String> {
        while let Some(entry) = self.recovery.front_mut() {
            catch_unwind(AssertUnwindSafe(|| {
                entry.participant.finish(entry.id, entry.decision)
            }))
            .map_err(|_| "provider panicked during recovery")??;
            self.recovery.pop_front();
        }
        Ok(())
    }
}
