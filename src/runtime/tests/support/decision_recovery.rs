//! Test the live coordinator, including after a bytecode-only installation.
#[path = "publication.rs"]
mod publication;
use super::writer_parity::{FORWARDER, MutableResidentCapability, RELAY};
use mech_core::{
    ExternalInteraction, GenericError, MResult, MechError, OperationContractDeclaration,
    TransactionalEffectProtocol, TransactionalExternalContract, Value, ValueData, ValueDataDraft,
};
use mech_runtime::{
    BasicCapability, CapabilityId, InMemorySourceResolver, MechRuntime, PreparedRuntimeEffect,
    ResidentDurabilityPolicy::Retained, RuntimeAfterCommitEffect, RuntimeBuilder, RuntimeEffectId,
    RuntimeEffectMetadata, RuntimeEffectSource, RuntimeParticipantDecision,
    RuntimeParticipantRecovery, RuntimeResourceProvider, RuntimeResourceReadRequest,
    RuntimeResourceWriteIntent, RuntimeResourceWritePreflightRequest, RuntimeResourceWriteRequest,
    RuntimeTransactionalEffect, compute_effect_contract,
};
use std::sync::{
    Arc, LazyLock, Mutex,
    atomic::{AtomicBool, Ordering},
};

const PROGRAM: &str = r#"+> relay/{<logger>, <writer>, log, emit}
+> @out := cli/stdout
+> @reserve := cli/stderr
<encoder!> ::= <{position<u64>, dictionary<[u8]>}>
push(e<encoder!>, chunk<u64>) => <encoder> :=
  encoder({position: e.position + chunk, dictionary: e.dictionary}).
position(e<encoder>) => <u64> := e.position.
forward(f<writer>, @dest<logger>, s<string>) => <string> :=
  emit(f, @dest, s).
unchanged(n<m_u32>) => <m_u32> := n.
increment(n<m_u32>) => <m_u32> := n + 1<m_u32>.
<+ unchanged
<+ increment
~adjust<m_u32 => m_u32> := unchanged
~state<encoder> := encoder({position: 7u64, dictionary: [1u8 2u8]})
~d<m_u32> := 10
~progress<m_f64> := 1
~> tick {
  progress += 0.5<m>
  state = push(state, 1u64)
  forward(log, @out, "first")
  @reserve/line <- "reserve"
  d = adjust(d)
  d /= 2
  forward(log, @out, "last")
}
seen := position(state)
seen"#;

#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
enum Delivery {
    #[default]
    Once,
    Retryable,
    Deduplicated,
}

static RETRYABLE: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| OperationContractDeclaration {
        interaction: ExternalInteraction::Effect(mech_core::EffectContract {
            delivery: mech_core::EffectDeliveryPolicy::AtLeastOnce,
            idempotency: mech_core::IdempotencyRequirement::Optional,
        }),
        ..compute_effect_contract().clone()
    });

static RESERVATION: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| OperationContractDeclaration {
        interaction: ExternalInteraction::TransactionalExternal(TransactionalExternalContract {
            protocol: TransactionalEffectProtocol::PrepareCommit,
        }),
        ..compute_effect_contract().clone()
    });

#[derive(Default, Debug)]
struct Trace {
    events: Vec<String>,
    lose_ack: bool,
    refuse_first: bool,
    proof: mech_runtime::RuntimeDeliveryStatus,
    query_count: usize,
    revoke_query: bool,
    first_attempts: Vec<(RuntimeEffectId, String)>,
    applied: Vec<String>,
    revoke_prepare: bool,
    revoke_commit: bool,
    race_publication: bool,
    revoke_first: bool,
    interrupt_commit: bool,
    interrupt_abort: bool,
    interrupt_resolution: bool,
    session_only: bool,
    reservations:
        std::collections::BTreeMap<RuntimeEffectId, (String, Option<RuntimeParticipantDecision>)>,
    resolved: Vec<(RuntimeEffectId, RuntimeParticipantDecision)>,
}

#[derive(Clone, Debug)]
struct Provider {
    reservation: bool,
    delivery: Delivery,
    recoverable: bool,
    enabled: Arc<AtomicBool>,
    trace: Arc<Mutex<Trace>>,
    race: Arc<publication::Race>,
    cut: Option<fn(&str, RuntimeEffectId, &str)>,
}

impl RuntimeResourceProvider for Provider {
    fn scheme(&self) -> &str {
        "cli"
    }
    fn base_uris(&self) -> Vec<String> {
        vec![
            if self.reservation {
                "cli://cli/stderr"
            } else {
                "cli://cli/stdout"
            }
            .into(),
        ]
    }
    fn semantic_write_contract(
        &self,
        intent: RuntimeResourceWriteIntent,
    ) -> Option<&'static OperationContractDeclaration> {
        assert_eq!(intent, RuntimeResourceWriteIntent::Send);
        Some(if self.reservation {
            &RESERVATION
        } else if self.delivery != Delivery::Once {
            &RETRYABLE
        } else {
            compute_effect_contract()
        })
    }
    fn resident_delivery_status(
        &self,
        id: RuntimeEffectId,
        key: &str,
    ) -> MResult<mech_runtime::RuntimeDeliveryStatus> {
        assert!(self.enabled.load(Ordering::SeqCst));
        let mut trace = self.trace.lock().unwrap();
        assert_eq!(trace.first_attempts[0], (id, key.to_owned()));
        trace.query_count += 1;
        if trace.revoke_query {
            self.enabled.store(false, Ordering::SeqCst);
        }
        Ok(trace.proof)
    }
    fn supports_resident_idempotency(&self, _: RuntimeResourceWriteIntent) -> bool {
        self.delivery == Delivery::Deduplicated
    }
    fn read(&self, _: RuntimeResourceReadRequest) -> MResult<Value> {
        panic!("unexpected observation")
    }
    fn preflight_write(&self, req: RuntimeResourceWritePreflightRequest) -> MResult<()> {
        assert_eq!(req.path, "line");
        Ok(())
    }
    fn resident_participant(
        &self,
        _: RuntimeResourceWriteIntent,
    ) -> Option<&dyn RuntimeParticipantRecovery> {
        (self.reservation && self.recoverable).then_some(self)
    }

    fn prepare_write(&self, req: RuntimeResourceWriteRequest) -> MResult<PreparedRuntimeEffect> {
        let ValueData::String(text) = req.value.data() else {
            panic!("expected string")
        };
        let mut trace = self.trace.lock().unwrap();
        trace.events.push(format!("stage {text}"));
        if self.reservation {
            let id = req.effect_id;
            if let Some(cut) = self.cut {
                cut("unstaged", id, &req.idempotency_key);
            }
            assert!(
                trace
                    .reservations
                    .insert(id, (req.idempotency_key, None))
                    .is_none()
            );
            Ok(PreparedRuntimeEffect::Transactional(Box::new(Reservation(
                self.clone(),
                id,
            ))))
        } else {
            Ok(PreparedRuntimeEffect::AfterCommit(Box::new(Send(
                self.clone(),
                text.to_string(),
                req.effect_id,
                req.idempotency_key,
            ))))
        }
    }
}

fn metadata() -> RuntimeEffectMetadata {
    RuntimeEffectMetadata::new(
        RuntimeEffectSource::ResourceProvider {
            scheme: "cli".into(),
        },
        "line",
    )
}

fn fault(msg: &str) -> MechError {
    MechError::new(GenericError { msg: msg.into() }, None)
}

impl Trace {
    fn decide(&mut self, id: RuntimeEffectId, decision: RuntimeParticipantDecision) {
        let (_, entry) = self
            .reservations
            .get_mut(&id)
            .expect("existing preparation");
        if let Some(prior) = entry {
            assert_eq!(*prior, decision);
            return;
        }
        *entry = Some(decision);
        self.events.push(
            match decision {
                RuntimeParticipantDecision::Abort => "abort",
                RuntimeParticipantDecision::Commit => "commit",
            }
            .into(),
        );
    }
}

impl RuntimeParticipantRecovery for Provider {
    fn supports_durable_decisions(&self) -> bool {
        self.recoverable && !self.trace.lock().unwrap().session_only
    }
    fn resolve(
        &self,
        id: RuntimeEffectId,
        key: &str,
        decision: RuntimeParticipantDecision,
    ) -> MResult<()> {
        let mut trace = self.trace.lock().unwrap();
        if !trace.reservations.contains_key(&id) && decision == RuntimeParticipantDecision::Abort {
            trace.events.push("absent".into());
            return Ok(());
        }
        assert_eq!(trace.reservations[&id].0, key);
        trace.resolved.push((id, decision));
        if std::mem::take(&mut trace.interrupt_resolution) {
            return Err(fault("resolution interrupted"));
        }
        trace.decide(id, decision);
        Ok(())
    }
}

#[derive(Debug)]
struct Reservation(Provider, RuntimeEffectId);
impl RuntimeTransactionalEffect for Reservation {
    fn metadata(&self) -> RuntimeEffectMetadata {
        metadata()
    }
    fn prepare(&mut self) -> MResult<()> {
        let mut trace = self.0.trace.lock().unwrap();
        trace.events.push("prepare".into());
        if let Some(cut) = self.0.cut {
            cut("prepare", self.1, &trace.reservations[&self.1].0);
        }
        if trace.race_publication {
            self.0.race.armed.store(true, Ordering::SeqCst);
        }
        if trace.revoke_prepare {
            self.0.enabled.store(false, Ordering::SeqCst);
        }
        Ok(())
    }
    fn abort(&mut self) -> MResult<()> {
        let mut trace = self.0.trace.lock().unwrap();
        // The cancellation took effect but its acknowledgment was lost.
        trace.decide(self.1, RuntimeParticipantDecision::Abort);
        if let Some(cut) = self.0.cut {
            cut("abort", self.1, &trace.reservations[&self.1].0);
        }
        if std::mem::take(&mut trace.interrupt_abort) {
            return Err(fault("abort interrupted"));
        }
        Ok(())
    }
    fn commit(&mut self) -> MResult<()> {
        let mut trace = self.0.trace.lock().unwrap();
        if let Some(cut) = self.0.cut {
            cut("commit", self.1, &trace.reservations[&self.1].0);
        }
        if std::mem::take(&mut trace.interrupt_commit) {
            trace.events.push("commit interrupted".into());
            return Err(fault("commit interrupted"));
        }
        trace.decide(self.1, RuntimeParticipantDecision::Commit);
        if trace.race_publication {
            assert!(
                self.0.race.try_revoke(&self.0.enabled),
                "policy lock held over provider commit"
            );
        }
        if trace.revoke_commit {
            self.0.enabled.store(false, Ordering::SeqCst);
        }
        Ok(())
    }
}

#[derive(Debug)]
struct Send(Provider, String, RuntimeEffectId, String);

impl RuntimeAfterCommitEffect for Send {
    fn metadata(&self) -> RuntimeEffectMetadata {
        metadata()
    }
    fn deliver(&mut self) -> MResult<()> {
        let mut trace = self.0.trace.lock().unwrap();
        trace.events.push(format!("deliver {}", self.1));
        if self.1 == "first" {
            let attempt = (self.2, self.3.clone());
            let duplicate = trace.first_attempts.contains(&attempt);
            trace.first_attempts.push(attempt);
            if duplicate && self.0.delivery == Delivery::Deduplicated {
                return Ok(());
            }
        }
        if let Some(cut) = self.0.cut {
            cut("inflight", self.2, &self.3);
        }
        if std::mem::take(&mut trace.refuse_first) {
            return Err(fault("failed before delivery"));
        }
        trace.applied.push(self.1.clone());
        if let Some(cut) = self.0.cut {
            cut(&self.1, self.2, &self.3);
        }
        if std::mem::take(&mut trace.lose_ack) {
            return Err(fault("acknowledgment lost"));
        }
        if trace.revoke_first && self.1 == "first" {
            self.0.enabled.store(false, Ordering::SeqCst);
        }
        Ok(())
    }
}

fn builder(host: &Provider, source: bool) -> RuntimeBuilder {
    let b = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::new(host.clone()))
        .resource_provider(Box::new(Provider {
            reservation: true,
            ..host.clone()
        }));
    if source {
        b.source_resolver(
            InMemorySourceResolver::new()
                .with_string("./relay.mec", RELAY)
                .with_string("./client.mec", FORWARDER),
        )
    } else {
        b
    }
}

fn install(delivery: Delivery) -> Provider {
    Provider {
        delivery,
        reservation: false,
        recoverable: true,
        enabled: Arc::new(AtomicBool::new(true)),
        trace: Default::default(),
        race: Default::default(),
        cut: None,
    }
}

fn routes(test: impl Fn(&mut MechRuntime, &Provider)) {
    run(PROGRAM, true, test)
}

fn run(program: &str, recoverable: bool, test: impl Fn(&mut MechRuntime, &Provider)) {
    run_with_delivery(program, recoverable, Delivery::Once, test)
}

fn run_with_delivery(
    program: &str,
    recoverable: bool,
    delivery: Delivery,
    test: impl Fn(&mut MechRuntime, &Provider),
) {
    loads(
        program,
        recoverable,
        delivery,
        |_| {},
        |rt, host, loaded| {
            loaded.unwrap();
            assert!(host.trace.lock().unwrap().events.is_empty());
            check(rt, 7, 10);
            test(rt, host);
        },
    )
}

fn authorized(host: &Provider, source: bool) -> MechRuntime {
    let mut rt = builder(host, source).build().unwrap();
    let subject = rt.runtime_context().unwrap().subject().to_owned();
    for (id, base) in [(791, "stdout"), (792, "stderr")] {
        rt.grant_capability(Arc::new(publication::Grant {
            race: host.race.clone(),
            trace: host.trace.clone(),
            inner: MutableResidentCapability {
                capability: BasicCapability::from_keys(
                    CapabilityId(id),
                    subject.clone(),
                    format!("cli://cli/{base}/line"),
                    ["write"],
                ),
                enabled: host.enabled.clone(),
            },
        }))
        .unwrap();
    }
    rt
}

fn loads(
    program: &str,
    recoverable: bool,
    delivery: Delivery,
    before: impl Fn(&Provider),
    inspect: impl Fn(&mut MechRuntime, &Provider, MResult<mech_runtime::RuntimeProgramLoadOutcome>),
) {
    super::each_recovery_executor(|executor, options| {
        let mut compiler = builder(&install(delivery), true)
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options);
        let product = compiler.compile_source_artifact(program).unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for route in ["source", "artifact", "bytecode"] {
            let host = Provider {
                recoverable,
                ..install(delivery)
            };
            let mut rt = authorized(&host, route == "source");
            rt.set_graph_optimizations(options);
            before(&host);
            let result = executor.with(|| match route {
                "source" => rt.load_source_program(program, Retained),
                "artifact" => rt.load_compiled_program(product.artifact().clone(), Retained),
                _ => rt.load_bytecode_program(&bytes, Retained),
            });
            if !recoverable {
                let err = result.err().expect("missing prepare/commit recovery");
                assert!(
                    format!("{err:?}").contains("lacks isolated decision recovery"),
                    "{route}: {err:?}"
                );
                assert!(host.trace.lock().unwrap().events.is_empty());
                continue;
            }
            if let Ok(loaded) = &result {
                assert_eq!(
                    loaded.info.program_revision,
                    Some(product.artifact().revision())
                );
            }
            let active_tick = result.is_ok();
            executor.reset_stats();
            executor.with(|| inspect(&mut rt, &host, result));
            if active_tick {
                // Every tick attempts exactly one eligible floating addition.
                // Provider actions and checked exact stores stay on the host.
                let stats = executor.stats();
                assert!(stats.calls[0] > 0, "{route} {stats:?}");
                let adds = stats.calls[0];
                assert_eq!(stats.calls, [adds, 0, 0, 0]);
                let (host, dispatched) = if executor.name() == "interpreter" {
                    (adds, 0)
                } else {
                    (0, adds)
                };
                assert_eq!(
                    (stats.host_lanes, stats.dispatched_lanes),
                    (host, dispatched)
                );
                assert_eq!(stats.dispatched_kernels, dispatched);
                eprintln!(
                    "recovery {} opt={} {route} adds={adds} host={host} dispatch={dispatched} readbacks={}",
                    executor.name(),
                    options.lanes,
                    stats.device_readbacks
                );
            }
        }
    })
}

fn check(rt: &MechRuntime, position: u64, distance: u32) {
    check_with_initial_progress(rt, position, distance, 1.0)
}

fn check_with_initial_progress(rt: &MechRuntime, position: u64, distance: u32, initial: f64) {
    assert!(rt.root_symbol_value("state").is_err());
    assert_eq!(
        rt.root_symbol_value("progress")
            .unwrap()
            .value()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(
            initial + (position - 7) as f64 * 0.5
        ))
    );
    assert_eq!(
        rt.program_output_value()
            .unwrap()
            .unwrap()
            .value()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::U64(position)
    );
    assert_eq!(
        rt.root_symbol_value("d")
            .unwrap()
            .value()
            .canonical_data_draft()
            .unwrap(),
        ValueDataDraft::U32(distance)
    );
}

fn relay_client_turn() -> String {
    PROGRAM
        .replace(
            "+> relay/{<logger>, <writer>, log, emit}",
            "+> relay/{log}\n+> client/{forward}",
        )
        .replace(
            "forward(f<writer>, @dest<logger>, s<string>) => <string> :=\n  emit(f, @dest, s).\n",
            "",
        )
}

// §11.9.1. Keep the local forwarder as a control in the other tests.
// Here the caller sees only the exported log and forward functions.
#[test]
fn separately_compiled_relay_preserves_authorization_and_participant_order() {
    use mech_engine::draft16::{Interface, Module};

    let source = relay_client_turn();
    // Drop the producer before checking its client. The public compiler
    // independently resolves this same closure for graph execution below.
    let export = |name: &str, source: &str, imports: &[Interface]| {
        let producer = Module::compile(name, source, imports).unwrap();
        Interface::decode(&producer.interface().encode().unwrap()).unwrap()
    };
    let relay = export("relay", RELAY, &[]);
    let client = export("client", FORWARDER, std::slice::from_ref(&relay));
    Module::compile("main", &source, &[relay, client]).unwrap();

    fn verify(events: &[String], accepted: bool) {
        const OUT: &str = "authorize write cli://cli/stdout/line";
        const RESERVE: &str = "authorize write cli://cli/stderr/line";
        let events = events.iter().map(String::as_str).collect::<Vec<_>>();
        let (before, decision) =
            events.split_at(events.iter().position(|e| *e == "prepare").unwrap());
        // Admission can recheck a grant more than once. Each physical
        // operation still requires its own permission immediately before use.
        let staging = [
            OUT,
            "stage first",
            RESERVE,
            "stage reserve",
            OUT,
            "stage last",
        ];
        let admission = before
            .strip_suffix(&staging)
            .expect("ordered, authorized staging");
        assert!(admission.contains(&OUT) && admission.contains(&RESERVE));
        assert!(admission.iter().all(|e| [OUT, RESERVE].contains(e)));
        if accepted {
            let (checks, committed) =
                decision.split_at(decision.iter().position(|e| *e == "commit").unwrap());
            let mut grants = checks[1..].to_vec();
            grants.sort_unstable();
            assert_eq!(grants, [RESERVE, OUT]);
            assert_eq!(
                committed,
                ["commit", OUT, "deliver first", OUT, "deliver last"]
            );
        } else {
            assert!(matches!(
                decision,
                [
                    "prepare",
                    "deny write cli://cli/stderr/line" | "deny write cli://cli/stdout/line",
                    "abort"
                ]
            ));
        }
    }

    run(&source, true, |rt, host| {
        host.race.audit_authority.store(true, Ordering::SeqCst);
        host.trace.lock().unwrap().revoke_prepare = true;
        let failure = rt.step_active_program().unwrap_err();
        assert!(
            format!("{failure:?}").contains("resident authorization denied"),
            "{failure:?}"
        );
        check(rt, 7, 10);
        {
            let mut trace = host.trace.lock().unwrap();
            assert!(trace.applied.is_empty());
            verify(&trace.events, false);
            trace.events.clear();
            trace.revoke_prepare = false;
        }
        host.enabled.store(true, Ordering::SeqCst);
        rt.step_active_program().unwrap();
        check(rt, 8, 5);
        let trace = host.trace.lock().unwrap();
        verify(&trace.events, true);
        assert_eq!(trace.applied, ["first", "last"]);
    });
}

#[test]
fn a_failed_live_store_discards_the_staged_owner_and_intents() {
    routes(|rt, host| {
        rt.step_active_program().unwrap();
        check(rt, 8, 5);
        let trace = host.trace.lock().unwrap().events.clone();
        assert_eq!(
            trace,
            [
                "stage first",
                "stage reserve",
                "stage last",
                "prepare",
                "commit",
                "deliver first",
                "deliver last"
            ]
        );
        for _ in 0..2 {
            let err = rt.step_active_program().unwrap_err();
            assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
            assert_eq!(rt.resident_staged_effect_count(), Some(2));
            assert_eq!(rt.resident_discarded_effect_payloads(), Some(2));
            check(rt, 8, 5);
            assert_eq!(host.trace.lock().unwrap().events, trace);
        }
        rt.select_callback("adjust", "main", "increment").unwrap();
        rt.step_active_program().unwrap();
        check(rt, 9, 3);
        assert_eq!(rt.resident_discarded_effect_payloads(), Some(0));
        assert_eq!(
            host.trace.lock().unwrap().events,
            [trace.clone(), trace].concat()
        );
    });
}

#[test]
fn revoked_before_acceptance_cancels_the_reservation() {
    routes(|rt, host| {
        host.trace.lock().unwrap().revoke_prepare = true;
        let err = rt.step_active_program().unwrap_err();
        assert!(
            format!("{err:?}").contains("resident authorization denied"),
            "{err:?}"
        );
        assert_eq!(rt.resident_discarded_effect_payloads(), Some(3));
        assert!(rt.pending_resident_delivery().is_none());
        check(rt, 7, 10);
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
        assert!(rt.retry_resident_outbox().is_err());
        host.trace.lock().unwrap().revoke_prepare = false;
        host.enabled.store(true, Ordering::SeqCst);
        assert!(rt.retry_resident_outbox().unwrap().is_empty());
        rt.step_active_program().unwrap();
        check(rt, 8, 5);
        let events = &host.trace.lock().unwrap().events;
        assert_eq!(events.iter().filter(|e| *e == "abort").count(), 1);
        assert_eq!(events.iter().filter(|e| *e == "commit").count(), 1);
        assert_eq!(
            &events[events.len() - 2..],
            ["deliver first", "deliver last"]
        );
    })
}

#[test]
fn revoked_after_acceptance_blocks_delivery_only() {
    routes(|rt, host| {
        host.trace.lock().unwrap().revoke_commit = true;
        let err = rt.step_active_program().unwrap_err();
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
        assert!(rt.retry_resident_outbox().is_err());
        host.enabled.store(true, Ordering::SeqCst);
        let pending = rt.pending_resident_delivery().unwrap();
        assert_eq!(
            pending.last_failure,
            Some(mech_runtime::RuntimeEffectFailurePhase::Authorize)
        );
        assert_eq!(pending.attempts, 0);
        assert!(!pending.uncertain);
        assert!(rt.select_callback("adjust", "main", "increment").is_err());
        assert!(rt.retry_resident_outbox().unwrap().is_empty());
        check(rt, 8, 5);
        {
            let mut trace = host.trace.lock().unwrap();
            assert_eq!(
                &trace.events[5..],
                ["stage first", "deliver first", "stage last", "deliver last"]
            );
            trace.revoke_commit = false;
        }
        rt.select_callback("adjust", "main", "increment").unwrap();
        rt.step_active_program().unwrap();
        check(rt, 9, 3);
    })
}

#[test]
fn dispatch_checks_the_next_grant_even_in_one_batch() {
    routes(|rt, host| {
        host.trace.lock().unwrap().revoke_first = true;
        let err = rt.step_active_program().unwrap_err();
        assert!(
            format!("{err:?}").contains("resident authorization denied"),
            "{err:?}"
        );
        check(rt, 8, 5);
        assert_eq!(
            host.trace.lock().unwrap().events.last().unwrap(),
            "deliver first"
        );
        host.enabled.store(true, Ordering::SeqCst);
        assert!(rt.retry_resident_outbox().unwrap().is_empty());
        assert_eq!(
            &host.trace.lock().unwrap().events[6..],
            ["stage last", "deliver last"]
        );
        check(rt, 8, 5);
    })
}

#[test]
fn isolated_mutation_requires_decision_recovery_at_binding() {
    run(PROGRAM, false, |_, _| panic!("unexpected execution"));
}

#[test]
fn interrupted_commit_resumes_before_dispatch() {
    routes(|rt, host| {
        host.trace.lock().unwrap().interrupt_commit = true;
        let err = rt.step_active_program().unwrap_err();
        assert!(
            format!("{err:?}").contains("published-indeterminate"),
            "{err:?}"
        );
        check(rt, 8, 5);
        assert_eq!(
            host.trace.lock().unwrap().events.last().unwrap(),
            "commit interrupted"
        );
        assert!(rt.step_active_program().is_err());
        host.enabled.store(false, Ordering::SeqCst);
        rt.recover_resident_participants().unwrap();
        rt.recover_resident_participants().unwrap();
        assert!(rt.retry_resident_outbox().is_err());
        check(rt, 8, 5);
        assert_eq!(host.trace.lock().unwrap().events.last().unwrap(), "commit");
        host.enabled.store(true, Ordering::SeqCst);
        assert!(rt.retry_resident_outbox().unwrap().is_empty());
        assert!(rt.retry_resident_outbox().unwrap().is_empty());
        let trace = host.trace.lock().unwrap();
        assert_eq!(trace.resolved.len(), 1);
        assert_eq!(trace.resolved[0].1, RuntimeParticipantDecision::Commit);
        assert_eq!(
            &trace.events[6..],
            ["stage first", "deliver first", "stage last", "deliver last"]
        );
        check(rt, 8, 5);
    })
}

#[test]
fn cleanup_survives_repeated_interruption_and_revocation() {
    routes(|rt, host| {
        {
            let mut trace = host.trace.lock().unwrap();
            trace.interrupt_abort = true;
            trace.revoke_prepare = true;
            trace.interrupt_resolution = true;
        }
        let err = rt.step_active_program().unwrap_err();
        assert_eq!(err.kind_name(), "ResidentExternalCleanupFailed");
        check(rt, 7, 10);
        assert!(!host.enabled.load(Ordering::SeqCst));
        assert!(
            format!("{:?}", rt.recover_resident_participants().unwrap_err())
                .contains("resolution interrupted")
        );
        rt.recover_resident_participants().unwrap();
        rt.recover_resident_participants().unwrap();
        {
            let mut trace = host.trace.lock().unwrap();
            assert_eq!(trace.resolved.len(), 2);
            assert_eq!(trace.resolved[0], trace.resolved[1]);
            assert_eq!(trace.resolved[0].1, RuntimeParticipantDecision::Abort);
            assert_eq!(&trace.events[3..], ["prepare", "abort"]);
            trace.revoke_prepare = false;
        }
        host.enabled.store(true, Ordering::SeqCst);
        rt.step_active_program().unwrap();
        check(rt, 8, 5);
        assert_eq!(
            &host.trace.lock().unwrap().events[8..],
            ["prepare", "commit", "deliver first", "deliver last"]
        );
    })
}

#[test]
fn a_completed_participant_is_not_resolved_again() {
    let two = PROGRAM.replace(
        r#"@reserve/line <- "reserve""#,
        "@reserve/line <- \"one\"\n  @reserve/line <- \"two\"",
    );
    run(&two, true, |rt, host| {
        host.trace.lock().unwrap().interrupt_commit = true;
        let failure = rt.step_active_program().unwrap_err();
        assert!(format!("{failure:?}").contains("published-indeterminate"));
        let pending = {
            let trace = host.trace.lock().unwrap();
            assert_eq!(trace.reservations.len(), 2);
            let ids = trace
                .reservations
                .iter()
                .filter_map(|(id, (_, d))| d.is_none().then_some(*id))
                .collect::<Vec<_>>();
            assert_eq!(ids.len(), 1);
            ids[0]
        };
        assert!(rt.retry_resident_outbox().unwrap().is_empty());
        let trace = host.trace.lock().unwrap();
        assert_eq!(
            trace.resolved,
            [(pending, RuntimeParticipantDecision::Commit)]
        );
        assert!(
            trace
                .reservations
                .values()
                .all(|(_, decision)| *decision == Some(RuntimeParticipantDecision::Commit))
        );
        assert_eq!(
            trace
                .events
                .iter()
                .filter(|e| e.as_str() == "commit")
                .count(),
            2
        );
        check(rt, 8, 5);
    })
}

fn lose_first_reply(rt: &mut MechRuntime, host: &Provider) {
    host.trace.lock().unwrap().lose_ack = true;
    let err = rt.step_active_program().unwrap_err();
    assert!(
        format!("{err:?}").contains("acknowledgment lost"),
        "{err:?}"
    );
    check(rt, 8, 5);
    let pending = rt.pending_resident_delivery().unwrap();
    assert!(pending.uncertain);
    assert_eq!(pending.attempts, 1);
    assert_eq!(
        pending.last_failure,
        Some(mech_runtime::RuntimeEffectFailurePhase::Uncertain)
    );
    let trace = host.trace.lock().unwrap();
    assert_eq!(trace.applied, ["first"]);
    assert_eq!(
        trace.first_attempts[0],
        (pending.id, pending.idempotency_key.to_owned())
    );
}

#[test]
fn a_lost_acknowledgment_holds_the_next_action() {
    routes(|rt, host| {
        lose_first_reply(rt, host);
        let before = host.trace.lock().unwrap().events.clone();
        host.enabled.store(false, Ordering::SeqCst);
        assert!(rt.retry_resident_outbox().is_err());
        assert_eq!(host.trace.lock().unwrap().query_count, 1);
        host.enabled.store(true, Ordering::SeqCst);
        for _ in 0..2 {
            let failures = rt.retry_resident_outbox().unwrap();
            assert_eq!(
                failures[0].phase,
                mech_runtime::RuntimeEffectFailurePhase::Uncertain
            );
            assert!(rt.step_active_program().is_err());
            assert_eq!(host.trace.lock().unwrap().events, before);
            check(rt, 8, 5);
        }
        host.trace.lock().unwrap().proof = mech_runtime::RuntimeDeliveryStatus::Delivered;
        assert!(rt.retry_resident_outbox().unwrap().is_empty());
        assert!(rt.pending_resident_delivery().is_none());
        let trace = host.trace.lock().unwrap();
        assert_eq!(trace.first_attempts.len(), 1);
        assert_eq!(trace.applied, ["first", "last"]);
        check(rt, 8, 5);
    })
}

#[test]
fn retryable_delivery_does_not_blindly_resend() {
    run_with_delivery(PROGRAM, true, Delivery::Retryable, |rt, host| {
        lose_first_reply(rt, host);
        let result = rt.retry_resident_outbox().unwrap();
        assert_eq!(host.trace.lock().unwrap().applied, ["first"]);
        assert_eq!(result.len(), 1);
    });
}

#[test]
fn deduplication_uses_the_same_identity_and_payload_key() {
    run_with_delivery(PROGRAM, true, Delivery::Deduplicated, |rt, host| {
        lose_first_reply(rt, host);
        assert!(rt.retry_resident_outbox().unwrap().is_empty());
        let trace = host.trace.lock().unwrap();
        assert_eq!(trace.applied, ["first", "last"]);
        assert_eq!(trace.first_attempts.len(), 2);
        assert_eq!(trace.first_attempts[0], trace.first_attempts[1]);
        check(rt, 8, 5);
    });
}

#[test]
fn proof_of_non_delivery_allows_an_authorized_retry() {
    run_with_delivery(PROGRAM, true, Delivery::Retryable, |rt, host| {
        host.trace.lock().unwrap().refuse_first = true;
        let error = rt.step_active_program().unwrap_err();
        assert!(format!("{error:?}").contains("failed before delivery"));
        check(rt, 8, 5);
        assert!(rt.pending_resident_delivery().unwrap().uncertain);
        {
            let mut trace = host.trace.lock().unwrap();
            assert!(trace.applied.is_empty());
            trace.proof = mech_runtime::RuntimeDeliveryStatus::NotDelivered;
            trace.revoke_query = true;
        }
        let failure = rt.retry_resident_outbox().unwrap();
        assert_eq!(
            failure[0].phase,
            mech_runtime::RuntimeEffectFailurePhase::Authorize
        );
        assert_eq!(rt.pending_resident_delivery().unwrap().attempts, 1);
        host.trace.lock().unwrap().revoke_query = false;
        host.enabled.store(true, Ordering::SeqCst);
        assert!(rt.retry_resident_outbox().unwrap().is_empty());
        let trace = host.trace.lock().unwrap();
        assert_eq!(trace.applied, ["first", "last"]);
        assert_eq!(trace.first_attempts.len(), 2);
        assert_eq!(trace.first_attempts[0], trace.first_attempts[1]);
        check(rt, 8, 5);
    });
}

const BOOT: &str = r#"+> relay/{<logger>, <writer>, log, emit}
+> @out := cli/stdout
+> @reserve := cli/stderr
emit(log, @out, "first")
@reserve/line <- "reserve"
emit(log, @out, "last")
"#;

#[test]
fn a_lost_initial_acknowledgment_preserves_the_installed_outbox() {
    loads(
        BOOT,
        true,
        Delivery::Once,
        |host| host.trace.lock().unwrap().lose_ack = true,
        |rt, host, loaded| {
            let err = loaded.unwrap_err();
            assert!(
                format!("{err:?}").contains("acknowledgment lost"),
                "{err:?}"
            );
            assert_eq!(host.trace.lock().unwrap().applied, ["first"]);
            assert!(
                rt.pending_resident_delivery()
                    .expect("missing initial outbox")
                    .uncertain
            );
            assert_eq!(rt.program_execution_info().resident_accepted_turns, 1);
            assert!(rt.load_source_program(BOOT, Retained).is_err());
            host.trace.lock().unwrap().proof = mech_runtime::RuntimeDeliveryStatus::Delivered;
            assert!(rt.retry_resident_outbox().unwrap().is_empty());
            assert_eq!(host.trace.lock().unwrap().applied, ["first", "last"]);
            assert_eq!(rt.program_execution_info().resident_accepted_turns, 1);
        },
    )
}

#[test]
fn an_interrupted_initial_commit_remains_recoverable() {
    loads(
        BOOT,
        true,
        Delivery::Once,
        |host| host.trace.lock().unwrap().interrupt_commit = true,
        |rt, host, loaded| {
            let err = loaded.unwrap_err();
            assert!(
                format!("{err:?}").contains("published-indeterminate"),
                "{err:?}"
            );
            assert_eq!(rt.program_execution_info().resident_accepted_turns, 1);
            assert!(host.trace.lock().unwrap().applied.is_empty());
            assert!(rt.retry_resident_outbox().unwrap().is_empty());
            let trace = host.trace.lock().unwrap();
            assert_eq!(trace.applied, ["first", "last"]);
            assert_eq!(trace.resolved.len(), 1);
            assert_eq!(trace.resolved[0].1, RuntimeParticipantDecision::Commit);
        },
    )
}

#[test]
fn interrupted_initial_cancellation_releases_the_slot_after_recovery() {
    loads(
        BOOT,
        true,
        Delivery::Once,
        |host| {
            let mut trace = host.trace.lock().unwrap();
            trace.revoke_prepare = true;
            trace.interrupt_abort = true;
        },
        |rt, host, loaded| {
            assert_eq!(
                loaded.unwrap_err().kind_name(),
                "ResidentExternalCleanupFailed"
            );
            assert_eq!(rt.program_execution_info().resident_accepted_turns, 0);
            assert!(rt.unload_active_program().is_err());
            rt.recover_resident_participants().unwrap();
            let evidence = rt.drain_resident_evidence().unwrap();
            assert_eq!(evidence.receipts.len(), 1);
            rt.unload_active_program().unwrap();
            let trace = host.trace.lock().unwrap();
            assert!(trace.applied.is_empty());
            assert_eq!(trace.resolved.len(), 1);
            assert_eq!(trace.resolved[0].1, RuntimeParticipantDecision::Abort);
        },
    )
}

#[cfg(all(feature = "resident-recovery", unix))]
#[path = "process_recovery.rs"]
mod restart;

/// Compile the same dependency chain with two kinds of client input.
/// The public runtime always uses encoded interfaces for dependencies.
/// Here a source interface is the independent reference for the comparison.
#[test]
fn source_and_serialized_exports_produce_the_same_checked_turn() {
    use mech_engine::{
        CanonicalSourceFrontend,
        draft16::{Interface, Module, Optimizations, Program},
        encode_program_artifact_bytecode_v1,
    };

    let mut providers = mech_runtime::RuntimeResourceRegistry::new();
    let host = install(Delivery::Once);
    providers.register_provider(Box::new(host.clone())).unwrap();
    providers
        .register_provider(Box::new(Provider {
            reservation: true,
            ..host
        }))
        .unwrap();
    let contracts = mech_runtime::ResidentExternalContractResolver::new(&providers);
    let source = relay_client_turn();
    // This conversion differs by one ulp when the open foot literal first
    // goes through a binary64 store. Its checked decision travels with the call.
    let source = source.replace("~progress<m_f64> := 1", "~progress<m_f64> := 1.3<ft>");
    let compile = |wire: bool, options| {
        let surface = |module: &Module| {
            let api = module.interface();
            if wire {
                Interface::decode(&api.encode().unwrap()).unwrap()
            } else {
                api.clone()
            }
        };
        let relay = Module::compile("relay", RELAY, &[]).unwrap();
        let api = surface(&relay);
        let client = Module::compile("client", FORWARDER, std::slice::from_ref(&api)).unwrap();
        let imports = [api, surface(&client)];
        let main = Module::compile("main", &source, &imports).unwrap();
        let mut errors = Vec::new();
        for bad in [
            source.replace(
                "state = push(state, 1u64)",
                "lost := push(state, 1u64)\n  state = push(state, 1u64)",
            ),
            source.replace("forward(log, @out, \"first\")", "forward(log, @out, 1u64)"),
            source.replace("progress += 0.5<m>", "progress += 0.5<s>"),
            source.replace("+> @out := cli/stdout", "+> @out := cli/args"),
        ] {
            let err = Module::compile("main", &bad, &imports)
                .err()
                .expect("invalid client");
            errors.push(err);
        }
        let mut program = Program::default();
        for module in [relay, client, main] {
            program.link(module).unwrap();
        }
        let syntax = mech_syntax::draft16::parse_document(&source).unwrap();
        let artifact = CanonicalSourceFrontend::default()
            .compile_resolved_sources(
                &[(0, "main", syntax.clone())],
                1,
                &program,
                mech_stdlib::source_catalog(),
                options,
            )
            .unwrap()
            .compile_artifact_with_external_contracts(&contracts)
            .unwrap();
        (
            encode_program_artifact_bytecode_v1(&artifact).unwrap(),
            errors,
        )
    };
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let (direct, direct_errors) = compile(false, opt);
        let (wire, wire_errors) = compile(true, opt);
        assert_eq!(direct_errors, wire_errors);
        assert!(
            direct == wire,
            "export encoding changed the checked artifact"
        );
        let run = |bytes: &[u8]| {
            let host = install(Delivery::Once);
            let mut rt = authorized(&host, false);
            rt.set_graph_optimizations(opt);
            rt.load_bytecode_program(bytes, Retained).unwrap();
            check_with_initial_progress(&rt, 7, 10, 0.39624);
            for _ in 0..2 {
                rt.select_callback("adjust", "main", "increment").unwrap();
                let error = rt.step_active_program().unwrap_err();
                assert!(error.kind_message().contains("Arithmetic"), "{error:?}");
                check_with_initial_progress(&rt, 7, 10, 0.39624);
                assert_eq!(rt.resident_staged_effect_count(), Some(2));
                assert!(host.trace.lock().unwrap().applied.is_empty());
            }
            rt.select_callback("adjust", "main", "unchanged").unwrap();
            // The even turn passes arithmetic and reaches a different
            // decision point. Revoke after prepare on each export path.
            host.trace.lock().unwrap().revoke_prepare = true;
            let failure = rt.step_active_program().unwrap_err();
            assert!(format!("{failure:?}").contains("resident authorization denied"));
            check_with_initial_progress(&rt, 7, 10, 0.39624);
            {
                let mut trace = host.trace.lock().unwrap();
                assert!(trace.applied.is_empty());
                assert!(trace.events.ends_with(&["prepare".into(), "abort".into()]));
                trace.revoke_prepare = false;
            }
            host.enabled.store(true, Ordering::SeqCst);
            rt.step_active_program().unwrap();
            check_with_initial_progress(&rt, 8, 5, 0.39624);
            let trace = host.trace.lock().unwrap();
            assert_eq!(trace.applied, ["first", "last"]);
            trace.events.clone()
        };
        assert_eq!(run(&direct), run(&wire));
    }
}
