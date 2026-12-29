//! A provider exit cannot run Rust destructors or return a turn outcome.
use super::*;
use mech_runtime::ResidentDurabilityPolicy::SynchronousDurable;
use std::{fs, path::PathBuf, process::Command};
const ROOT: &str = "MECH_TEST_RECOVERY_DIR";
const STOP: &str = "MECH_TEST_RECOVERY_STOP";
const TEST: &str = "decision_recovery::restart::a_new_process_restores_the_decision";

fn cut(phase: &str, id: RuntimeEffectId, key: &str) {
    if std::env::var(STOP).unwrap() != phase {
        return;
    }
    // This is the provider's independent record of a single side effect.
    // No graph state or engine recovery data crosses the boundary here.
    fs::write(
        PathBuf::from(std::env::var_os(ROOT).unwrap()).join("provider"),
        format!("{} {} {}", id.transaction.0, id.sequence, key),
    )
    .unwrap();
    std::process::exit(76);
}

#[test]
fn a_new_process_restores_the_decision() {
    let child = std::env::var_os(ROOT).map(PathBuf::from);
    let root = child.clone().unwrap_or_else(|| {
        std::env::temp_dir().join(format!(
            "mech-restart-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    });
    super::super::each_recovery_executor(|executor, opt| {
        let name = format!("{}-{}", executor.name(), opt.lanes);
        if child.is_some() && std::env::var("MECH_TEST_RECOVERY_EXEC").unwrap() != name {
            return;
        }
        for route in ["source", "artifact", "bytecode"] {
            for stop in [
                "first", "inflight", "commit", "abort", "prepare", "unstaged",
            ] {
                if child.is_some()
                    && (std::env::var(STOP).unwrap() != stop
                        || std::env::var("MECH_TEST_RECOVERY_ROUTE").unwrap() != route)
                {
                    continue;
                }
                let dir = if child.is_some() {
                    root.clone()
                } else {
                    root.join(format!("{name}-{route}-{stop}"))
                };
                let dedup = route == "source" && stop == "first";
                let mut host = install(if dedup {
                    Delivery::Deduplicated
                } else {
                    Delivery::Retryable
                });
                if child.is_some() {
                    host.cut = Some(cut);
                    host.trace.lock().unwrap().revoke_prepare = stop == "abort";
                    let mut rt = authorized(&host, route == "source");
                    rt.set_graph_optimizations(opt);
                    rt.create_resident_journal(dir.join("journal"), 4 * 1024 * 1024)
                        .unwrap();
                    executor
                        .with(|| match route {
                            "source" => rt.load_source_program(PROGRAM, SynchronousDurable),
                            "artifact" => {
                                let mut compiler = builder(&host, true)
                                    .build_compiler()
                                    .unwrap()
                                    .with_graph_optimizations(opt);
                                let product = compiler.compile_source_artifact(PROGRAM).unwrap();
                                rt.load_compiled_program(
                                    product.artifact().clone(),
                                    SynchronousDurable,
                                )
                            }
                            _ => rt.load_bytecode_program(
                                &fs::read(dir.join("bytecode")).unwrap(),
                                SynchronousDurable,
                            ),
                        })
                        .unwrap();
                    check(&rt, 7, 10);
                    executor.with(|| rt.step_active_program()).unwrap();
                    panic!("did not reach {stop}");
                }
                fs::create_dir_all(&dir).unwrap();
                let mut compiler = builder(&host, true)
                    .build_compiler()
                    .unwrap()
                    .with_graph_optimizations(opt);
                let product = compiler.compile_source_artifact(PROGRAM).unwrap();
                let bytes =
                    mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
                fs::write(dir.join("bytecode"), &bytes).unwrap();
                let result = Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", TEST, "--nocapture"])
                    .env(ROOT, &dir)
                    .env(STOP, stop)
                    .env("MECH_TEST_RECOVERY_EXEC", &name)
                    .env("MECH_TEST_RECOVERY_ROUTE", route)
                    .output()
                    .unwrap();
                assert_eq!(
                    result.status.code(),
                    Some(76),
                    "{name} {route} {stop}: {} {}",
                    String::from_utf8_lossy(&result.stdout),
                    String::from_utf8_lossy(&result.stderr)
                );
                let row = fs::read_to_string(dir.join("provider")).unwrap();
                let mut record = row.split_whitespace();
                let id = RuntimeEffectId {
                    transaction: mech_runtime::TransactionId(
                        record.next().unwrap().parse().unwrap(),
                    ),
                    sequence: record.next().unwrap().parse().unwrap(),
                };
                let key = record.next().unwrap().to_owned();
                let sending = matches!(stop, "first" | "inflight");
                if sending {
                    let mut trace = host.trace.lock().unwrap();
                    trace.first_attempts.push((id, key.clone()));
                    if stop == "first" {
                        trace.applied.push("first".into());
                    }
                } else if stop != "unstaged" {
                    let prior = (stop == "abort").then_some(RuntimeParticipantDecision::Abort);
                    host.trace
                        .lock()
                        .unwrap()
                        .reservations
                        .insert(id, (key.clone(), prior));
                }
                let settle_offline = !sending && route == "source";
                if settle_offline {
                    host.enabled.store(false, Ordering::SeqCst);
                    let mut denied = authorized(&host, false);
                    denied
                        .resume_resident_journal(dir.join("journal"), 4 * 1024 * 1024)
                        .unwrap();
                    assert!(
                        denied
                            .load_bytecode_program(&bytes, SynchronousDurable)
                            .is_err()
                    );
                    assert!(host.trace.lock().unwrap().events.is_empty());
                    // Revoke even the original caller. A cleanup-only host
                    // has no grants, cannot dispatch, and has no live graph.
                    let cleaner = builder(&host, false).build().unwrap();
                    for _ in 0..2 {
                        cleaner
                            .finish_resident_journal_decisions(
                                product.artifact(),
                                dir.join("journal"),
                                4 * 1024 * 1024,
                            )
                            .unwrap();
                    }
                    assert!(host.trace.lock().unwrap().applied.is_empty());
                    host.enabled.store(true, Ordering::SeqCst);
                }
                let before = host.trace.lock().unwrap().events.clone();
                let mut rt = authorized(&host, false);
                rt.set_graph_optimizations(opt);
                rt.resume_resident_journal(dir.join("journal"), 4 * 1024 * 1024)
                    .unwrap();
                executor
                    .with(|| rt.load_bytecode_program(&bytes, SynchronousDurable))
                    .unwrap();
                assert_eq!(host.trace.lock().unwrap().events, before);
                let committed = sending || stop == "commit";
                assert_eq!(
                    rt.program_execution_info().resident_accepted_turns,
                    if committed { 2 } else { 1 }
                );
                if committed {
                    check(&rt, 8, 5);
                } else {
                    check(&rt, 7, 10);
                }
                executor.reset_stats();
                if !settle_offline {
                    assert!(executor.with(|| rt.step_active_program()).is_err());
                }
                if sending {
                    let pending = rt.pending_resident_delivery().unwrap();
                    assert_eq!(pending.id, id);
                    assert_eq!(pending.idempotency_key, key);
                    assert!(pending.uncertain);
                    assert_eq!(pending.attempts, 1);
                    host.enabled.store(false, Ordering::SeqCst);
                    assert!(rt.retry_resident_outbox().is_err());
                    assert_eq!(host.trace.lock().unwrap().query_count, 0);
                    host.enabled.store(true, Ordering::SeqCst);
                    if !dedup {
                        assert!(!rt.retry_resident_outbox().unwrap().is_empty());
                        assert_eq!(host.trace.lock().unwrap().first_attempts.len(), 1);
                        host.trace.lock().unwrap().proof = if stop == "first" {
                            mech_runtime::RuntimeDeliveryStatus::Delivered
                        } else {
                            mech_runtime::RuntimeDeliveryStatus::NotDelivered
                        };
                    }
                } else {
                    host.enabled.store(false, Ordering::SeqCst);
                    rt.recover_resident_participants().unwrap();
                    rt.recover_resident_participants().unwrap();
                    let expected = if committed {
                        RuntimeParticipantDecision::Commit
                    } else {
                        RuntimeParticipantDecision::Abort
                    };
                    if stop == "unstaged" {
                        assert_eq!(host.trace.lock().unwrap().events, ["absent"]);
                    } else {
                        assert_eq!(host.trace.lock().unwrap().resolved, [(id, expected)]);
                    }
                    host.enabled.store(true, Ordering::SeqCst);
                }
                assert!(rt.retry_resident_outbox().unwrap().is_empty());
                if dedup || stop == "inflight" {
                    assert_eq!(
                        host.trace.lock().unwrap().first_attempts,
                        [(id, key.clone()), (id, key)]
                    );
                }
                if committed {
                    assert_eq!(host.trace.lock().unwrap().applied, ["first", "last"]);
                    rt.select_callback("adjust", "main", "increment").unwrap();
                } else {
                    assert!(host.trace.lock().unwrap().applied.is_empty());
                }
                let delivered = host.trace.lock().unwrap().applied.clone();
                let drained = rt.drain_resident_evidence().unwrap();
                assert_eq!(drained.receipts.len(), if committed { 2 } else { 1 });
                drop(rt);
                let mut rt = authorized(&host, false);
                rt.set_graph_optimizations(opt);
                rt.resume_resident_journal(dir.join("journal"), 4 * 1024 * 1024)
                    .unwrap();
                executor
                    .with(|| rt.load_bytecode_program(&bytes, SynchronousDurable))
                    .unwrap();
                assert!(rt.pending_resident_delivery().is_none());
                assert_eq!(host.trace.lock().unwrap().applied, delivered);
                assert_eq!(
                    executor.stats().calls,
                    [0; 4],
                    "recovery must not rerun any turn"
                );
                executor.with(|| rt.step_active_program()).unwrap();
                let stats = executor.stats();
                assert_eq!(stats.calls, [1, 0, 0, 0]);
                assert_eq!(
                    stats.dispatched_lanes,
                    if executor.name() == "interpreter" {
                        0
                    } else {
                        1
                    }
                );
                eprintln!(
                    "restart {name} {route} {stop} adds=1 dispatch={} readbacks={}",
                    stats.dispatched_kernels, stats.device_readbacks
                );
                let evidence = rt.drain_resident_evidence().unwrap();
                assert_eq!(evidence.receipts.len(), 1);
                assert_eq!(evidence.receipts[0].0.get(), 3);
                assert_eq!(evidence.receipts[0].1.header.turn_id.get(), 3);
                if committed {
                    check(&rt, 9, 3);
                } else {
                    check(&rt, 8, 5);
                }
                drop(rt);
                fs::remove_dir_all(dir).unwrap();
            }
        }
    });
    fs::remove_dir_all(root).unwrap();
}

// A private path has one coordinator, one exact program and one decision.
// Loading a bad file must not fall back to initial publication.
#[test]
fn durable_admission_rejects_aliases_stale_and_damaged_images() {
    let root = temp("admission");
    let limit = 4 * 1024 * 1024;
    let host = install(Delivery::Retryable);
    let mut rt = authorized(&host, true);
    rt.create_resident_journal(&root, limit).unwrap();
    rt.load_source_program(PROGRAM, SynchronousDurable).unwrap();
    rt.step_active_program().unwrap();
    let prior = host.trace.lock().unwrap().events.clone();
    let denied = |source: &str, reason: &str, max: usize| {
        let mut second = authorized(&host, true);
        second.resume_resident_journal(&root, max).unwrap();
        let e = second
            .load_source_program(source, SynchronousDurable)
            .unwrap_err();
        assert!(e.kind_message().contains(reason), "{e:?}");
        assert!(second.pending_resident_delivery().is_none());
        assert_eq!(host.trace.lock().unwrap().events, prior);
    };
    denied(PROGRAM, "already in use", limit);
    check(&rt, 8, 5);
    drop(rt);
    denied(
        &PROGRAM.replace("progress += 0.5", "progress += 0.75"),
        "another program revision",
        limit,
    );
    denied(PROGRAM, "checksum", 128);
    let path = root.join("current");
    let contents = fs::read(&path).unwrap();
    fs::write(root.join("pending"), &contents).unwrap();
    let mut corrupt = contents.clone();
    *corrupt.last_mut().unwrap() ^= 1;
    fs::write(&path, &corrupt).unwrap();
    denied(PROGRAM, "checksum", limit);
    fs::remove_file(&path).unwrap();
    denied(PROGRAM, "No such file", limit);
    fs::write(&path, &contents).unwrap();
    let mut valid = authorized(&host, true);
    valid.resume_resident_journal(&root, limit).unwrap();
    valid
        .load_source_program(PROGRAM, SynchronousDurable)
        .unwrap();
    check(&valid, 8, 5);
    assert!(valid.step_active_program().is_err());
    check(&valid, 8, 5);
    assert_eq!(host.trace.lock().unwrap().events, prior);
    drop(valid);
    let mut retry = authorized(&host, true);
    retry.resume_resident_journal(&root, limit).unwrap();
    retry
        .load_source_program(PROGRAM, SynchronousDurable)
        .unwrap();
    check(&retry, 8, 5);
    let evidence = retry.drain_resident_evidence().unwrap();
    assert_eq!(evidence.receipts.len(), 3);
    assert!(evidence.receipts[2].1.header.failure.is_some());
    retry
        .select_callback("adjust", "main", "increment")
        .unwrap();
    retry.step_active_program().unwrap();
    check(&retry, 9, 3);
    drop(retry);
    fs::remove_dir_all(root).unwrap();
}

fn temp(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "mech-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn durable_participant_must_be_available_after_restart() {
    let dir = temp("volatile");
    let host = install(Delivery::Once);
    host.trace.lock().unwrap().session_only = true;
    let mut rt = authorized(&host, true);
    rt.create_resident_journal(&dir, 4 * 1024 * 1024).unwrap();
    let err = rt
        .load_source_program(PROGRAM, SynchronousDurable)
        .unwrap_err();
    assert!(
        err.kind_message()
            .contains("lacks durable decision recovery"),
        "{err:?}"
    );
    assert!(host.trace.lock().unwrap().events.is_empty());
    assert!(!dir.join("current").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn durable_image_overflow_cancels_before_publication() {
    // Fit the initial publication and cancellation record. A large staged
    // payload exceeds the journal budget alone, not the host outbox.
    let dir = temp("capacity");
    let host = install(Delivery::Retryable);
    let mut rt = authorized(&host, true);
    rt.create_resident_journal(&dir, 16384).unwrap();
    let source = PROGRAM.replace("\"first\"", &format!("\"{}\"", "a".repeat(20000)));
    rt.load_source_program(&source, SynchronousDurable).unwrap();
    let err = rt.step_active_program().unwrap_err();
    assert!(
        format!("{err:?}").contains("journal image limit exceeded"),
        "{err:?}"
    );
    check(&rt, 7, 10);
    let trace = host.trace.lock().unwrap();
    assert_eq!(trace.events.last().unwrap(), "abort");
    assert_eq!(trace.events.iter().filter(|x| *x == "abort").count(), 1);
    assert!(trace.applied.is_empty());
    drop(trace);
    drop(rt);
    let mut next = authorized(&host, true);
    next.resume_resident_journal(&dir, 16384).unwrap();
    next.load_source_program(&source, SynchronousDurable)
        .unwrap();
    check(&next, 7, 10);
    next.recover_resident_participants().unwrap();
    assert!(next.pending_resident_delivery().is_none());
    let trace = host.trace.lock().unwrap();
    assert_eq!(trace.events.iter().filter(|x| *x == "abort").count(), 1);
    assert!(trace.applied.is_empty());
    drop(trace);
    drop(next);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn durable_initial_publication_distinguishes_aborted_from_committed() {
    for aborted in [false, true] {
        let dir = temp("bootstrap");
        let host = install(Delivery::Retryable);
        {
            let mut trace = host.trace.lock().unwrap();
            trace.revoke_prepare = aborted;
            trace.interrupt_abort = aborted;
            trace.lose_ack = !aborted;
        }
        let limit = 4 * 1024 * 1024;
        let mut rt = authorized(&host, true);
        rt.create_resident_journal(&dir, limit).unwrap();
        let error = rt
            .load_source_program(BOOT, SynchronousDurable)
            .unwrap_err();
        let old = rt.program_execution_info().resident_accepted_turns;
        assert_eq!(old, u64::from(!aborted), "{error:?}");
        if aborted {
            assert_eq!(error.kind_name(), "ResidentExternalCleanupFailed");
        } else {
            assert!(rt.pending_resident_delivery().unwrap().uncertain);
        }
        drop(rt);
        {
            let mut trace = host.trace.lock().unwrap();
            trace.revoke_prepare = false;
            trace.proof = mech_runtime::RuntimeDeliveryStatus::Delivered;
        }
        host.enabled.store(true, Ordering::SeqCst);
        let product = builder(&host, true)
            .build_compiler()
            .unwrap()
            .compile_source_artifact(BOOT)
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        let mut fresh = authorized(&host, false);
        fresh.resume_resident_journal(&dir, limit).unwrap();
        fresh
            .load_bytecode_program(&bytes, SynchronousDurable)
            .unwrap();
        assert_eq!(fresh.program_execution_info().resident_accepted_turns, 1);
        if aborted {
            let trace = host.trace.lock().unwrap();
            assert_eq!(trace.resolved.len(), 1);
            assert_eq!(trace.resolved[0].1, RuntimeParticipantDecision::Abort);
        } else {
            assert_eq!(host.trace.lock().unwrap().applied, ["first"]);
            assert!(fresh.retry_resident_outbox().unwrap().is_empty());
        }
        let trace = host.trace.lock().unwrap();
        assert_eq!(trace.applied, ["first", "last"]);
        assert_eq!(trace.first_attempts.len(), 1);
        drop(trace);
        drop(fresh);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn durable_failed_selection_preserves_the_old_target() {
    let dir = temp("selector");
    let host = install(Delivery::Retryable);
    let mut rt = authorized(&host, true);
    rt.create_resident_journal(&dir, 4 * 1024 * 1024).unwrap();
    rt.load_source_program(PROGRAM, SynchronousDurable).unwrap();
    // Deny this save before the rename. The old target returns 10, and
    // the rejected one would return 11 and fail the integer store.
    let pending = dir.join("pending");
    fs::create_dir(&pending).unwrap();
    let before = fs::read(dir.join("current")).unwrap();
    assert!(rt.select_callback("adjust", "main", "increment").is_err());
    assert_eq!(fs::read(dir.join("current")).unwrap(), before);
    fs::remove_dir(pending).unwrap();
    rt.step_active_program().unwrap();
    check(&rt, 8, 5);
    assert_eq!(host.trace.lock().unwrap().applied, ["first", "last"]);
    drop(rt);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn durable_reopen_keeps_a_denied_dispatch_separate_from_uncertainty() {
    let host = install(Delivery::Retryable);
    let dir = temp("grant");
    let limit = 4 * 1024 * 1024;
    let mut rt = authorized(&host, true);
    rt.create_resident_journal(&dir, limit).unwrap();
    rt.load_source_program(PROGRAM, SynchronousDurable).unwrap();
    host.trace.lock().unwrap().race_publication = true;
    let err = rt.step_active_program().unwrap_err();
    assert!(
        format!("{err:?}").contains("accepted-with-delivery-failures"),
        "{err:?}"
    );
    check(&rt, 8, 5);
    let first = rt.pending_resident_delivery().unwrap().id;
    drop(rt);
    assert!(host.trace.lock().unwrap().applied.is_empty());
    let mut denied = authorized(&host, true);
    denied.resume_resident_journal(&dir, limit).unwrap();
    assert!(
        denied
            .load_source_program(PROGRAM, SynchronousDurable)
            .is_err()
    );
    assert!(host.trace.lock().unwrap().applied.is_empty());
    drop(denied);
    host.enabled.store(true, Ordering::SeqCst);
    let mut rt = authorized(&host, true);
    rt.resume_resident_journal(&dir, limit).unwrap();
    rt.load_source_program(PROGRAM, SynchronousDurable).unwrap();
    let pending = rt.pending_resident_delivery().unwrap();
    assert_eq!(pending.id, first);
    assert_eq!(
        pending.last_failure,
        Some(mech_runtime::RuntimeEffectFailurePhase::Authorize)
    );
    assert!(!pending.uncertain);
    assert_eq!(pending.attempts, 0);
    assert!(rt.retry_resident_outbox().unwrap().is_empty());
    assert_eq!(host.trace.lock().unwrap().applied, ["first", "last"]);
    assert_eq!(host.trace.lock().unwrap().query_count, 0);
    check(&rt, 8, 5);
    drop(rt);
    fs::remove_dir_all(dir).unwrap();
}
