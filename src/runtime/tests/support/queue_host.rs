//! Queue participant and transaction assertions shared with the runtime-only host.
pub(super) use mech_core::{MResult, Value, ValueCell, ValueData};
pub(super) use mech_runtime::{
    BasicCapability, CapabilityId, MechRuntime, RuntimeConsumeRequest, RuntimeConsumingParticipant,
    RuntimeEffectId, RuntimeParticipantDecision, RuntimeParticipantRecovery,
    RuntimeResourceProvider, RuntimeResourceReadRequest, RuntimeResourceWriteIntent,
    RuntimeResourceWritePreflightRequest,
};
pub(super) use std::collections::VecDeque;
pub(super) use std::sync::{Arc, Mutex};

pub(super) const BASE: &str = "feed://system/queue";
#[derive(Default, Debug)]
pub(super) struct State {
    pub(super) preflights: usize,
    pub(super) items: VecDeque<u64>,
    pub(super) floating_reply: Option<f64>,
    pub(super) wrong_reply: bool,
    pub(super) lose_abort: bool,
    pub(super) pending: VecDeque<(RuntimeEffectId, String)>,
    pub(super) prepared: Vec<(RuntimeEffectId, u64)>,
    pub(super) resolved: Vec<(RuntimeEffectId, String, RuntimeParticipantDecision)>,
}
#[derive(Clone, Default, Debug)]
pub(super) struct Queue {
    pub(super) state: Arc<Mutex<State>>,
    pub(super) unsupported: bool,
}
impl RuntimeResourceProvider for Queue {
    fn scheme(&self) -> &str {
        "feed"
    }
    fn base_uris(&self) -> Vec<String> {
        vec![BASE.into()]
    }
    fn read(&self, _: RuntimeResourceReadRequest) -> MResult<Value> {
        panic!("consumption must never read or sample the provider")
    }
    fn preflight_write(&self, req: RuntimeResourceWritePreflightRequest) -> MResult<()> {
        self.state.lock().unwrap().preflights += 1;
        assert_eq!(req.intent, RuntimeResourceWriteIntent::Consume);
        assert_eq!(req.path, "next");
        Ok(())
    }
    fn resident_consumer(&self) -> Option<&dyn RuntimeConsumingParticipant> {
        (!self.unsupported).then_some(self)
    }
}
impl RuntimeConsumingParticipant for Queue {
    fn prepare_consume(&self, req: RuntimeConsumeRequest) -> MResult<Value> {
        assert_eq!(req.source.path, "next");
        let mut state = self.state.lock().unwrap();
        let item = state.items[state.pending.len()];
        state.prepared.push((req.id, item));
        state.pending.push_back((req.id, req.idempotency_key));
        if state.wrong_reply {
            return ValueCell::from_exact(false)?.snapshot();
        }
        if let Some(value) = state.floating_reply {
            return ValueCell::from_exact(value)?.snapshot();
        }
        ValueCell::from_exact(item)?.snapshot()
    }
}
impl RuntimeParticipantRecovery for Queue {
    fn resolve(
        &self,
        id: RuntimeEffectId,
        key: &str,
        decision: RuntimeParticipantDecision,
    ) -> MResult<()> {
        let mut state = self.state.lock().unwrap();
        if decision == RuntimeParticipantDecision::Abort && std::mem::take(&mut state.lose_abort) {
            return Err(mech_core::MechError::new(
                mech_core::GenericError {
                    msg: "abort interrupted".into(),
                },
                None,
            ));
        }
        if let Some(previous) = state.resolved.iter().find(|r| r.0 == id) {
            assert_eq!(previous, &(id, key.into(), decision));
            return Ok(());
        }
        let item = match decision {
            RuntimeParticipantDecision::Commit => {
                state.items.pop_front().unwrap();
                state.pending.pop_front()
            }
            RuntimeParticipantDecision::Abort => state.pending.pop_back(),
        };
        assert_eq!(item, Some((id, key.into())));
        state.resolved.push((id, key.into(), decision));
        Ok(())
    }
}

pub(super) fn grant(rt: &mut MechRuntime, mode: &str) {
    let subject = rt.runtime_context().unwrap().subject().to_owned();
    rt.grant_capability(Arc::new(BasicCapability::from_keys(
        CapabilityId(93),
        subject,
        format!("{BASE}/next"),
        [mode],
    )))
    .unwrap();
}

pub(super) fn last(rt: &MechRuntime) -> u64 {
    let v = rt.program_output_value().unwrap().unwrap();
    let ValueData::U64(n) = v.value().data() else {
        panic!("expected u64")
    };
    *n
}

use serde_json::{Value as Observation, json};

pub(super) fn hash(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub(super) fn assert_denied(
    rt: &MechRuntime,
    q: &Queue,
    error: mech_core::MechError,
) -> Observation {
    let message = format!("{error:?}");
    assert!(message.contains("AuthorizationDenied"), "{message}");
    let state = q.state.lock().unwrap();
    assert!(state.prepared.is_empty() && state.resolved.is_empty() && state.pending.is_empty());
    assert!(rt.program_execution_info().program_revision.is_none());
    eprintln!("denied {message} provider={state:?}");
    json!({"denial": "AuthorizationDenied", "denied_prepares": state.prepared.len()})
}

fn published(rt: &MechRuntime) -> (u64, u64, u64) {
    let steps = rt.root_symbol_value("steps").unwrap();
    let ValueData::U64(serial) = steps.value().data() else {
        panic!("expected u64")
    };
    let total = rt.root_symbol_value("distance").unwrap();
    let ValueData::F64(distance) = total.value().data() else {
        panic!("expected m_f64")
    };
    // Only the two projections of the committed affine value may escape.
    assert!(rt.root_symbol_value("owner").is_err());
    (last(rt), *serial, distance.bits())
}

pub(super) fn turns<W: Eq + std::fmt::Debug>(
    rt: &mut MechRuntime,
    q: &Queue,
    metres: f64,
    failure: &str,
    observe: impl Fn(&MechRuntime) -> W,
    row: &mut Observation,
) {
    use RuntimeParticipantDecision::{Abort, Commit};
    let initial = published(rt);
    let prepares = q.state.lock().unwrap().prepared.len();
    assert_eq!(initial, (0, 0, 0));
    assert_eq!(prepares, 0);
    row["initial"] = json!(initial);
    row["initial_prepares"] = json!(prepares);
    for key in [
        "decisions",
        "errors",
        "last",
        "steps",
        "metres_bits",
        "remaining",
        "pending",
        "failed_turn_work_unchanged",
        "effects",
        "prepared",
        "work",
    ] {
        row[key] = json!([]);
    }
    for (i, expected) in [Commit, Abort, Abort, Commit].into_iter().enumerate() {
        if i == 3 {
            rt.select_callback("adjust", "main", "increment").unwrap();
            row["selected"] = json!("main/increment");
        }
        let before = observe(rt);
        let attempt = rt.step_active_program();
        let after = observe(rt);
        let mut push = |key: &str, data| row[key].as_array_mut().unwrap().push(data);
        push("work", json!([format!("{before:?}"), format!("{after:?}")]));
        if expected == Abort {
            let err = attempt.unwrap_err();
            let detail = format!("{err:?}");
            eprintln!("turn {} rejected {detail}", i + 1);
            assert!(detail.contains(failure), "{detail}");
            push("errors", json!("LexicalIntegrity"));
            push("failed_turn_work_unchanged", json!(before == after));
            assert_eq!(before, after);
        } else {
            attempt.unwrap();
            push("errors", Observation::Null);
        }
        let (word, serial, bits) = published(rt);
        let commits = if i == 3 { 2 } else { 1 };
        assert_eq!(word, 2 * commits);
        assert_eq!(serial, commits);
        assert_eq!(bits, (metres * commits as f64).to_bits());
        let state = q.state.lock().unwrap();
        assert_eq!(state.prepared.len(), i + 1);
        assert_eq!(state.resolved.len(), i + 1);
        let (id, reply) = state.prepared[i];
        let (resolved, key, decision) = &state.resolved[i];
        assert_eq!(*resolved, id);
        assert!(!state.prepared[..i].iter().any(|p| p.0 == id));
        assert_eq!(*decision, expected);
        assert_eq!(reply, if i == 0 { 2 } else { 1 });
        assert!(state.pending.is_empty());
        assert_eq!(
            state.items,
            if i == 3 {
                VecDeque::new()
            } else {
                VecDeque::from([1])
            }
        );
        push("prepared", json!(reply));
        push(
            "effects",
            json!([format!("{id:?}"), key, format!("{resolved:?}")]),
        );
        push("decisions", json!(format!("{decision:?}")));
        push("last", json!(word));
        push("steps", json!(serial));
        push("metres_bits", json!(format!("{bits:016x}")));
        push("remaining", json!(state.items));
        push("pending", json!(state.pending.len()));
        eprintln!(
            "turn={} effect={id:?} {decision:?} reply={reply} queue={:?} last={word} serial={serial} metres={bits:016x} work={before:?} -> {after:?}",
            i + 1,
            state.items
        );
    }
}
