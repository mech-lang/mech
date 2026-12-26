use super::*;
use crate::DimensionLifetime::{Activation, Turn as Live};
use std::cell::RefCell;
use std::rc::Rc;

fn logger() -> Host<String> {
    let mut host = Host::default();
    host.bind(
        "@out",
        "cli/stdout",
        vec![Capability::write("line", "string")],
    )
    .unwrap();
    host
}

fn granted_logger() -> Host<String> {
    let host = logger();
    host.grant("cli/stdout", Operation::Write, "line", None)
        .unwrap();
    host
}

#[test]
fn quiet_checks_the_view_but_needs_no_write_grant() {
    let mut host = logger();
    let mut tx = host.begin();
    tx.check_view("@out", Operation::Write, "line", "string")
        .unwrap();
    tx.commit(&mut (), ()).unwrap();

    let mut tx = host.begin();
    assert!(
        tx.require("@out", Operation::Write, "line", "string")
            .is_err()
    );
    assert!(tx.commit(&mut (), ()).is_err());
    host.grant("cli/stdout", Operation::Write, "*", None)
        .unwrap();
    assert!(
        host.begin()
            .check_view("@out", Operation::Read, "line", "string")
            .is_err()
    );
    assert!(
        host.begin()
            .check_view("@out", Operation::Write, "line", "u8")
            .is_err()
    );
    assert!(
        host.begin()
            .check_view("@out", Operation::Write, "*", "string")
            .is_err()
    );
    assert!(
        host.bind("@other", "cli/stdout", vec![Capability::write("*", "u64")])
            .is_err()
    );
}

#[test]
fn sample_is_shared_only_after_authorizing_each_view() {
    let mut host = Host::default();
    host.bind(
        "@all",
        "cli/args",
        vec![
            Capability::read("*", "string"),
            Capability::write("a/*", "string"),
        ],
    )
    .unwrap();
    host.narrow("@first", "@all", vec![Capability::read("a/1", "string")])
        .unwrap();
    host.narrow("@same", "@first", vec![]).unwrap();
    assert!(
        host.narrow("@wider", "@same", vec![Capability::read("a/*", "string")])
            .is_err()
    );
    host.grant("cli/args", Operation::Read, "*", None).unwrap();
    host.grant("cli/args", Operation::Write, "*", None).unwrap();
    host.input("cli/args", "a/1", "string", "snapshot").unwrap();

    let mut tx = host.begin();
    assert_eq!(tx.read("@all", "a/1", "string").unwrap(), "snapshot");
    assert_eq!(
        tx.read_with("@same", "a/1", "string", || panic!()).unwrap(),
        "snapshot"
    );
    tx.send("@all", "a/1", "string", "send").unwrap();
    assert_eq!(tx.read("@first", "a/1", "string").unwrap(), "snapshot");
    tx.assign("@all", "a/1", "string", "assignment").unwrap();
    assert_eq!(tx.read("@first", "a/1", "string").unwrap(), "assignment");
    tx.commit(&mut (), ()).unwrap();
    assert_eq!(host.pending()[0].kind, Write::Send);
    assert_eq!(host.pending()[1].kind, Write::Assign);

    let mut tx = host.begin();
    assert_eq!(
        tx.read_with("@all", "a/2", "string", || Ok("second"))
            .unwrap(),
        "second"
    );
    assert!(
        tx.read_with("@first", "a/2", "string", || panic!())
            .is_err()
    );
    drop(tx);
    for path in ["a", "ab/1", "a/..", "a//1", "a/.", "a/*", "a/\\b"] {
        assert!(
            host.begin().send("@all", path, "string", "bad").is_err(),
            "{path}"
        );
    }
}

#[test]
fn revocation_invalidates_open_requirements_reads_and_sends_before_publication() {
    let mut host = granted_logger();
    let grants = host.grants();
    let mut state = 1;
    for send in [false, true] {
        grants
            .grant("cli/stdout", Operation::Write, "line", None)
            .unwrap();
        let mut tx = host.begin();
        tx.require("@out", Operation::Write, "line", "string")
            .unwrap();
        if send {
            tx.send("@out", "line", "string", "payload".into()).unwrap();
        }
        grants
            .revoke("cli/stdout", Operation::Write, "line")
            .unwrap();
        assert!(tx.commit(&mut state, 2).is_err());
        assert_eq!(state, 1);
        assert!(host.pending().is_empty());
    }
    host.bind("@in", "input", vec![Capability::read("value", "string")])
        .unwrap();
    grants
        .grant("input", Operation::Read, "value", None)
        .unwrap();
    let mut tx = host.begin();
    tx.read_with("@in", "value", "string", || Ok("read".into()))
        .unwrap();
    grants.revoke("input", Operation::Read, "value").unwrap();
    assert!(tx.commit(&mut state, 2).is_err());
    assert_eq!(state, 1);
}

#[test]
fn ignored_failure_or_dropped_turn_cannot_publish_a_prefix() {
    let mut host = granted_logger();
    let mut state = String::from("owner");
    {
        let mut tx = host.begin();
        tx.send("@out", "line", "string", "prefix".into()).unwrap();
    }
    assert!(host.pending().is_empty());
    let mut tx = host.begin();
    tx.send("@out", "line", "string", "prefix".into()).unwrap();
    assert!(
        tx.send("@out", "other", "string", "rejected".into())
            .is_err()
    );
    assert!(tx.commit(&mut state, "successor".into()).is_err());
    assert!(host.pending().is_empty());
    assert_eq!(state, "owner");
}

#[test]
fn dispatch_reauthorizes_and_retries_in_order_with_the_original_id() {
    let mut host = granted_logger();
    let mut state = 1;
    let mut tx = host.begin();
    tx.send("@out", "line", "string", "audit".into()).unwrap();
    tx.send("@out", "line", "string", "x".into()).unwrap();
    tx.commit(&mut state, 2).unwrap();
    let first = host.pending()[0].id;
    let second = host.pending()[1].id;
    assert_ne!(first, second);

    host.revoke("cli/stdout", Operation::Write, "line").unwrap();
    assert!(host.dispatch(|_| panic!()).is_err());
    assert_eq!(host.pending()[0].delivery, Some(Delivery::Denied));
    host.grant("cli/stdout", Operation::Write, "line", None)
        .unwrap();
    host.dispatch(|i| {
        assert_eq!(i.id, first);
        Delivery::Failed
    })
    .unwrap();
    host.dispatch(|i| {
        assert_eq!(i.id, first);
        Delivery::Uncertain
    })
    .unwrap();
    assert!(host.dispatch(|_| panic!()).is_err());
    assert!(host.confirm(second, true).is_err());
    host.confirm(first, false).unwrap();

    assert!(
        host.grant("cli/stdout", Operation::Write, "line", Some(1))
            .is_err()
    );
    assert!(
        host.dispatch(|_| panic!())
            .unwrap_err()
            .contains("max_uses")
    );
    host.grant("cli/stdout", Operation::Write, "line", None)
        .unwrap();
    host.dispatch(|i| {
        assert_eq!((i.id, i.payload.as_str()), (first, "audit"));
        Delivery::Delivered
    })
    .unwrap();
    host.dispatch(|i| {
        assert_eq!((i.id, i.payload.as_str()), (second, "x"));
        Delivery::Uncertain
    })
    .unwrap();
    host.confirm(second, true).unwrap();
    assert!(host.pending().is_empty());
    assert_eq!(state, 2);
}

#[test]
fn shared_quotas_are_rejected_before_access_and_at_acceptance() {
    let mut host = Host::default();
    host.bind("@in", "input", vec![Capability::read("*", "string")])
        .unwrap();
    host.grant("input", Operation::Read, "*", None).unwrap();
    assert!(
        host.grant("input", Operation::Read, "private", Some(3))
            .is_err()
    );
    assert!(
        host.begin()
            .require("@in", Operation::Read, "*", "string")
            .is_err()
    );
    assert!(
        host.begin()
            .read_with("@in", "private", "string", || panic!())
            .is_err()
    );
    let grants = host.grants();
    let mut tx = host.begin();
    tx.read_with("@in", "public", "string", || Ok("input"))
        .unwrap();
    assert!(
        grants
            .grant("input", Operation::Read, "*", Some(1))
            .is_err()
    );
    assert!(tx.commit(&mut (), ()).is_err());
}

#[derive(Clone, Default)]
struct ParticipantLog {
    events: Rc<RefCell<Vec<(ActionId, Option<Decision>)>>>,
    fail_prepare: bool,
    fail_finish_once: bool,
}

impl Participant<String> for ParticipantLog {
    fn prepare(&mut self, id: ActionId, resource: &str, path: &str) -> Result<String, String> {
        assert_eq!((resource, path), ("tickets", "next"));
        self.events.borrow_mut().push((id, None));
        if self.fail_prepare {
            Err("prepare failed".into())
        } else {
            Ok("ticket".into())
        }
    }

    fn finish(&mut self, id: ActionId, decision: Decision) -> Result<(), String> {
        self.events.borrow_mut().push((id, Some(decision)));
        if std::mem::take(&mut self.fail_finish_once) {
            return Err("try again".into());
        }
        Ok(())
    }
}

#[test]
fn isolated_transfer_cancels_or_completes_exactly_under_the_recorded_decision() {
    for (fail_prepare, revoke, decision) in [
        (true, false, Decision::Cancel),
        (false, true, Decision::Cancel),
        (false, false, Decision::Commit),
    ] {
        let mut host = granted_logger();
        host.bind(
            "@tickets",
            "tickets",
            vec![Capability::consume("next", "ticket")],
        )
        .unwrap();
        host.grant("tickets", Operation::Consume, "next", None)
            .unwrap();
        let grants = host.grants();
        let participant = ParticipantLog {
            fail_finish_once: true,
            fail_prepare,
            ..Default::default()
        };
        let mut state = "before";
        let mut tx = host.begin();
        tx.send("@out", "line", "string", "log".into()).unwrap();
        let result = tx.consume("@tickets", "next", "ticket", participant.clone());
        assert_eq!(result.is_err(), fail_prepare);
        if revoke {
            grants
                .revoke("tickets", Operation::Consume, "next")
                .unwrap();
        }
        let accepted = tx.commit(&mut state, "after").is_ok();
        assert_eq!(accepted, decision == Decision::Commit);
        assert_eq!(state, if accepted { "after" } else { "before" });
        assert_eq!(host.pending().len(), usize::from(accepted));
        let id = participant.events.borrow()[0].0;
        assert_eq!(host.outstanding().collect::<Vec<_>>(), [(id, decision)]);
        assert!(host.dispatch(|_| panic!()).is_err());
        assert!(host.begin().commit(&mut (), ()).is_err());
        grants
            .revoke("tickets", Operation::Consume, "next")
            .unwrap();
        host.recover().unwrap();
        host.recover().unwrap();
        assert_eq!(
            *participant.events.borrow(),
            [(id, None), (id, Some(decision)), (id, Some(decision))]
        );
        assert_eq!(host.outstanding().count(), 0);
    }
}

#[test]
fn evidence_needs_the_same_dependencies_on_every_incoming_path() {
    let mut entry = Evidence::default();
    entry.update("width", Activation);
    entry.update("contents", Live);
    entry.update("index", Activation);
    entry.record("valid index", ["index", "width"]).unwrap();
    entry.record("matching rows", ["contents"]).unwrap();
    let mut changed = entry.clone();
    changed.update("contents", Live);
    assert!(changed.holds(&"valid index"));
    assert!(!changed.holds(&"matching rows"));
    changed.record("guard true", ["contents"]).unwrap();
    entry.join(&changed);
    assert!(entry.holds(&"valid index"));
    assert!(!entry.holds(&"matching rows"));
    assert!(!entry.holds(&"guard true"));
    entry.record("content proof", ["contents"]).unwrap();
    entry.next_turn();
    assert!(entry.holds(&"valid index"));
    assert!(!entry.holds(&"content proof"));
    let mut other = entry.clone();
    for branch in [&mut entry, &mut other] {
        branch.update("width", Live);
        branch.record("valid index", ["index", "width"]).unwrap();
    }
    entry.join(&other);
    assert!(!entry.holds(&"valid index"));
}

#[test]
fn deduplicating_retry_still_checks_authorization_and_preserves_uncertainty() {
    struct Provider(ActionId);
    impl DeduplicatingProvider<String> for Provider {
        fn deliver_once(&mut self, intent: &Intent<String>) -> Delivery {
            assert_eq!(intent.id, self.0);
            Delivery::Delivered
        }
    }
    let mut host = granted_logger();
    let mut tx = host.begin();
    tx.send("@out", "line", "string", "same".into()).unwrap();
    tx.commit(&mut (), ()).unwrap();
    host.dispatch(|_| Delivery::Uncertain).unwrap();
    let mut provider = Provider(host.pending()[0].id);
    host.revoke("cli/stdout", Operation::Write, "line").unwrap();
    assert!(host.dispatch_deduplicated(&mut provider).is_err());
    host.grant("cli/stdout", Operation::Write, "line", None)
        .unwrap();
    assert!(host.dispatch(|_| panic!()).is_err());
    host.dispatch_deduplicated(&mut provider).unwrap();
    assert!(host.pending().is_empty());
}

#[test]
fn bounded_gps_history_counts_only_committed_producer_updates() {
    use history::{History, Timestamp};
    fn timestamp(ticks: u64) -> Timestamp {
        Timestamp {
            clock: "monotonic".into(),
            ticks,
        }
    }
    let step = History::fixed("gps", 1);
    let window = step.delayed_by(&step);
    assert_eq!(window, History::fixed("gps", 2));
    assert_eq!(step.shared_with(&window), window);
    assert_eq!(step.delayed_by(&History::fixed("imu", 1)), History::Unknown);
    assert_eq!(step.shared_with(&History::Unknown), History::Unknown);
    assert_eq!(
        step.delayed_by(&History::fixed("gps", u64::MAX)),
        History::Unknown
    );
    assert_eq!(window.payload_bytes(Some(1080), 2), Some(6480));
    assert_eq!(window.payload_bytes(None, 2), None);
    assert_eq!(window.payload_bytes(Some(u64::MAX), 2), None);
    let mut rows = window.rows::<u16>(1080).unwrap();
    let initial = rows.propose("imu", None, None).unwrap();
    assert!(initial.fresh().is_err());
    assert_eq!(initial.held(0), None);
    assert!(rows.propose("imu", Some(vec![1]), None).is_err());
    assert!(rows.propose("gps", Some(vec![0; 1081]), None).is_err());

    let mut host = granted_logger();
    for n in [10, 20] {
        let sample = rows
            .propose("gps", Some(vec![n]), Some(timestamp(n.into())))
            .unwrap();
        host.begin().commit(&mut rows, sample.successor()).unwrap();
    }
    let imu = rows.propose("imu", None, None).unwrap();
    assert!(imu.fresh().is_err());
    assert_eq!(imu.held(0), Some([20].as_slice()));
    assert_eq!(imu.age(0, &timestamp(25)), Some(5));
    assert_eq!(imu.age(0, &timestamp(19)), None);
    assert_eq!(
        imu.age(
            0,
            &Timestamp {
                clock: "unrelated".into(),
                ticks: 21
            }
        ),
        None
    );
    host.begin().commit(&mut rows, imu.successor()).unwrap();

    let discarded = rows.propose("gps", Some(vec![30]), None).unwrap();
    let grants = host.grants();
    let mut tx = host.begin();
    tx.send("@out", "line", "string", "discard".into()).unwrap();
    grants
        .revoke("cli/stdout", Operation::Write, "line")
        .unwrap();
    assert!(tx.commit(&mut rows, discarded.successor()).is_err());
    assert!(host.pending().is_empty());

    let next = rows.propose("gps", Some(vec![10, 20, 40]), None).unwrap();
    let prior = [next.held(1).unwrap(), next.held(2).unwrap()];
    assert_eq!(prior, [[20].as_slice(), [10].as_slice()]);
    let keep: Vec<_> = next
        .fresh()
        .unwrap()
        .iter()
        .copied()
        .filter(|x| !prior.iter().any(|row| row.contains(x)))
        .collect();
    assert_eq!(keep, [40]);
    host.grant("cli/stdout", Operation::Write, "line", None)
        .unwrap();
    let mut tx = host.begin();
    tx.send("@out", "line", "string", format!("{} retained", keep.len()))
        .unwrap();
    tx.commit(&mut rows, next.successor()).unwrap();
    assert_eq!(host.pending().len(), 1);
}

#[test]
fn independent_byte_budgets_need_every_physical_cost() {
    use history::TurnBytes;
    let mut estimate = TurnBytes {
        retained: Some(6480),
        pending_output: Some(2160),
        readers: Some(0),
        snapshots: Some(2160),
        scratch: Some(0),
        metadata: Some(128),
        queued_effects: None,
    };
    let limits = TurnBytes {
        queued_effects: Some(32),
        ..estimate
    };
    assert_eq!(estimate.total(), None);
    assert_eq!(estimate.fits(limits), None);
    estimate.queued_effects = Some(32);
    assert_eq!(estimate.total(), Some(10960));
    assert_eq!(estimate.fits(limits), Some(true));
    estimate.queued_effects = Some(33);
    assert_eq!(estimate.fits(limits), Some(false));
    estimate.scratch = Some(u64::MAX);
    assert_eq!(estimate.total(), None);
}

#[test]
fn pending_count_and_payload_overruns_roll_back_with_the_state() {
    let mut host = granted_logger();
    host.set_budget(1, 1000, String::len).unwrap();
    let mut state = 0;
    let mut tx = host.begin();
    tx.send("@out", "line", "string", "a".into()).unwrap();
    let error = tx.assign("@out", "line", "string", "b".into()).unwrap_err();
    assert!(error.contains("action budget"));
    assert!(tx.commit(&mut state, 1).is_err());
    assert_eq!(state, 0);
    assert!(host.pending().is_empty());
    assert_eq!(host.pending_bytes(), Some(0));

    host.set_budget(3, 4, String::len).unwrap();
    let mut tx = host.begin();
    tx.send("@out", "line", "string", "é".into()).unwrap();
    tx.commit(&mut state, 1).unwrap();
    let id = host.pending()[0].id;
    host.dispatch(|_| Delivery::Uncertain).unwrap();
    let mut tx = host.begin();
    tx.send("@out", "line", "string", "ab".into()).unwrap();
    let error = tx.send("@out", "line", "string", "c".into()).unwrap_err();
    assert!(error.contains("byte budget"));
    assert!(tx.commit(&mut state, 2).is_err());
    assert_eq!(state, 1);
    assert_eq!(host.pending().len(), 1);
    assert_eq!(host.pending_bytes(), Some(2));
    assert!(host.set_budget(3, 1, String::len).is_err());
    assert!(host.set_budget(0, 4, String::len).is_err());
    assert_eq!(host.pending_bytes(), Some(2));
    host.confirm(id, true).unwrap();
    assert_eq!(host.pending_bytes(), Some(0));

    let mut tx = host.begin();
    tx.send("@out", "line", "string", "four".into()).unwrap();
    tx.commit(&mut state, 2).unwrap();
    assert_eq!(host.pending_bytes(), Some(4));
    host.dispatch(|_| Delivery::Delivered).unwrap();
    assert_eq!(host.pending_bytes(), Some(0));
}

#[test]
fn repricing_and_new_actions_cannot_overflow_a_payload_budget() {
    let mut host = granted_logger();
    let mut tx = host.begin();
    tx.send("@out", "line", "string", "a".into()).unwrap();
    tx.send("@out", "line", "string", "b".into()).unwrap();
    tx.commit(&mut (), ()).unwrap();
    host.set_budget(3, 2, String::len).unwrap();
    assert!(host.set_budget(3, usize::MAX, |_| usize::MAX).is_err());
    host.dispatch(|_| Delivery::Delivered).unwrap();
    assert_eq!(host.pending_bytes(), Some(1));
    host.set_budget(3, usize::MAX, |_| usize::MAX).unwrap();
    assert_eq!(host.pending_bytes(), Some(usize::MAX));
    let mut tx = host.begin();
    assert!(tx.send("@out", "line", "string", "c".into()).is_err());
    assert!(tx.commit(&mut (), ()).is_err());
    assert_eq!(host.pending().len(), 1);
    host.dispatch(|_| Delivery::Delivered).unwrap();
    assert_eq!(host.pending_bytes(), Some(0));
}

#[test]
fn bounded_staging_reuses_drained_storage_and_publishes_without_moves() {
    for optimized in [false, true] {
        let mut host = granted_logger();
        host.set_budget(8, 8, String::len).unwrap();
        for iteration in 0..3 {
            let mut turn = host.begin();
            if optimized {
                turn.reserve_writes(8);
            }
            for index in 0..8 {
                turn.send("@out", "line", "string", index.to_string())
                    .unwrap();
            }
            assert_eq!(turn.staging_stats().staged_actions, 8);
            turn.commit(&mut (), ()).unwrap();
            let stats = host.staging_stats();
            assert_eq!(stats.staged_actions, 8);
            if optimized {
                assert_eq!(stats.reserved_slots, 8);
                assert_eq!(stats.capacity_growths, usize::from(iteration == 0));
                assert_eq!(stats.commit_moves, 0);
            } else {
                assert_eq!(stats.reserved_slots, 0);
                assert!(stats.capacity_growths > 0);
                assert_eq!(stats.commit_moves, 8);
            }
            for index in 0..8 {
                assert_eq!(host.pending_bytes(), Some(8 - index));
                host.dispatch(|intent| {
                    assert_eq!(intent.payload, index.to_string());
                    Delivery::Delivered
                })
                .unwrap();
            }
            assert_eq!(host.pending_bytes(), Some(0));
            assert_eq!(host.staging_stats(), stats);
        }
    }
}

#[test]
fn bounded_staging_aborts_before_publication_and_recovers_the_allocation() {
    let mut host = granted_logger();
    let grants = host.grants();
    host.set_budget(2, 3, String::len).unwrap();
    let mut state = 0;

    let mut turn = host.begin();
    turn.reserve_writes(2);
    turn.send("@out", "line", "string", "a".into()).unwrap();
    turn.assign("@out", "line", "string", "bc".into()).unwrap();
    grants
        .revoke("cli/stdout", Operation::Write, "line")
        .unwrap();
    assert!(turn.commit(&mut state, 1).is_err());
    assert_eq!(host.staging_stats().staged_actions, 2);
    assert_eq!(host.staging_stats().commit_moves, 0);
    assert_eq!(host.pending_bytes(), Some(0));
    assert!(host.pending().is_empty());

    grants
        .grant("cli/stdout", Operation::Write, "line", None)
        .unwrap();
    let mut turn = host.begin();
    turn.reserve_writes(2);
    turn.send("@out", "line", "string", "é".into()).unwrap();
    let err = turn
        .send("@out", "line", "string", "ab".into())
        .unwrap_err();
    assert!(err.contains("byte budget"));
    assert!(turn.commit(&mut state, 1).is_err());
    assert_eq!(host.staging_stats().staged_actions, 1);
    assert_eq!(host.staging_stats().capacity_growths, 0);
    assert_eq!(host.pending_bytes(), Some(0));
    assert!(host.pending().is_empty());
    assert_eq!(state, 0);

    let mut turn = host.begin();
    turn.reserve_writes(2);
    turn.assign("@out", "line", "string", "xyz".into()).unwrap();
    turn.commit(&mut state, 1).unwrap();
    assert_eq!(host.staging_stats().capacity_growths, 0);
    assert_eq!(host.pending()[0].kind, Write::Assign);
    assert_eq!(host.pending_bytes(), Some(3));
    assert_eq!(state, 1);
}

#[test]
fn staging_hints_cannot_change_admission_or_overwrite_pending_actions() {
    let mut host = granted_logger();
    host.set_budget(3, 8, String::len).unwrap();
    let mut turn = host.begin();
    for upper in [0, 4, u64::MAX] {
        turn.reserve_writes(upper);
        assert_eq!(turn.staging_stats(), StagingStats::default());
    }
    turn.reserve_writes(1);
    turn.send("@out", "line", "string", "a".into()).unwrap();
    // A stale estimate cannot suppress the second action.
    turn.send("@out", "line", "string", "b".into()).unwrap();
    turn.commit(&mut (), ()).unwrap();
    let first = host.pending()[0].id;
    host.dispatch(|_| Delivery::Uncertain).unwrap();

    let mut turn = host.begin();
    turn.reserve_writes(1);
    assert_eq!(turn.staging_stats().reserved_slots, 0);
    turn.send("@out", "line", "string", "c".into()).unwrap();
    turn.commit(&mut (), ()).unwrap();
    assert_eq!(host.pending()[0].id, first);
    assert_eq!(host.pending()[0].delivery, Some(Delivery::Uncertain));
    assert_eq!(host.pending()[1].payload, "b");
    assert_eq!(host.pending()[2].payload, "c");
    assert_eq!(host.pending_bytes(), Some(3));
    let mut turn = host.begin();
    turn.reserve_writes(1);
    assert!(turn.send("@out", "line", "string", "d".into()).is_err());
    assert!(turn.commit(&mut (), ()).is_err());
    assert_eq!(host.pending().len(), 3);
}

#[test]
fn dropping_bounded_staging_keeps_failed_cancellation_recoverable() {
    let mut host = granted_logger();
    host.set_budget(2, 4, String::len).unwrap();
    host.bind(
        "@tickets",
        "tickets",
        vec![Capability::consume("next", "ticket")],
    )
    .unwrap();
    host.grant("tickets", Operation::Consume, "next", None)
        .unwrap();
    let participant = ParticipantLog {
        fail_finish_once: true,
        ..Default::default()
    };
    {
        let mut tx = host.begin();
        tx.reserve_writes(2);
        tx.send("@out", "line", "string", "test".into()).unwrap();
        tx.consume("@tickets", "next", "ticket", participant.clone())
            .unwrap();
        // A later operation failed before the caller could invoke commit.
    }
    let id = participant.events.borrow()[0].0;
    assert_eq!(
        host.outstanding().collect::<Vec<_>>(),
        [(id, Decision::Cancel)]
    );
    assert_eq!(host.staging_stats().staged_actions, 1);
    assert_eq!(host.pending_bytes(), Some(0));
    assert!(host.pending().is_empty());
    let mut blocked = host.begin();
    blocked.reserve_writes(2);
    assert_eq!(blocked.staging_stats(), StagingStats::default());
    assert!(blocked.commit(&mut (), ()).is_err());
    host.recover().unwrap();
    let mut next = host.begin();
    next.reserve_writes(2);
    assert_eq!(next.staging_stats().capacity_growths, 0);
    next.send("@out", "line", "string", "done".into()).unwrap();
    next.commit(&mut (), ()).unwrap();
    assert_eq!(host.pending().len(), 1);
    assert_eq!(host.pending()[0].payload, "done");
}
