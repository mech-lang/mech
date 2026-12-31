//! A provider sharing a live policy with another thread must be able to
//! revoke before acceptance or after it, never during the decision.
use super::*;
use mech_runtime::{Capability, CapabilityDecision, CapabilityRequest};
use std::sync::{RwLock, TryLockError};

#[derive(Debug, Default)]
pub(super) struct Race {
    gate: Arc<RwLock<()>>,
    pub(super) armed: AtomicBool,
    pub(super) audit_authority: AtomicBool,
    blocked: AtomicBool,
}

impl Race {
    // Join a real competing writer at a known point. No sleeps or scheduling assumptions.
    pub(super) fn try_revoke(&self, enabled: &AtomicBool) -> bool {
        std::thread::scope(|scope| {
            scope
                .spawn(|| match self.gate.try_write() {
                    Ok(_change) => {
                        enabled.store(false, Ordering::SeqCst);
                        true
                    }
                    Err(TryLockError::WouldBlock) => false,
                    Err(TryLockError::Poisoned(_)) => panic!("poisoned grant policy"),
                })
                .join()
                .unwrap()
        })
    }
}

#[derive(Debug)]
pub(super) struct Grant {
    pub(super) inner: MutableResidentCapability,
    pub(super) race: Arc<Race>,
    pub(super) trace: Arc<Mutex<Trace>>,
}

impl Capability for Grant {
    fn resident_publication_lock(&self) -> Option<Arc<RwLock<()>>> {
        Some(self.race.gate.clone())
    }
    fn id(&self) -> CapabilityId {
        self.inner.id()
    }
    fn subject_key(&self) -> &str {
        self.inner.subject_key()
    }
    fn validate(&self) -> MResult<()> {
        self.inner.validate()
    }
    fn check(&self, req: &CapabilityRequest) -> MResult<CapabilityDecision> {
        self.preview_check(req)
    }
    fn preview_check(&self, req: &CapabilityRequest) -> MResult<CapabilityDecision> {
        let decision = self.inner.preview_check(req)?;
        if self.race.audit_authority.load(Ordering::SeqCst)
            && req.resource == self.inner.capability.resource
        {
            let decision = if decision.allowed {
                "authorize"
            } else {
                "deny"
            };
            self.trace
                .lock()
                .unwrap()
                .events
                .push(format!("{decision} {} {}", req.operation, req.resource));
        }
        if self.race.armed.swap(false, Ordering::SeqCst) {
            let blocked = !self.race.try_revoke(&self.inner.enabled);
            self.race.blocked.store(blocked, Ordering::SeqCst);
        }
        Ok(decision)
    }
}

#[test]
fn concurrent_revocation_cannot_split_validation_and_publication() {
    routes(|rt, host| {
        host.trace.lock().unwrap().race_publication = true;
        let err = rt.step_active_program().unwrap_err();
        assert!(
            host.race.blocked.load(Ordering::SeqCst),
            "writer changed an already checked policy inside the decision: {err:?}"
        );
        assert!(
            format!("{err:?}").contains("accepted-with-delivery-failures"),
            "{err:?}"
        );
        check(rt, 8, 5);
        assert_eq!(
            host.trace.lock().unwrap().events,
            [
                "stage first",
                "stage reserve",
                "stage last",
                "prepare",
                "commit"
            ]
        );
        let pending = rt.pending_resident_delivery().unwrap();
        assert_eq!(pending.attempts, 0);
        assert_eq!(
            pending.last_failure,
            Some(mech_runtime::RuntimeEffectFailurePhase::Authorize)
        );
        {
            let _write = host.race.gate.write().unwrap();
            host.enabled.store(true, Ordering::SeqCst);
        }
        assert!(rt.retry_resident_outbox().unwrap().is_empty());
        assert_eq!(host.trace.lock().unwrap().applied, ["first", "last"]);
        check(rt, 8, 5);
    })
}

#[test]
fn a_policy_update_in_progress_cancels_preparation_and_can_retry() {
    routes(|rt, host| {
        {
            let _update = host.race.gate.write().unwrap();
            let err = rt.step_active_program().unwrap_err();
            assert!(
                format!("{err:?}").contains("grant policy is changing"),
                "{err:?}"
            );
        }
        check(rt, 7, 10);
        assert!(rt.pending_resident_delivery().is_none());
        assert_eq!(
            host.trace.lock().unwrap().events,
            [
                "stage first",
                "stage reserve",
                "stage last",
                "prepare",
                "abort"
            ]
        );
        rt.step_active_program().unwrap();
        check(rt, 8, 5);
        assert_eq!(host.trace.lock().unwrap().applied, ["first", "last"]);
    })
}
