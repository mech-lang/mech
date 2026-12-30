//! A selected callback changes the denominator while its shape stays fixed.
//! A failed quotient must keep the first write private and skip the second.
use super::*;
use mech_core::{ValueDataDraft as Data, snapshot::F64Bits};

const SOURCE: &str = r#"+> @out := cli/stdout
safe(x<f64>) => <[f64]:1,3> := [3 1 -1].
both(x<f64>) => <[f64]:1,3> := [3 0.5 0].
zero(x<f64>) => <[f64]:1,3> := [3 0 0.5].
<+ safe
<+ both
<+ zero
~pick<f64 => [f64]:1,3> := safe
~v<[f64]:1,3> := [1 1e308 0]
~> tick {
  @out/line <- "start"
  v = v / pick(0.0)
  @out/line <- "done"
}
v"#;

fn row(first: f64, last: f64) -> Data {
    Data::Matrix(
        [first, 1e308, last]
            .into_iter()
            .map(|n| Data::F64(F64Bits::from_f64(n)))
            .collect(),
    )
}

#[test]
fn selected_quotient_retains_state_and_orders_writes() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let ex = GraphNumericBackend::new(
            Some(Box::new(mech_engine::resident::ResidentBackend::default())),
            opt.lanes,
            opt.lanes,
        );
        scheduled_writes(&ex, opt);
    }
}

pub(crate) fn scheduled_writes(ex: &GraphNumericBackend, opt: Optimizations) {
    writer_routes(ex, opt, SOURCE, true, |rt, sink, _| {
        let schedule = |failed: bool| {
            let stats = ex.stats();
            assert_eq!(stats.calls[3], 1, "{stats:?}");
            assert_eq!(
                stats.hoisted_lanes,
                if opt.lanes { 2 } else { 0 },
                "{stats:?}"
            );
            assert_eq!(
                stats.binary_plans,
                if opt.lanes {
                    1
                } else if failed {
                    2
                } else {
                    3
                },
                "{stats:?}"
            );
        };
        ex.reset_stats();
        rt.step_active_program().unwrap();
        schedule(false);
        let first = rt.root_symbol_value("v").unwrap();
        assert_eq!(
            first.value().canonical_data_draft().unwrap(),
            row(1.0 / 3.0, -0.0)
        );
        assert_eq!(sink.0.lock().unwrap().concat(), "start\ndone\n");
        for selected in ["both", "zero"] {
            rt.select_callback("pick", "main", selected).unwrap();
            for _ in 0..2 {
                ex.reset_stats();
                let error = rt.step_active_program().unwrap_err();
                assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
                let why = ex.take_error().expect("first arithmetic fault");
                let expected = match (selected, ex.name()) {
                    ("zero", _) => "division by zero",
                    ("both", "native") => "non-finite floating value",
                    _ => "floating overflow",
                };
                assert!(why.contains(expected), "{} {selected}: {why}", ex.name());
                if ex.name() == "native" {
                    assert!(why.ends_with("at element 2"), "{selected} {why}");
                }
                schedule(true);
                assert_eq!(rt.resident_staged_effect_count(), Some(1));
                assert_eq!(rt.root_symbol_value("v").unwrap(), first);
                assert_eq!(sink.0.lock().unwrap().concat(), "start\ndone\n");
            }
        }
        rt.select_callback("pick", "main", "safe").unwrap();
        ex.reset_stats();
        rt.step_active_program().unwrap();
        schedule(false);
        assert_eq!(
            rt.root_symbol_value("v")
                .unwrap()
                .value()
                .canonical_data_draft()
                .unwrap(),
            row((1.0 / 3.0) / 3.0, 0.0)
        );
        assert_eq!(
            first.value().canonical_data_draft().unwrap(),
            row(1.0 / 3.0, -0.0)
        );
        assert_eq!(
            sink.0.lock().unwrap().concat(),
            "start\ndone\nstart\ndone\n"
        );
    });
}

#[test]
fn staged_lines_follow_the_match_subject_guard_and_saved_selector() {
    crate::each_recovery_executor(|ex, opt| {
        let program = r#"+> @out := cli/stdout
increment(x<u64>) => <u64> := x + 1u64.
double(x<u64>) => <u64> := x * 2u64.
zero(n<f64>) => <f64> := 0.0.
two(n<f64>) => <f64> := 2.0.
<+ zero
<+ two
describe(x<u64>, previous<u64>) => <string>
  ├ (2u64, *) => "two"
  ├ (*, *) if x == previous => "same"
  ├ (*, *) if previous == 2u64 => "advanced"
  └ (*, *) => "doubled".
~step<u64 => u64> := increment
~factor<f64 => f64> := zero
~count<u64> := 2
~distance<m> := 20
~> tick {
  old := count
  saved := step
  step = double
  @out/line <- describe(count, old)
  count = saved(count)
  @out/line <- describe(count, old)
  distance /= factor(0.0)
  @out/line <- "done"
}
count"#;
        writer_routes(ex, opt, program, true, |rt, sink, _| {
            let check = |rt: &mech_runtime::MechRuntime, n: u64, d: f64, lines: &str| {
                assert_eq!(
                    rt.program_output_value()
                        .unwrap()
                        .unwrap()
                        .value()
                        .canonical_data_draft()
                        .unwrap(),
                    Data::U64(n)
                );
                assert_eq!(
                    rt.root_symbol_value("distance")
                        .unwrap()
                        .value()
                        .canonical_data_draft()
                        .unwrap(),
                    Data::F64(F64Bits::from_f64(d))
                );
                assert_eq!(sink.0.lock().unwrap().concat(), lines);
            };
            let prefix = "two\nadvanced\ndone\n";
            let all = "two\nadvanced\ndone\nsame\ndoubled\ndone\n";
            // Abort after both descriptions and both edits. The first
            // successful attempt must still call increment, then commit
            // the replacement for the next turn.
            for (n, d, lines, next, delivered) in
                [(2, 20., "", 3, prefix), (3, 10., prefix, 6, all)]
            {
                rt.select_callback("factor", "main", "zero").unwrap();
                let accepted = rt.program_execution_info().resident_accepted_turns;
                for _ in 0..2 {
                    ex.reset_stats();
                    let err = rt.step_active_program().expect_err("division by zero");
                    assert!(err.kind_message().contains("Arithmetic"), "{err:?}");
                    assert_eq!(ex.stats().calls[3], 1);
                    assert_eq!(rt.resident_staged_effect_count(), Some(2));
                    assert_eq!(
                        rt.program_execution_info().resident_accepted_turns,
                        accepted
                    );
                    check(rt, n, d, lines);
                }
                rt.select_callback("factor", "main", "two").unwrap();
                rt.step_active_program().unwrap();
                check(rt, next, d / 2.0, delivered);
            }
        });
    });
}

/// One 3x1 binary64 addition at identical representations and scales.
/// Compare work as well as results. An executor's wall time is not semantic.
#[test]
fn matching_unit_columns_share_dispatch_failure_and_retry() {
    let program = r#"+> @out := cli/stdout
step(x<f64>) => <[KIND]:3,1> := [4;5;0].
bad(x<f64>) => <[KIND]:3,1> := [4;5;1e308].
reset(x<f64>) => <[KIND]:3,1> := [4;5;-1e308].
<+ step
<+ bad
<+ reset
~pick<f64 => [KIND]:3,1> := step
~a<[KIND]:3,1> := [1;2;1e308]
~> tick {
  @out/line <- "start"
  a = a + pick(0.0)
  @out/line <- "done"
}
a"#;
    crate::each_recovery_executor(|ex, opt| {
        let run = |kind: &str| {
            let source = program.replace("KIND", kind);
            let trace = std::cell::RefCell::new(Vec::new());
            writer_routes(ex, opt, &source, true, |rt, sink, _| {
                let column = |a, b, c| {
                    Data::Matrix(
                        [a, b, c]
                            .into_iter()
                            .map(|x| Data::F64(F64Bits::from_f64(x)))
                            .collect(),
                    )
                };
                let initial = column(5., 7., 1e308);
                let mut accepted = rt.program_execution_info().resident_accepted_turns;
                let mut rejected = rt.program_execution_info().resident_rejected_turns;
                let mut lines = String::new();
                for which in ["step", "bad", "bad", "reset"] {
                    rt.select_callback("pick", "main", which).unwrap();
                    ex.reset_stats();
                    let result = rt.step_active_program();
                    let mut stats = ex.stats();
                    assert_eq!(stats.calls, [1, 0, 0, 0], "{stats:?}");
                    assert_eq!(stats.binary_plans, if opt.lanes { 1 } else { 3 });
                    let fault = if which == "bad" {
                        rejected += 1;
                        let error = result.expect_err("third lane overflows");
                        assert!(error.kind_message().contains("Arithmetic"), "{error:?}");
                        assert_eq!(rt.resident_staged_effect_count(), Some(1));
                        let fault = ex.take_error().expect("numeric error");
                        if ex.name() == "native" {
                            assert!(fault.ends_with("at element 3"), "{fault}");
                        }
                        Some(fault)
                    } else {
                        result.unwrap();
                        accepted += 1;
                        lines.push_str("start\ndone\n");
                        if ex.name() == "interpreter" {
                            assert_eq!((stats.host_lanes, stats.dispatched_lanes), (3, 0));
                        } else {
                            assert_eq!((stats.host_lanes, stats.dispatched_lanes), (0, 3));
                            assert_eq!(stats.dispatched_kernels, stats.binary_plans);
                        }
                        assert_eq!(
                            stats.device_readbacks,
                            if ex.name() == "gpu" {
                                stats.binary_plans
                            } else {
                                0
                            }
                        );
                        None
                    };
                    assert_eq!(
                        rt.program_execution_info().resident_accepted_turns,
                        accepted
                    );
                    assert_eq!(
                        rt.program_execution_info().resident_rejected_turns,
                        rejected
                    );
                    assert_eq!(sink.0.lock().unwrap().concat(), lines);
                    let value = rt
                        .program_output_value()
                        .unwrap()
                        .unwrap()
                        .value()
                        .canonical_data_draft()
                        .unwrap();
                    assert_eq!(
                        value,
                        if which == "reset" {
                            column(9., 12., 0.)
                        } else {
                            initial.clone()
                        }
                    );
                    stats.device_dispatch_time = Default::default();
                    stats.device_readback_time = Default::default();
                    trace.borrow_mut().push((stats, fault));
                }
            });
            trace.into_inner()
        };
        let plain = run("f64");
        assert_eq!(plain.len(), 12);
        for route in plain[4..].chunks_exact(4) {
            assert_eq!(route, &plain[..4], "{} {opt:?}", ex.name());
        }
        assert_eq!(plain, run("m"), "{} {opt:?}", ex.name());
    });
}

#[test]
fn temporal_resubmitted_fix_commits_and_delivers_once_after_abort() {
    use crate::parity::sample_feed::SampleFeed;
    const GPS: SampleFeed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["row"],
    };
    const PROGRAM: &str = r#"+> @out := cli/stdout
@feed := sensor://flight/events{:read(row<f64>)}
gps := @feed/row
<encoder!> ::= <{position<u64>, dictionary<[u8]>}>
push(e<encoder!>, x<m ~ :fresh(gps)>) => <encoder> :=
  encoder({position: e.position + 1u64, dictionary: e.dictionary}).
position(e<encoder>) => <u64> := e.position.
correct(x<m ~ :fresh(gps)>, bias<m ~ :constant>) => <m ~ :fresh(gps)> := x + bias.
ok(x<f64>) => <f64> := 2.0.
fail(x<f64>) => <f64> := 0.0.
<+ ok
<+ fail
~scale<f64 => f64> := ok
~fix<m> := 0
~owner<encoder> := encoder({position: 0u64, dictionary: [1u8 2u8]})
~rate<f64> := 0
~> gps {
  raw := gps
  distance := raw * 1<m>
  owner = push(owner, distance)
  fix = correct(distance, 1<m>)
  @out/line <- "fix"
  rate = raw / scale(raw)
  @out/line <- "rate"
}
(fix, position(owner), rate)
"#;
    crate::each_recovery_executor(|ex, opt| {
        writer_routes_in(
            ex,
            opt,
            PROGRAM,
            true,
            |sink, sources| GPS.install(builder(sink, sources)),
            |rt| GPS.grant(rt),
            |rt, sink, enabled| {
                let read = |rt: &mech_runtime::MechRuntime| {
                    rt.program_output_value()
                        .unwrap()
                        .unwrap()
                        .value()
                        .canonical_data_draft()
                        .unwrap()
                };
                let f = |v| Data::F64(F64Bits::from_f64(v));
                let lines = || sink.0.lock().unwrap().concat();
                let send = |rt: &mut mech_runtime::MechRuntime, x, n| {
                    GPS.submit_versioned(rt, [("row", x)], Some(("row", n)))
                        .unwrap();
                    rt.drain_host_inputs(1)
                };
                send(rt, 4., 1).unwrap();
                let prior = read(rt);
                assert_eq!(
                    prior,
                    Data::Tuple(vec![f(5.0), Data::U64(1), f(2.0)].into())
                );
                assert_eq!(lines(), "fix\nrate\n");

                rt.select_callback("scale", "main", "fail").unwrap();
                let error = send(rt, 10., 2).unwrap_err();
                assert!(error.kind_message().contains("Arithmetic"), "{error:?}");
                assert!(ex.take_error().unwrap().contains("division by zero"));
                assert_eq!(rt.resident_staged_effect_count(), Some(1));
                assert_eq!(read(rt), prior);
                assert_eq!(lines(), "fix\nrate\n");

                rt.select_callback("scale", "main", "ok").unwrap();
                send(rt, 10., 2).unwrap();
                assert_eq!(
                    read(rt),
                    Data::Tuple(vec![f(11.0), Data::U64(2), f(5.0)].into())
                );
                assert_eq!(lines(), "fix\nrate\nfix\nrate\n");
                assert_eq!(rt.resident_production_probe().live_sample_checks, 3);
                let evidence = rt.drain_resident_evidence().unwrap();
                let batches = &evidence.input_batches;
                assert_eq!(batches.len(), 3);
                assert!(batches.iter().all(|(_, batch)| batch.facts.len() == 1));
                let failed = &batches[1].1.facts[0];
                let retry = &batches[2].1.facts[0];
                assert_eq!(failed.payload_hash, retry.payload_hash);
                assert_ne!(failed.sequence, retry.sequence);
                assert_eq!(failed.sample_version.unwrap().get(), 2);
                assert_eq!(failed.sample_version, retry.sample_version);
                assert!(failed.trigger && retry.trigger);
                assert_eq!(evidence.receipts.len(), 3);
                let receipts = &evidence.receipts;
                assert!(receipts[1].1.header.failure.is_some());
                assert!(receipts[2].1.header.failure.is_none());
                let last = read(rt);
                let stale = send(rt, 10., 2).unwrap_err();
                assert!(stale.kind_message().contains(":fresh(gps)"), "{stale:?}");
                assert_eq!(read(rt), last);
                assert_eq!(lines(), "fix\nrate\nfix\nrate\n");

                GPS.submit_versioned(rt, [("row", 12.)], Some(("row", 3)))
                    .unwrap();
                enabled.store(false, Ordering::SeqCst);
                let err = rt.drain_host_inputs(1).unwrap_err();
                let why = format!("{err:?}").to_lowercase();
                assert!(
                    why.contains("capability") || why.contains("authority"),
                    "{why}"
                );
                assert_eq!(read(rt), last);
                assert_eq!(lines(), "fix\nrate\nfix\nrate\n");
                enabled.store(true, Ordering::SeqCst);
                assert_eq!(rt.drain_host_inputs(1).unwrap().len(), 1);
                assert_eq!(
                    read(rt),
                    Data::Tuple(vec![f(13.), Data::U64(3), f(6.)].into())
                );
                assert_eq!(lines(), "fix\nrate\nfix\nrate\nfix\nrate\n");
            },
        )
    });
}
