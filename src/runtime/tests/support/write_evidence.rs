//! The write budget counts evaluation occurrences, not unique permissions.
use super::*;
use mech_engine::draft16::{Bound, Interface, Module};

#[test]
fn repeated_sends_keep_both_write_locations() {
    let declarations = CLIENT.split_once("~slot").unwrap().0;
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let error = refused(&format!("{declarations}wrong<limited> := twice"), opt);
        assert!(
            error.contains("write limit 1 exceeded") && error.contains("bound 2"),
            "{error}"
        );
        assert!(
            error.contains("send @o/line at line 5") && error.contains("send @o/line at line 6"),
            "{error}"
        );
    }
}

#[test]
fn write_diagnostic_keeps_guard_prefix_and_argument_order() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let reject = |target| refused(&format!("{BRANCHES}bad<limited> := {target}"), opt);
        let error = reject("choose");
        assert!(
            error.contains("write limit 1 exceeded") && error.contains("bound 2"),
            "{error}"
        );
        let (before, after) = error
            .split_once("call check")
            .unwrap_or_else(|| panic!("{error}"));
        assert!(
            !before.contains("call log") && after.contains("call log"),
            "{error}"
        );
        let nested = reject("nested");
        let columns = nested
            .split("call log at line 3, byte ")
            .skip(1)
            .map(|position| {
                position
                    .split(|c: char| !c.is_ascii_digit())
                    .next()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap()
            })
            .collect::<Vec<_>>();
        assert!(
            matches!(columns.as_slice(), [inner, outer] if inner > outer),
            "{nested}"
        );
        let either = refused(&format!("{BRANCHES}bad<no-writes(writer)> := either"), opt);
        assert!(
            either.contains("write limit 0 exceeded") && either.contains("bound 1"),
            "{either}"
        );
        assert_eq!(either.matches("call log").count(), 1, "{either}");
    }
}

#[test]
fn widened_writer_diagnostic_uses_the_advertised_contract() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let error = refused(
            &format!("{BRANCHES}open<writer> := log\nbad<limited> := open"),
            opt,
        );
        assert!(
            error.contains("write limit 1 exceeded") && error.contains("bound unknown"),
            "{error}"
        );
        assert!(
            error.contains("open")
                && error.contains(":write(line)")
                && !error.contains("relay/log"),
            "{error}"
        );
    }
}

const CYCLE: &str = r#"+> relay/{<logger>, <quiet>, <limited>, <writer>, log}
pure(@o<logger>, s<string>) => <string>
  ├ (*, "done") => s
  └ (*, *) => back(@o, "done").
back(@o<logger>, s<string>) => <string> := pure(@o, s).
loud(@o<logger>, s<string>) => <string>
  ├ (*, "done") => log(@o, s)
  └ (*, *) => again(@o, "done").
again(@o<logger>, s<string>) => <string> := loud(@o, s).
shallow(@o<logger>, s<string>) => <string> := again(@o, "done").
<+ pure
<+ back
<+ loud
<+ again
<+ shallow
"#;

#[test]
fn recursive_write_bounds_survive_exports_and_constant_arguments() {
    let interface = |p: &Module| Interface::decode(&p.interface().encode().unwrap()).unwrap();
    let relay = interface(&Module::compile("relay", RELAY, &[]).unwrap());
    let cycle = interface(&Module::compile("cycle", CYCLE, &[relay.clone()]).unwrap());
    for target in ["pure", "back", "loud", "again", "shallow"] {
        let silent = matches!(target, "pure" | "back");
        let expected = if silent { Bound::ZERO } else { Bound::Unknown };
        assert_eq!(cycle.function(target).unwrap().summary.writes, expected);
        let signature = |limit| {
            format!(
                "+> relay/{{<quiet>, <writer>, <limited>}}\n+> cycle/{{{target}}}\nslot<{limit}> := {target}"
            )
        };
        let client =
            |limit| Module::compile("client", &signature(limit), &[relay.clone(), cycle.clone()]);
        client("writer").unwrap();
        if silent {
            client("quiet").unwrap();
        } else {
            let err = client("limited").unwrap_err();
            assert!(
                err.contains("write limit 1 exceeded") && err.contains("bound unknown"),
                "{err}"
            );
            for opt in [Optimizations::NONE, Optimizations::ALL] {
                let error = refused(
                    &format!("{CYCLE}bad<writes-at-most(writer, 1000)> := {target}"),
                    opt,
                );
                assert!(
                    error.contains("write limit 1000 exceeded") && error.contains("bound unknown"),
                    "{error}"
                );
            }
        }
    }
}

pub(crate) fn check(executor: &GraphNumericBackend, options: Optimizations) {
    let source = format!(
        r#"{CYCLE}+> @out := cli/stdout
slot<quiet> := pure
slot(@out, "begin")"#
    );
    writer_routes(executor, options, &source, false, |rt, sink, _| {
        assert_eq!(
            rt.program_output_value()
                .unwrap()
                .unwrap()
                .value()
                .canonical_data_draft()
                .unwrap(),
            mech_core::ValueDataDraft::String("done".into())
        );
        assert!(sink.0.lock().unwrap().is_empty());
    });
    let live = format!(
        r#"{CYCLE}+> @out := cli/stdout
identity(@o<logger>, s<string>) => <string> := s.
<+ identity
~slot<quiet> := identity
~saved<string> := "initial"
~> tick {{ saved = slot(@out, "begin") }}
saved"#
    );
    writer_routes(executor, options, &live, false, |rt, sink, _| {
        for (target, allowed, expected) in [
            ("pure", true, "done"),
            ("loud", false, "done"),
            ("back", true, "done"),
            ("identity", true, "begin"),
        ] {
            assert_eq!(rt.select_callback("slot", "main", target).is_ok(), allowed);
            rt.step_active_program().unwrap();
            assert_eq!(
                rt.root_symbol_value("saved")
                    .unwrap()
                    .value()
                    .canonical_data_draft()
                    .unwrap(),
                mech_core::ValueDataDraft::String(expected.into())
            );
            assert!(sink.0.lock().unwrap().is_empty());
        }
    });
}

#[test]
fn quiet_recursion_keeps_authority_out_of_the_call_frame() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let executor = GraphNumericBackend::new(None, opt.lanes, opt.lanes);
        check(&executor, opt);
    }
}

const CHOICE: &str = r#"+> relay/{<logger>, <writer>, <limited>, <quiet>, log}
+> @out := cli/stdout
echo(@o<logger>, s<string>) => <string> := s.
choose(@o<logger>, s<string>) => <string>
  ├ (*, "silent") => echo(@o, s)
  └ (*, *) => log(@o, s).
<+ choose
"#;

/// The arms have different grants and write bounds. Keep their union for
/// admission and their maximum for the count, even at a silent call site.
#[test]
fn closed_choice_checks_all_arms_before_the_selected_call() {
    let iface = |module: Module| Interface::decode(&module.interface().encode().unwrap()).unwrap();
    let relay = iface(Module::compile("relay", RELAY, &[]).unwrap());
    let client = iface(Module::compile("client", CHOICE, &[relay]).unwrap());
    let summary = &client.function("choose").unwrap().summary;
    assert_eq!(summary.writes, Bound::Finite(1));
    assert_eq!(summary.requires.len(), 1);
    assert_eq!(summary.requires[0].input, 0);
    assert_eq!(summary.requires[0].access.path, "line");
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        rejected_write_limit(&format!("{CHOICE}wrong<quiet> := choose"), opt, 0, 1);
        for target in ["choose", "admitted"] {
            assert_compile_diagnostic(
                &format!(
                    "{CHOICE}admitted<limited> := choose\nout := [{target}(@out, item) | item <- [\"silent\"]]"
                ),
                opt,
                &["external writes forbidden in a comprehension"],
            );
        }
        choice(&GraphNumericBackend::new(None, opt.lanes, opt.lanes), opt);
    }
}

pub(crate) fn choice(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = format!(
        r#"{CHOICE}admitted<limited> := choose
first := admitted(@out, "silent")
second := admitted(@out, "hello")
first"#
    );
    writer_routes(ex, opt, &source, true, |rt, sink, _| {
        assert_eq!(sink.0.lock().unwrap().concat(), "hello\n");
        assert_eq!(
            rt.program_output_value()
                .unwrap()
                .unwrap()
                .value()
                .canonical_data_draft()
                .unwrap(),
            mech_core::ValueDataDraft::String("silent".into())
        );
        assert_eq!(
            rt.drain_resident_evidence().unwrap().receipts[0]
                .1
                .body
                .effect_count,
            1
        );
    });
}

// An effect at the index makes the number and order of evaluations
// observable even if the arithmetic or the final store fails.
#[test]
fn indexed_quantity_assignment_evaluates_one_target_and_stops_at_the_first_error() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let ex = GraphNumericBackend::new(None, opt.lanes, opt.lanes);
        checked_target(&ex, opt);
    }
}

pub(crate) fn checked_target(ex: &GraphNumericBackend, opt: Optimizations) {
    for (update, bad, initial, valid) in [
        ("/=", 0, 6u32, 3),
        ("/=", 4, 6, 3),
        ("*=", 3, 2_000_000_000, 4_000_000_000),
    ] {
        let source = format!(
            r#"+> @out := cli/stdout
<logger> := <@{{:write(line<string>)}}>
pick(@o<logger>) => (i<u64>) :=
  @o/line <- "index"
  i := 2u64.
fail(x<u32>) => <u32> := {bad}u32.
two(x<u32>) => <u32> := 2u32.
<+ fail
<+ two
~operand<u32 => u32> := fail
~d<[m_u32]:1,2> := [7 {initial}]
~> tick {{
  d[pick(@out)] {update} operand(0u32)
  @out/line <- "after"
}}
d[2]"#
        );
        writer_routes(ex, opt, &source, true, |rt, sink, _| {
            let read = |rt: &mech_runtime::MechRuntime| {
                rt.program_output_value()
                    .unwrap()
                    .unwrap()
                    .value()
                    .canonical_data_draft()
                    .unwrap()
            };
            let row = rt.root_symbol_value("d").unwrap();
            for _ in 0..2 {
                let e = rt.step_active_program().unwrap_err();
                assert!(format!("{e:?}").contains("Arithmetic"), "{source}\n{e:?}");
                assert_eq!(rt.resident_staged_effect_count(), Some(1));
                assert!(sink.0.lock().unwrap().is_empty());
                assert_eq!(rt.root_symbol_value("d").unwrap(), row);
                assert_eq!(read(rt), mech_core::ValueDataDraft::U32(initial));
            }
            rt.select_callback("operand", "main", "two").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(read(rt), mech_core::ValueDataDraft::U32(valid));
            assert_eq!(sink.0.lock().unwrap().concat(), "index\nafter\n");
        });
    }
}

// One stage carries the previous result. A change to the linked callback
// must apply to all iterations without changing the public write contract.
#[test]
fn fixed_repetition_checks_the_contract_before_and_after_replacement() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let ex = GraphNumericBackend::new(None, opt.lanes, opt.lanes);
        repeated(&ex, opt);
    }
}

pub(super) const BATCH: &str = r#"+> relay/{<limited>, <logger>}
run(f<limited>, @dest<logger>, s<string>) => <string> := s |3> f(@dest, _).
<+ run"#;

pub(crate) fn repeated(ex: &GraphNumericBackend, opt: Optimizations) {
    let relay = Module::compile("relay", RELAY, &[]).unwrap();
    let interface = Interface::decode(&relay.interface().encode().unwrap()).unwrap();
    let producer = Module::compile("batch", BATCH, &[interface]).unwrap();
    let public = Interface::decode(&producer.interface().encode().unwrap()).unwrap();
    let summary = &public.function("run").unwrap().summary;
    assert_eq!(summary.writes, Bound::Finite(3));
    assert_eq!(summary.requires.len(), 1);
    assert_eq!(summary.requires[0].input, 1);
    assert_eq!(summary.requires[0].access.path, "line");
    for (imports, call) in [
        ("", r#""x" |3> slot(@out, _)"#),
        ("+> batch/{run}\n", r#"run(slot, @out, "x")"#),
    ] {
        let program = format!("{imports}{}", CLIENT.replace("slot(@out, \"x\")", call));
        writer_routes(ex, opt, &program, true, |rt, sink, _| {
            rt.step_active_program().unwrap();
            assert!(sink.0.lock().unwrap().is_empty());
            rt.select_callback("slot", "relay", "log").unwrap();
            assert!(rt.select_callback("slot", "main", "twice").is_err());
            rt.step_active_program().unwrap();
            assert_eq!(sink.0.lock().unwrap().concat(), "x\nx\nx\n");
            let receipts = rt.drain_resident_evidence().unwrap().receipts;
            assert_eq!(receipts.last().unwrap().1.body.effect_count, 3);
            rt.select_callback("slot", "main", "echo").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(sink.0.lock().unwrap().concat(), "x\nx\nx\n");
        });
    }
}

#[test]
fn fixed_repetition_distinguishes_zero_unknown_and_overflow() {
    let relay = Module::compile("relay", RELAY, &[]).unwrap();
    let iface = Interface::decode(&relay.interface().encode().unwrap()).unwrap();
    let source = r#"+> relay/{<writer>, <logger>, log}
twice(@o<logger>, s<string>) => <string> := log(@o, log(@o, s)).
six(@o<logger>, s<string>) => <string> := s |3> twice(@o, _).
unbounded(f<writer>, @o<logger>, s<string>) => <string> := s |3> f(@o, _).
none(f<writer>, @o<logger>, s<string>) => <string> := s |0> f(@o, _).
overflow(@o<logger>, s<string>) => <string> := s |18446744073709551615> twice(@o, _).
<+ six
<+ unbounded
<+ none
<+ overflow"#;
    let producer = Module::compile("batch", source, &[iface]).unwrap();
    let public = Interface::decode(&producer.interface().encode().unwrap()).unwrap();
    for (name, expected) in [
        ("six", Bound::Finite(6)),
        ("unbounded", Bound::Unknown),
        ("none", Bound::ZERO),
        ("overflow", Bound::Unknown),
    ] {
        let summary = &public.function(name).unwrap().summary;
        assert_eq!(summary.writes, expected, "{name}");
        assert_eq!(
            summary.requires.is_empty(),
            expected == Bound::ZERO,
            "{name}"
        );
    }
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        assert_compile_diagnostic(
            &format!("{source}\nbad<writes-at-most(writer, 5)> := six"),
            opt,
            &[
                "write limit 5 exceeded",
                "bound 6",
                "repeat twice at line 3",
            ],
        );
        assert_compile_diagnostic(
            &format!("{source}\nbad<writes-at-most(writer, 6)> := overflow"),
            opt,
            &["write limit 6 exceeded", "bound unknown"],
        );
    }
}

#[test]
fn fixed_repetition_reports_its_bound_at_the_loop() {
    let source = r#"+> relay/{<logger>, <writer>, log}
batch(@o<logger>, s<string>) => <string> := s |3> log(@o, _).
bad<writes-at-most(writer, 2)> := batch"#;
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        assert_compile_diagnostic(
            source,
            opt,
            &["write limit 2 exceeded", "bound 3", "repeat log at line 2"],
        );
    }
}

#[test]
fn fixed_repetition_rolls_back_earlier_iterations_before_retry() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let ex = GraphNumericBackend::new(None, opt.lanes, opt.lanes);
        repeated_failure(&ex, opt);
    }
}

pub(crate) fn repeated_failure(ex: &GraphNumericBackend, opt: Optimizations) {
    let program = r#"+> @out := cli/stdout
<logger> := <@{:write(line<string>)}>
<step> := <(logger, m_u32) => m_u32>
half(@o<logger>, d<m_u32>) => (out<m_u32>) :=
  @o/line <- "half"
  out := d / 2.
next(@o<logger>, d<m_u32>) => (out<m_u32>) :=
  @o/line <- "next"
  out := d + 1<m_u32>.
<+ half
<+ next
~slot<writes-at-most(step, 1)> := half
~d<m_u32> := 10
~> tick {
  d = d |3> slot(@out, _)
  @out/line <- "done"
}
d"#;
    writer_routes(ex, opt, program, true, |rt, sink, _| {
        let initial = rt.root_symbol_value("d").unwrap();
        for _ in 0..2 {
            let e = rt.step_active_program().unwrap_err();
            assert!(format!("{e:?}").contains("Arithmetic"), "{e:?}");
            assert_eq!(rt.resident_staged_effect_count(), Some(2));
            assert!(sink.0.lock().unwrap().is_empty());
            assert_eq!(rt.root_symbol_value("d").unwrap(), initial);
        }
        rt.select_callback("slot", "main", "next").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(sink.0.lock().unwrap().concat(), "next\nnext\nnext\ndone\n");
        assert_eq!(
            rt.program_output_value()
                .unwrap()
                .unwrap()
                .value()
                .canonical_data_draft()
                .unwrap(),
            mech_core::ValueDataDraft::U32(13)
        );
    });
}

#[test]
fn fixed_repetition_accounts_for_each_step_and_argument() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let ex = GraphNumericBackend::new(None, opt.lanes, opt.lanes);
        ordered_stage(&ex, opt);
    }
}

pub(crate) fn ordered_stage(ex: &GraphNumericBackend, opt: Optimizations) {
    let program = r#"+> @out := cli/stdout
<logger> := <@{:write(line<string>)}>
seed(@o<logger>) => (v<m>) :=
  @o/line <- "start"
  v := 1.
stride(@o<logger>) => (v<m>) :=
  @o/line <- "stride"
  v := 2.
step(@o<logger>, offset<m>, d<m>) => (v<m>) :=
  @o/line <- "step"
  v := d + offset.
~d<m> := 0
~> tick {
  d = seed(@out) |3> step(@out, stride(@out), _)
}
d"#;
    for (op, trips) in [("|3>", 3), ("|>", 1), ("|0>", 0)] {
        let source = program.replace("|3>", op);
        writer_routes(ex, opt, &source, true, |rt, sink, _| {
            ex.reset_stats();
            rt.step_active_program().unwrap();
            let stats = ex.stats();
            assert_eq!(
                sink.0.lock().unwrap().concat(),
                format!("start\n{}", "stride\nstep\n".repeat(trips)),
                "{op}"
            );
            let v = rt.program_output_value().unwrap().unwrap();
            assert_eq!(
                v.value().canonical_data_draft().unwrap(),
                mech_core::ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(
                    1. + 2. * trips as f64
                ))
            );
            assert_eq!(
                rt.drain_resident_evidence()
                    .unwrap()
                    .receipts
                    .last()
                    .unwrap()
                    .1
                    .body
                    .effect_count as usize,
                1 + 2 * trips
            );
            assert_eq!(stats.calls[0], trips);
            assert_eq!(stats.dispatched_lanes + stats.host_lanes, trips);
            assert_eq!(
                stats.dispatched_kernels,
                if ex.name() == "interpreter" { 0 } else { trips },
                "{stats:?}"
            );
            if trips == 3 {
                eprintln!(
                    "ordered_calls backend={} optimizations={opt:?} adds={} kernels={} host_lanes={} readbacks={}",
                    ex.name(),
                    stats.calls[0],
                    stats.dispatched_kernels,
                    stats.host_lanes,
                    stats.device_readbacks
                );
            }
            assert_eq!(
                stats.device_readbacks,
                if ex.name() == "gpu" { trips } else { 0 }
            );
        });
    }
}

#[test]
fn fixed_repetition_excludes_dormant_calls_and_refuses_effectful_elementwise_calls() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let ex = GraphNumericBackend::new(None, opt.lanes, opt.lanes);
        let program = "+> relay/{log}\n+> @out := cli/stdout\ns := \"x\" |0> log(@out, _)\ns";
        writer_routes(&ex, opt, program, false, |rt, sink, _| {
            assert!(sink.0.lock().unwrap().is_empty());
            assert_eq!(
                rt.program_output_value()
                    .unwrap()
                    .unwrap()
                    .value()
                    .canonical_data_draft()
                    .unwrap(),
                mech_core::ValueDataDraft::String("x".into())
            );
        });
        assert_compile_diagnostic(
            &program.replace("|0>", "|[1]>"),
            opt,
            &["elementwise iteration requires a pure callback"],
        );
    }
}

// A program that owns a lease also owns its close operation. Closing
// uses an ordinary consuming function and an explicit context. Runtime
// cancellation of the outbox is a different operation.
#[test]
fn explicit_cleanup_costs_a_write_even_when_the_turn_aborts() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        cleanup(&GraphNumericBackend::new(None, opt.lanes, opt.lanes), opt);
    }
}

pub(crate) fn cleanup(ex: &GraphNumericBackend, opt: Optimizations) {
    const CONTRACT: &str = r#"<logger> := <@{:write(line<string>)}>
<lease!> ::= <{serial<u64>}>
<renewal> := <(logger, lease!) => lease>
serial(t<lease>) => <u64> := t.serial.
close(@o<logger>, t<lease!>) => (n<u64>) :=
  @o/line <- "release"
  n := t.serial.
renew(@o<logger>, t<lease!>) => (s<lease>) :=
  @o/line <- "work"
  next := close(@o, t)
  s := lease({serial: next + 1u64}).
extra(@o<logger>, t<lease!>) => (s<lease>) :=
  @o/line <- "extra"
  s := renew(@o, t).
<+ <lease>
<+ <logger>
<+ close
<+ renew
<+ extra"#;
    let module = Module::compile("leases", CONTRACT, &[]).unwrap();
    let public = Interface::decode(&module.interface().encode().unwrap()).unwrap();
    for (name, count) in [("close", 1), ("renew", 2), ("extra", 3)] {
        let export = public.function(name).unwrap();
        assert_eq!(export.summary.writes, Bound::Finite(count));
        assert!(export.signature.inputs[1].consume);
    }
    assert_compile_diagnostic(
        &format!("{CONTRACT}\nbad<writes-at-most(renewal, 1)> := renew"),
        opt,
        &["write limit 1 exceeded", "bound 2", "call close"],
    );
    let program = format!(
        r#"+> @out := cli/stdout
{CONTRACT}
one(x<u32>) => <u32> := 1.
two(x<u32>) => <u32> := 2.
<+ one
<+ two
~divisor<u32 => u32> := two
~step<writes-at-most(renewal, 2)> := renew
~current<lease> := lease({{serial: 10u64}})
~d<m_u32> := 5
~> tick {{
  current = step(@out, current)
  d /= divisor(0u32)
}}
id := serial(current)
id"#
    );
    writer_routes(ex, opt, &program, true, |rt, sink, _| {
        assert!(rt.select_callback("step", "main", "extra").is_err());
        let verify = |rt: &mech_runtime::MechRuntime, id: u64, actions: &str| {
            assert!(rt.root_symbol_value("current").is_err());
            assert_eq!(
                rt.program_output_value()
                    .unwrap()
                    .unwrap()
                    .value()
                    .canonical_data_draft()
                    .unwrap(),
                mech_core::ValueDataDraft::U64(id)
            );
            assert_eq!(sink.0.lock().unwrap().concat(), actions);
        };
        verify(rt, 10, "");
        for _ in 0..2 {
            let failure = rt.step_active_program().expect_err("fractional store");
            assert!(format!("{failure:?}").contains("Arithmetic"), "{failure:?}");
            assert_eq!(rt.resident_staged_effect_count(), Some(2));
            verify(rt, 10, "");
        }
        rt.select_callback("divisor", "main", "one").unwrap();
        rt.step_active_program().unwrap();
        verify(rt, 11, "work\nrelease\n");
        assert_eq!(
            rt.drain_resident_evidence()
                .unwrap()
                .receipts
                .last()
                .unwrap()
                .1
                .body
                .effect_count,
            2
        );
    });
}

#[test]
fn guarded_records_keep_declared_fields_when_an_alternative_is_idle() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        guarded_product(&GraphNumericBackend::new(None, opt.lanes, opt.lanes), opt);
    }
}

pub(crate) fn guarded_product(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = r#"+> @out := cli/stdout
<logger> := <@{:write(line<string>)}>
<detail> := <{first<u8:1..10>, last<i16:-8..=-2>}>
<report> := <{info<detail>, item<i64?>}>
<item-kind> := <i64?>
<make> := <(logger, item-kind) => report>
accept(@o<logger>, x<i64?>) => (r<report>) :=
  @o/line <- "accept"
  r := {info: {first: 3, last: -4}, item: x}.
skip(@o<logger>, x<i64?>) => (r<report>) :=
  @o/line <- "skip"
  r := {info: {first: 5, last: -6}, item: _}.
<+ accept
<+ skip
~slot<writes-at-most(make, 1)> := accept
~r<report> := {info: {first: 1, last: -2}, item: _}
~> tick {
  r = slot(@out, 9i64)
}
r"#;
    for program in [
        source.to_owned(),
        source
            .replace("<item-kind> := <i64?>\n", "")
            .replace("logger, item-kind", "logger, i64?"),
    ] {
        writer_routes(ex, opt, &program, true, |rt, sink, _| {
            use mech_core::ValueDataDraft as D;
            let check = |rt: &mech_runtime::MechRuntime, a, b, item: Option<i64>| {
                let data = rt
                    .program_output_value()
                    .unwrap()
                    .unwrap()
                    .value()
                    .canonical_data_draft()
                    .unwrap();
                let field = |name: &str, value| mech_core::snapshot::NamedValueDraft {
                    name: name.to_owned(),
                    value,
                };
                assert_eq!(
                    data,
                    D::Record(Box::new([
                        field(
                            "info",
                            D::Record(Box::new([
                                field("first", D::U8(a)),
                                field("last", D::I16(b))
                            ]))
                        ),
                        field(
                            "item",
                            D::Option(mech_core::snapshot::OptionDraft {
                                present: item.is_some(),
                                value: item.map(|v| Box::new(D::I64(v)))
                            })
                        )
                    ]))
                );
            };
            check(rt, 1, -2, None);
            rt.step_active_program().unwrap();
            check(rt, 3, -4, Some(9));
            rt.select_callback("slot", "main", "skip").unwrap();
            rt.step_active_program().unwrap();
            check(rt, 5, -6, None);
            assert_eq!(sink.0.lock().unwrap().concat(), "accept\nskip\n");
        });
    }
}
