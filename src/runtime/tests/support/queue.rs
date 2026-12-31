//! §§6.4, 9.6 and 11.9.2. A path restricted to consumption is a mutation.
use mech_engine::draft16::{Bound, Interface, Module, Recovery};
use mech_runtime::{ResidentDurabilityPolicy::Retained, RuntimeBuilder};

const LIBRARY: &str = r#"<queue> := <@{:consume(next<u64>)}>
pop(@q<queue>) => <u64> := @q/next.
pair(@q<queue>) => <u64> := pop(@q) + pop(@q).
<+ pop
<+ pair"#;

#[test]
fn consuming_occurrences_are_distinct_writes_on_one_public_path() {
    let module = Module::compile("items", LIBRARY, &[]).unwrap();
    let public = Interface::decode(&module.interface().encode().unwrap()).unwrap();
    for (name, writes) in [("pop", 1), ("pair", 2)] {
        let summary = &public.function(name).unwrap().summary;
        assert_eq!(summary.writes, Bound::Finite(writes));
        let [req] = summary.requires.as_slice() else {
            panic!("one path, even for repeated calls")
        };
        assert_eq!(req.access.operation, ":consume");
        assert_eq!(req.recovery, Recovery::Prepared);
    }
}

use mech_core::{MResult, Value, ValueCell, ValueData};
use mech_runtime::{
    BasicCapability, CapabilityId, MechRuntime, RuntimeConsumeRequest, RuntimeConsumingParticipant,
    RuntimeEffectId, RuntimeParticipantDecision, RuntimeParticipantRecovery,
    RuntimeResourceProvider, RuntimeResourceReadRequest, RuntimeResourceWriteIntent,
    RuntimeResourceWritePreflightRequest,
};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

const BASE: &str = "feed://system/queue";
const PROGRAM: &str = r#"@queue := feed://system/queue{:consume(next<u64>)}
same(x<u64>) => <u64> := x.
increment(x<u64>) => <u64> := x + 1u64.
<+ same
<+ increment
~adjust<u64 => u64> := same
~last<u64> := 0
~> tick {
  item := @queue/next
  last = adjust(item)
  positive! := last > 0u64
}
last"#;

#[derive(Default, Debug)]
struct State {
    items: VecDeque<u64>,
    floating_reply: Option<f64>,
    wrong_reply: bool,
    lose_abort: bool,
    pending: VecDeque<(RuntimeEffectId, String)>,
    prepared: Vec<(RuntimeEffectId, u64)>,
    resolved: Vec<(RuntimeEffectId, String, RuntimeParticipantDecision)>,
}
#[derive(Clone, Default, Debug)]
struct Queue {
    state: Arc<Mutex<State>>,
    unsupported: bool,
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

fn builder(q: &Queue) -> RuntimeBuilder {
    RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::new(q.clone()))
}
fn grant(rt: &mut MechRuntime, mode: &str) {
    let subject = rt.runtime_context().unwrap().subject().to_owned();
    rt.grant_capability(Arc::new(BasicCapability::from_keys(
        CapabilityId(93),
        subject,
        format!("{BASE}/next"),
        [mode],
    )))
    .unwrap();
}

#[test]
fn a_consuming_read_requires_a_participant_before_provider_access() {
    let q = Queue {
        unsupported: true,
        ..Default::default()
    };
    let mut rt = builder(&q).build().unwrap();
    grant(&mut rt, "consume");
    let error = rt.load_source_program(PROGRAM, Retained).unwrap_err();
    assert!(format!("{error:?}").contains("contract"), "{error:?}");
    assert!(q.state.lock().unwrap().prepared.is_empty());
}

fn last(rt: &MechRuntime) -> u64 {
    let v = rt.program_output_value().unwrap().unwrap();
    let ValueData::U64(n) = v.value().data() else {
        panic!("expected u64")
    };
    *n
}
fn routes(
    source: &str,
    check: impl Fn(&mut MechRuntime, &Queue, Arc<mech_engine::ProgramArtifact>),
) {
    on_routes(source, builder, |rt, q, artifact, _, _, _| {
        check(rt, q, artifact)
    })
}

fn on_routes(
    source: &str,
    source_host: impl Fn(&Queue) -> RuntimeBuilder,
    check: impl Fn(
        &mut MechRuntime,
        &Queue,
        Arc<mech_engine::ProgramArtifact>,
        &mech_engine::resident::GraphNumericBackend,
        &str,
        bool,
    ),
) {
    crate::each_recovery_executor(|executor, opt| {
        let product = source_host(&Queue::default())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(source)
            .unwrap_or_else(|e| panic!("compilation: {e:?}"));
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for route in ["source", "artifact", "decoded"] {
            executor.with(|| {
                let q = Queue::default();
                q.state.lock().unwrap().items = VecDeque::from([7, 0, 23, 45]);
                // Compiled clients have no source resolver at load time.
                let host = if route == "source" {
                    source_host(&q)
                } else {
                    builder(&q)
                };
                let mut rt = host.build().unwrap();
                rt.set_graph_optimizations(opt);
                grant(&mut rt, "consume");
                match route {
                    "source" => rt.load_source_program(source, Retained),
                    "artifact" => rt.load_compiled_program(product.artifact().clone(), Retained),
                    _ => rt.load_bytecode_program(&bytes, Retained),
                }
                .unwrap_or_else(|e| panic!("load {route}: {e:?}"));
                assert_eq!(last(&rt), 0);
                assert!(q.state.lock().unwrap().prepared.is_empty());
                executor.reset_stats();
                check(
                    &mut rt,
                    &q,
                    product.artifact().clone().into(),
                    executor,
                    route,
                    opt.lanes,
                );
            });
        }
    });
}

#[test]
fn tuple_destructure_consumes_once_and_rolls_back_both_members() {
    let source = r#"@queue := feed://system/queue{:consume(next<u64>)}
~last<u64> := 0
~> tick {
  (item, bonus) := (@queue/next, 2u64)
  last = item + bonus
  positive! := item > 0u64
}
last"#;
    routes(source, |rt, q, _| {
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 9);
        for _ in 0..2 {
            let error = rt.step_active_program().unwrap_err();
            assert!(
                format!("{error:?}").contains("LexicalIntegrity"),
                "{error:?}"
            );
            assert_eq!(last(rt), 9);
        }
        let state = q.state.lock().unwrap();
        assert_eq!(state.items, VecDeque::from([0, 23, 45]));
        assert!(state.pending.is_empty());
        assert_eq!(
            state.prepared.iter().map(|v| v.1).collect::<Vec<_>>(),
            [7, 0, 0]
        );
    });
}

#[test]
fn consumed_size_witness_precedes_the_call_and_commits_with_its_result() {
    use RuntimeParticipantDecision::{Abort, Commit};
    use mech_engine::draft16::Program;
    const MODULE: &str = r#"measure(n<u64>, xs<[cm_f64]:1,n>) => <m_f64> := xs[2].
<+ measure"#;
    const CLIENT: &str = r#"+> meter/measure
@queue := feed://system/queue{:consume(next<u64>)}
same(x<u64>) => <u64> := x.
increment(x<u64>) => <u64> := x + 1u64.
<ticket!> ::= <{serial<u64>, distance<m_f64>}>
advance(v<ticket!>, d<m_f64>) => <ticket> :=
  ticket({serial: v.serial + 1u64, distance: v.distance + d}).
total(v<ticket>) => <m_f64> := v.distance.
serial(v<ticket>) => <u64> := v.serial.
<+ same
<+ increment
~adjust<u64 => u64> := same
~owner<ticket> := ticket({serial: 0u64, distance: 0<m>})
~last<u64> := 0
~distance<m_f64> := 0
~steps<u64> := 0
~> tick {
  width := adjust(@queue/next)
  word<u32> := 5
  last += word / 2
  owner = advance(owner, measure(xs: [50<cm> 125<cm>], n: width))
  distance = total(owner)
  steps = serial(owner)
}
last"#;
    // Independent callers see only the public size and conversion contract.
    let producer = Module::compile("meter", MODULE, &[]).unwrap();
    let decoded = Interface::decode(&producer.interface().encode().unwrap()).unwrap();
    for api in [producer.interface(), &decoded] {
        let client = Module::compile("main", CLIENT, std::slice::from_ref(api)).unwrap();
        let mut program = Program::default();
        program.link(producer.clone()).unwrap();
        program.link(client).unwrap();
    }
    let source_host = |q: &Queue| {
        builder(q).source_resolver(
            mech_runtime::InMemorySourceResolver::new().with_string("./meter.mec", MODULE),
        )
    };
    let q = Queue::default();
    let mut denied = source_host(&q).build().unwrap();
    grant(&mut denied, "read");
    let error = denied.load_source_program(CLIENT, Retained).unwrap_err();
    assert!(
        format!("{error:?}").contains("AuthorizationDenied"),
        "{error:?}"
    );
    assert!(q.state.lock().unwrap().prepared.is_empty());

    on_routes(CLIENT, source_host, |rt, q, _, executor, route, optimized| {
        let published = |rt: &MechRuntime, turns: u64| {
            assert_eq!(last(rt), 2 * turns);
            let steps = rt.root_symbol_value("steps").unwrap();
            assert!(matches!(steps.value().data(), ValueData::U64(n) if *n == turns));
            let distance = rt.root_symbol_value("distance").unwrap();
            assert_eq!(
                distance.value().canonical_data_draft().unwrap(),
                mech_core::ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(
                    1.25 * turns as f64
                ))
            );
        };
        q.state.lock().unwrap().items = VecDeque::from([2, 1]);
        rt.step_active_program().unwrap();
        published(rt, 1);
        let accepted = executor.stats();
        assert_eq!(accepted.calls, [1, 0, 0, 0], "{accepted:?}");
        for _ in 0..2 {
            let error = rt.step_active_program().unwrap_err();
            assert!(
                format!("{error:?}").contains("LexicalIntegrity"),
                "{error:?}"
            );
            published(rt, 1);
            // An invalid width must stop before adding the measured distance.
            assert_eq!(executor.stats(), accepted);
            let state = q.state.lock().unwrap();
            assert!(state.pending.is_empty());
            assert_eq!(state.items, VecDeque::from([1]));
        }
        rt.select_callback("adjust", "main", "increment").unwrap();
        rt.step_active_program().unwrap();
        published(rt, 2);
        let work = executor.stats();
        assert_eq!(work.calls, [2, 0, 0, 0], "{work:?}");
        let lanes = if executor.name() == "interpreter" { (2, 0) } else { (0, 2) };
        assert_eq!((work.host_lanes, work.dispatched_lanes), lanes, "{work:?}");
        eprintln!(
            "C-0603 {} opt={optimized} {route} host={} dispatched={} kernels={} readbacks={}",
            executor.name(), work.host_lanes, work.dispatched_lanes, work.dispatched_kernels, work.device_readbacks
        );
        let state = q.state.lock().unwrap();
        assert!(state.pending.is_empty() && state.items.is_empty());
        assert_eq!(
            state.prepared.iter().map(|v| v.1).collect::<Vec<_>>(),
            [2, 1, 1, 1]
        );
        assert_eq!(
            state.resolved.iter().map(|v| v.2).collect::<Vec<_>>(),
            [Commit, Abort, Abort, Commit]
        );
    });
}

#[test]
fn a_checked_reply_is_consumed_only_on_acceptance() {
    use RuntimeParticipantDecision::*;
    routes(PROGRAM, |rt, q, _| {
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 7);
        for _ in 0..2 {
            let err = rt.step_active_program().unwrap_err();
            assert!(format!("{err:?}").contains("LexicalIntegrity"), "{err:?}");
            assert_eq!(last(rt), 7);
            assert_eq!(rt.resident_staged_effect_count(), Some(1));
            let s = q.state.lock().unwrap();
            assert_eq!(s.items.front(), Some(&0));
            assert!(s.pending.is_empty());
        }
        rt.select_callback("adjust", "main", "increment").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 1);
        let s = q.state.lock().unwrap();
        assert_eq!(s.items, VecDeque::from([23, 45]));
        assert_eq!(
            s.resolved.iter().map(|v| v.2).collect::<Vec<_>>(),
            [Commit, Abort, Abort, Commit]
        );
        assert_eq!(
            s.prepared.iter().map(|v| v.1).collect::<Vec<_>>(),
            [7, 0, 0, 0]
        );
    });
}

#[test]
fn a_read_grant_does_not_authorize_removal() {
    let q = Queue::default();
    let mut rt = builder(&q).build().unwrap();
    grant(&mut rt, "read");
    let error = rt.load_source_program(PROGRAM, Retained).unwrap_err();
    assert!(
        format!("{error:?}").contains("AuthorizationDenied"),
        "{error:?}"
    );
    assert!(q.state.lock().unwrap().prepared.is_empty());
}

#[test]
fn two_sites_share_a_path_and_replay_without_the_provider() {
    use mech_engine::__resident::{ActivationFacts, ResidentIntegrityMode, activate_external};
    use mech_runtime::{
        ResidentExternalCoordinator, ResidentExternalLimits, ResidentExternalReplayBootstrap,
    };
    let program = PROGRAM.replace("item := @queue/next", "item := @queue/next + @queue/next");
    routes(&program, |rt, q, artifact| {
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 7);
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 68);
        let records = rt.drain_resident_evidence().unwrap().receipts;
        assert_eq!(records.len(), 3);
        for (_, r) in records.iter().skip(1) {
            assert_eq!(r.body.transactional_effect_count, 2);
            assert_eq!(r.body.outbox_effect_count, 0);
        }
        let instance = activate_external(
            records[0].1.body.instance,
            &artifact,
            &mech_stdlib::source_catalog(),
            &ActivationFacts::default(),
            ResidentIntegrityMode::Checked,
        )
        .unwrap();
        let mut replay = ResidentExternalCoordinator::new_replay(
            instance,
            artifact,
            ResidentExternalReplayBootstrap::new(true, Box::new([])),
            Retained,
            ResidentExternalLimits::default(),
        )
        .unwrap();
        for (_, record) in &records {
            replay.execute_replay_batch(None, record).unwrap();
        }
        let state = q.state.lock().unwrap();
        assert!(state.items.is_empty());
        assert!(state.pending.is_empty());
        assert_eq!(state.prepared.len(), 4);
        assert_eq!(state.resolved.len(), 4);
        assert_ne!(state.prepared[0].0, state.prepared[1].0);
    });
}

#[test]
fn bad_replies_are_cancelled_before_the_next_turn() {
    routes(PROGRAM, |rt, q, _| {
        q.state.lock().unwrap().wrong_reply = true;
        for _ in 0..2 {
            let err = rt.step_active_program().unwrap_err();
            assert!(format!("{err:?}").contains("InvalidWrite"), "{err:?}");
            assert_eq!(last(rt), 0);
            let state = q.state.lock().unwrap();
            assert_eq!(state.items.front(), Some(&7));
            assert!(state.pending.is_empty());
        }
        q.state.lock().unwrap().wrong_reply = false;
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 7);
    });
}

#[test]
fn interrupted_abort_releases_the_original_id_before_retry() {
    routes(PROGRAM, |rt, q, _| {
        rt.step_active_program().unwrap();
        q.state.lock().unwrap().lose_abort = true;
        let error = rt.step_active_program().unwrap_err();
        assert!(format!("{error:?}").contains("Cleanup"), "{error:?}");
        assert_eq!(last(rt), 7);
        let id = q.state.lock().unwrap().pending.front().unwrap().0;
        rt.recover_resident_participants().unwrap();
        rt.recover_resident_participants().unwrap();
        {
            let s = q.state.lock().unwrap();
            assert!(s.pending.is_empty());
            assert_eq!(s.resolved.len(), 2);
            assert_eq!(s.resolved[1].0, id);
            assert_eq!(s.resolved[1].2, RuntimeParticipantDecision::Abort);
            assert_eq!(s.items.front(), Some(&0));
        }
        rt.select_callback("adjust", "main", "increment").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 1);
    });
}

#[test]
fn an_unselected_consumer_makes_no_reservation() {
    let program = PROGRAM
        .replace("item := @queue/next", "item := pick(@queue, last)")
        .replace(
            "same(x",
            r#"<queue> := <@{:consume(next<u64>)}>
pick(@input<queue>, n<u64>) => <u64>
  ├ (*, 0u64) => 3u64
  └ (*, *) => @input/next.
same(x"#,
        );
    routes(&program, |rt, q, _| {
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 3);
        assert!(q.state.lock().unwrap().prepared.is_empty());
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 7);
        assert_eq!(q.state.lock().unwrap().prepared.len(), 1);
    });
}

#[test]
fn a_refined_reply_is_checked_before_use() {
    let program = PROGRAM
        .replace("next<u64>", "next<u64:1..=10>")
        .replace("positive! := last > 0u64", "positive! := true");
    routes(&program, |rt, q, _| {
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 7);
        for _ in 0..2 {
            let err = rt.step_active_program().unwrap_err();
            assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
            assert_eq!(last(rt), 7);
            let state = q.state.lock().unwrap();
            assert_eq!(state.items.front(), Some(&0));
            assert!(state.pending.is_empty());
        }
    });
}

#[test]
fn a_reserved_quantity_feeds_the_selected_numeric_executor() {
    let program = r#"@queue := feed://system/queue{:consume(next<mm_u64>)}
~last<u64> := 0
~half<mm_f64> := 0
~> tick {
  input<mm_f64> := @queue/next
  half = input / 2.0
  last += 1u64
}
last"#;
    on_routes(program, builder, |rt, q, _, executor, _, _| {
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 1);
        assert_eq!(
            rt.root_symbol_value("half")
                .unwrap()
                .value()
                .canonical_data_draft()
                .unwrap(),
            mech_core::ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(3.5))
        );
        let stats = executor.stats();
        assert_eq!(stats.calls, [0, 0, 0, 1], "{stats:?}");
        if executor.name() == "interpreter" {
            assert_eq!(stats.host_lanes, 1);
        } else {
            assert_eq!(stats.dispatched_lanes, 1, "{stats:?}");
        }
        eprintln!("reserved quantity {} {stats:?}", executor.name());
        assert_eq!(q.state.lock().unwrap().items.front(), Some(&0));
    });
}

#[cfg(all(feature = "resident-recovery", unix))]
#[path = "queue_restart.rs"]
mod restart;

#[test]
fn nonfinite_reserved_samples_abort_before_arithmetic_and_recover() {
    use RuntimeParticipantDecision::{Abort, Commit};
    let program = r#"@queue := feed://system/queue{:consume(next<f64>)}
~last<u64> := 0
~half<f64> := 0
~> tick {
  input := @queue/next
  half = input / 2.0
  last += 1u64
}
last"#;
    on_routes(program, builder, |rt, q, _, executor, _, _| {
        let half = |rt: &MechRuntime| {
            let snapshot = rt.root_symbol_value("half").unwrap();
            let ValueData::F64(value) = snapshot.value().data() else {
                panic!("expected f64");
            };
            value.bits()
        };
        q.state.lock().unwrap().floating_reply = Some(6.);
        rt.step_active_program().unwrap();
        assert_eq!(half(rt), 3.0f64.to_bits());
        let accepted = rt.program_execution_info().resident_accepted_turns;
        for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            q.state.lock().unwrap().floating_reply = Some(bad);
            executor.reset_stats();
            rt.step_active_program().expect_err("nonfinite reservation");
            assert_eq!(executor.stats().calls, [0; 4]);
            assert_eq!(last(rt), 1);
            assert_eq!(half(rt), 3.0f64.to_bits());
            assert_eq!(
                rt.program_execution_info().resident_accepted_turns,
                accepted
            );
            let s = q.state.lock().unwrap();
            assert_eq!(s.items.front(), Some(&0));
            assert!(s.pending.is_empty());
            assert_eq!(s.resolved.last().unwrap().2, Abort);
        }
        q.state.lock().unwrap().floating_reply = Some(-0.0);
        rt.step_active_program().unwrap();
        assert_eq!(last(rt), 2);
        assert_eq!(half(rt), (-0.0f64).to_bits());
        assert_eq!(executor.stats().calls, [0, 0, 0, 1]);
        let s = q.state.lock().unwrap();
        assert_eq!(s.items.front(), Some(&23));
        assert_eq!(
            s.resolved.iter().map(|entry| entry.2).collect::<Vec<_>>(),
            [Commit, Abort, Abort, Abort, Commit]
        );
    });
}
