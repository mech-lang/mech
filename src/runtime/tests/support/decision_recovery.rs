//! Test the live coordinator, including after a bytecode-only installation.
use super::writer_parity::MutableResidentCapability;
use mech_core::{
    ExternalInteraction, GenericError, MResult, MechError, OperationContractDeclaration,
    TransactionalEffectProtocol, TransactionalExternalContract, Value, ValueData, ValueDataDraft,
};
use mech_engine::draft16::Optimizations;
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
~> tick {
  state = push(state, 1u64)
  forward(log, @out, "first")
  @reserve/line <- "reserve"
  d = adjust(d)
  d /= 2
  forward(log, @out, "last")
}
seen := position(state)
seen"#;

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
    revoke_prepare: bool,
    revoke_commit: bool,
    revoke_first: bool,
    interrupt_commit: bool,
    interrupt_abort: bool,
    interrupt_resolution: bool,
    reservations:
        std::collections::BTreeMap<RuntimeEffectId, (String, Option<RuntimeParticipantDecision>)>,
    resolved: Vec<(RuntimeEffectId, RuntimeParticipantDecision)>,
}

#[derive(Clone, Debug)]
struct Provider {
    reservation: bool,
    recoverable: bool,
    enabled: Arc<AtomicBool>,
    trace: Arc<Mutex<Trace>>,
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
        } else {
            compute_effect_contract()
        })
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
    fn resolve(
        &self,
        id: RuntimeEffectId,
        key: &str,
        decision: RuntimeParticipantDecision,
    ) -> MResult<()> {
        let mut trace = self.trace.lock().unwrap();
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
        if trace.revoke_prepare {
            self.0.enabled.store(false, Ordering::SeqCst);
        }
        Ok(())
    }
    fn abort(&mut self) -> MResult<()> {
        let mut trace = self.0.trace.lock().unwrap();
        // The cancellation took effect but its acknowledgment was lost.
        trace.decide(self.1, RuntimeParticipantDecision::Abort);
        if std::mem::take(&mut trace.interrupt_abort) {
            return Err(fault("abort interrupted"));
        }
        Ok(())
    }
    fn commit(&mut self) -> MResult<()> {
        let mut trace = self.0.trace.lock().unwrap();
        if std::mem::take(&mut trace.interrupt_commit) {
            trace.events.push("commit interrupted".into());
            return Err(fault("commit interrupted"));
        }
        trace.decide(self.1, RuntimeParticipantDecision::Commit);
        if trace.revoke_commit {
            self.0.enabled.store(false, Ordering::SeqCst);
        }
        Ok(())
    }
}

#[derive(Debug)]
struct Send(Provider, String);

impl RuntimeAfterCommitEffect for Send {
    fn metadata(&self) -> RuntimeEffectMetadata {
        metadata()
    }
    fn deliver(&mut self) -> MResult<()> {
        let mut trace = self.0.trace.lock().unwrap();
        trace.events.push(format!("deliver {}", self.1));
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
        b.source_resolver(InMemorySourceResolver::new().with_string(
            "./relay.mec",
            include_str!("../../../../examples/draft16/relay.mec"),
        ))
    } else {
        b
    }
}

fn install() -> Provider {
    Provider {
        reservation: false,
        recoverable: true,
        enabled: Arc::new(AtomicBool::new(true)),
        trace: Default::default(),
    }
}

fn routes(test: impl Fn(&mut MechRuntime, &Provider)) {
    run(PROGRAM, true, test)
}

fn run(program: &str, recoverable: bool, test: impl Fn(&mut MechRuntime, &Provider)) {
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let mut compiler = builder(&install(), true)
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options);
        let product = compiler.compile_source_artifact(program).unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for route in ["source", "artifact", "bytecode"] {
            let host = Provider {
                recoverable,
                ..install()
            };
            let mut rt = builder(&host, route == "source").build().unwrap();
            rt.set_graph_optimizations(options);
            let subject = rt.runtime_context().unwrap().subject().to_owned();
            for (id, base) in [(791, "stdout"), (792, "stderr")] {
                rt.grant_capability(Arc::new(MutableResidentCapability {
                    capability: BasicCapability::from_keys(
                        CapabilityId(id),
                        subject.clone(),
                        format!("cli://cli/{base}/line"),
                        ["write"],
                    ),
                    enabled: host.enabled.clone(),
                }))
                .unwrap();
            }
            let result = match route {
                "source" => rt.load_source_program(program, Retained),
                "artifact" => rt.load_compiled_program(product.artifact().clone(), Retained),
                _ => rt.load_bytecode_program(&bytes, Retained),
            };
            if !recoverable {
                let err = result.err().expect("missing prepare/commit recovery");
                assert!(
                    format!("{err:?}").contains("lacks isolated decision recovery"),
                    "{route}: {err:?}"
                );
                assert!(host.trace.lock().unwrap().events.is_empty());
                continue;
            }
            let result = result.unwrap_or_else(|err| panic!("{route}: {err:?}"));
            assert_eq!(
                result.info.program_revision,
                Some(product.artifact().revision())
            );
            assert!(host.trace.lock().unwrap().events.is_empty());
            check(&rt, 7, 10);
            test(&mut rt, &host);
        }
    }
}

fn check(rt: &MechRuntime, position: u64, distance: u32) {
    assert!(rt.root_symbol_value("state").is_err());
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
            check(rt, 8, 5);
            assert_eq!(host.trace.lock().unwrap().events, trace);
        }
        rt.select_callback("adjust", "main", "increment").unwrap();
        rt.step_active_program().unwrap();
        check(rt, 9, 3);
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
        assert!(format!("{err:?}").contains("uthoriz"), "{err:?}");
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
        assert!(rt.select_callback("adjust", "main", "increment").is_err());
        assert!(rt.retry_resident_outbox().unwrap().is_empty());
        check(rt, 8, 5);
        let events = &host.trace.lock().unwrap().events;
        assert_eq!(
            &events[5..],
            ["stage first", "deliver first", "stage last", "deliver last"]
        );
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
