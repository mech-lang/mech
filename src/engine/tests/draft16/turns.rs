//! Compile the relay and its client separately. No checks in the client may
//! rely on seeing the relay implementation or on the installed provider.
#![cfg(all(feature = "compiler", feature = "serde", not(feature = "no_std")))]

use crate::draft16::{
    Bound, Capability, Delivery, Host, Interface, Module, Operation, Program, Recovery, State,
    Value,
};

const RELAY: &str = include_str!("../../../../examples/draft16/relay.mec");

const CLIENT: &str = include_str!("../../../../tests/fixtures/draft16/client.mec");

fn relay() -> Module {
    Module::compile("relay", RELAY, &[]).unwrap()
}

fn decoded(module: &Module) -> Interface {
    let bytes = module.interface().encode().unwrap();
    let interface = Interface::decode(&bytes).unwrap();
    assert_eq!(&interface, module.interface());
    interface
}

fn program(body: &str) -> Program {
    let provider = relay();
    let source = format!("{CLIENT}\n{body}");
    let client = Module::compile("client", &source, &[decoded(&provider)]).unwrap();
    let mut program = Program::default();
    program.link(provider).unwrap();
    program.link(client).unwrap();
    program
}

fn logger() -> Host<Value> {
    let mut host = Host::default();
    host.bind(
        "cli/stdout",
        "stdout",
        vec![Capability::write("line", "string")],
    )
    .unwrap();
    host
}

#[test]
fn decoded_signatures_preserve_counts_and_context_positions() {
    let interface = decoded(&relay());
    let client = Module::compile("client", CLIENT, &[interface]).unwrap();
    let exports = decoded(&client);
    for (name, expected) in [
        ("echo", Bound::ZERO),
        ("twice", Bound::Finite(2)),
        ("forward", Bound::Unknown),
        ("record-line", Bound::Finite(1)),
        ("observe", Bound::ZERO),
    ] {
        let summary = &exports.function(name).unwrap().summary;
        assert_eq!(summary.writes, expected, "{name}");
        if expected == Bound::ZERO {
            assert!(summary.requires.is_empty(), "{name}");
        } else {
            assert_eq!(summary.requires.len(), 1, "{name}");
            let req = &summary.requires[0];
            assert_eq!(req.input, usize::from(name != "twice"), "{name}");
            assert_eq!(req.access.operation, ":write");
            assert_eq!(req.access.path, "line");
            assert_eq!(req.recovery, Recovery::Deferred);
        }
    }
}

#[test]
fn installation_checks_all_nine_pairs_and_forgets_widened_promises() {
    let interface = decoded(&relay());
    for (slot, capacity) in [("observe", 0), ("record-line", 1), ("forward", 2)] {
        for (callback, count) in [("echo", 0), ("log", 1), ("twice", 2)] {
            let source = format!(
                r#"{CLIENT}
reply := {slot}({callback}, @out, "x")"#
            );
            let result = Module::compile("client", &source, std::slice::from_ref(&interface));
            assert_eq!(
                result.is_ok(),
                count <= capacity,
                "{slot}({callback}): {:?}",
                result.err()
            );
        }
    }
    let source = format!(
        r#"{CLIENT}
wide<writer> := echo
reply := record-line(wide, @out, "x")"#
    );
    assert!(Module::compile("client", &source, &[interface]).is_err());
}

#[test]
fn linking_rejects_replacement_with_different_write_evidence() {
    let client = Module::compile("client", CLIENT, &[decoded(&relay())]).unwrap();
    let changed = RELAY.replace("@o/line <- x", "@o/line <- x\n  @o/line <- x");
    let replacement = Module::compile("relay", &changed, &[]).unwrap();
    let mut program = Program::default();
    program.link(replacement).unwrap();
    assert!(program.link(client).is_err());

    let mut wire: serde_json::Value =
        serde_json::from_slice(&relay().interface().encode().unwrap()).unwrap();
    for field in ["writes", "requires"] {
        let mut broken = wire.clone();
        broken["values"]["log"]["Function"]["summary"]
            .as_object_mut()
            .unwrap()
            .remove(field);
        assert!(Interface::decode(&serde_json::to_vec(&broken).unwrap()).is_err());
    }
    let mut missing = wire.clone();
    missing["values"]["log"]["Function"]["summary"]["requires"] = serde_json::json!([]);
    assert!(Interface::decode(&serde_json::to_vec(&missing).unwrap()).is_err());
    wire["values"]["log"]["Function"]["summary"]["writes"]["Finite"] = 0.into();
    assert!(Interface::decode(&serde_json::to_vec(&wire).unwrap()).is_err());
}

#[test]
fn open_slot_needs_its_possible_grant_even_when_echo_is_installed() {
    let mut host = logger();
    let mut state = State::default();
    program(r#"reply := observe(echo, @out, "quiet")"#)
        .run("client", &mut host, &mut state)
        .unwrap();
    assert_eq!(state.get("reply").unwrap().text(), Some("quiet"));
    for slot in ["record-line", "forward"] {
        let run = program(&format!(r#"reply := {slot}(echo, @out, "replacement")"#));
        assert!(run.run("client", &mut host, &mut state).is_err());
        assert_eq!(state.get("reply").unwrap().text(), Some("quiet"));
        assert!(host.pending().is_empty());
    }

    // A zero contract still requires the provider to implement the typed view.
    for cap in [
        Capability::write("line", "u64"),
        Capability::read("line", "string"),
    ] {
        let mut wrong = Host::default();
        wrong.bind("cli/stdout", "stdout", vec![cap]).unwrap();
        assert!(
            program(r#"reply := observe(echo, @out, "x")"#)
                .run("client", &mut wrong, &mut state)
                .is_err()
        );
        assert!(wrong.pending().is_empty());
    }
}

#[test]
fn forwarding_preserves_all_sends_and_dispatch_denial_never_replays_a_turn() {
    let mut host = logger();
    host.grant("stdout", Operation::Write, "line", None)
        .unwrap();
    let mut state = State::default();
    program(
        r#"
record-line(log, @out, "first")
reply := forward(twice, @out, "x")
"#,
    )
    .run("client", &mut host, &mut state)
    .unwrap();
    assert_eq!(state.get("reply").unwrap().text(), Some("x"));
    assert_eq!(host.pending().len(), 3);
    host.revoke("stdout", Operation::Write, "line").unwrap();
    assert!(host.dispatch(|_| panic!()).is_err());
    host.grant("stdout", Operation::Write, "line", None)
        .unwrap();
    let mut lines = Vec::new();
    while host
        .dispatch(|intent| {
            lines.push(intent.payload.text().unwrap().to_owned());
            Delivery::Delivered
        })
        .unwrap()
        .is_some()
    {}
    assert_eq!(lines, ["first", "audit", "x"]);
    assert_eq!(state.get("reply").unwrap().text(), Some("x"));
}

#[test]
fn a_failed_read_discards_prior_writes_and_preserves_the_previous_state() {
    let mut host = logger();
    host.grant("stdout", Operation::Write, "line", None)
        .unwrap();
    host.bind("cli/args", "args", vec![Capability::read("*", "string")])
        .unwrap();
    host.grant("args", Operation::Read, "*", None).unwrap();
    let mut state = State::default();
    program(r#"reply := observe(echo, @out, "old")"#)
        .run("client", &mut host, &mut state)
        .unwrap();
    let next = program(
        r#"
+> @args := cli/args
forward(twice, @out, "new")
reply := @args/1
"#,
    );
    assert!(next.run("client", &mut host, &mut state).is_err());
    assert_eq!(state.get("reply").unwrap().text(), Some("old"));
    assert!(host.pending().is_empty());

    host.input("args", "1", "string", Value::string("new"))
        .unwrap();
    next.run("client", &mut host, &mut state).unwrap();
    assert_eq!(state.get("reply").unwrap().text(), Some("new"));
    assert_eq!(host.pending().len(), 2);
}

#[test]
fn views_narrow_on_segment_boundaries_and_outer_contexts_cannot_be_captured() {
    let views = r#"
@all := cli://cli/args{:read(*)}
@first := @all{:read(1)}
"#;
    Module::compile("good", &format!("{views}\narg := @first/1"), &[]).unwrap();
    for action in [
        "arg := @first/2",
        "arg := @first/10",
        "@back := @first{:read(*)}",
    ] {
        assert!(
            Module::compile("bad", &format!("{views}\n{action}"), &[]).is_err(),
            "{action}"
        );
    }

    let captured = format!(
        r#"{CLIENT}
illegal(s<string>) => (out<string>) :=
  @out/line <- s
  out := s.
"#
    );
    assert!(Module::compile("client", &captured, &[decoded(&relay())]).is_err());
}

#[test]
fn comprehensions_respect_the_advertised_callback_contract() {
    let interface = decoded(&relay());
    for slot in ["observe", "record-line", "forward"] {
        let source = format!(
            r#"{CLIENT}
answers := [{slot}(echo, @out, item) | item <- ["one" "two"]]"#
        );
        let result = Module::compile("client", &source, std::slice::from_ref(&interface));
        assert_eq!(
            result.is_ok(),
            slot == "observe",
            "{slot}: {:?}",
            result.err()
        );
    }
}

#[test]
fn argument_evaluation_and_failed_guards_each_count_once() {
    let source = format!(
        r#"{CLIENT}
nested(@dest<logger>, s<string>) => <string> := log(@dest, log(@dest, s)).
check(@dest<logger>, s<string>) => (b<bool>) :=
  @dest/line <- "guard"
  b := false.
choose(@dest<logger>, s<string>) => <string>
  ├ (*, *) if check(@dest, s) => s
  └ (*, *) => log(@dest, s).
<+ nested
<+ choose
reply := choose(@out, "x")
"#
    );
    let relay = relay();
    let client = Module::compile("client", &source, &[decoded(&relay)]).unwrap();
    for name in ["nested", "choose"] {
        assert_eq!(
            client.interface().function(name).unwrap().summary.writes,
            Bound::Finite(2),
            "{name}"
        );
    }
    let mut program = Program::default();
    program.link(relay).unwrap();
    program.link(client).unwrap();
    let mut host = logger();
    host.grant("stdout", Operation::Write, "line", None)
        .unwrap();
    program
        .run("client", &mut host, &mut State::default())
        .unwrap();
    let written = host
        .pending()
        .iter()
        .map(|intent| intent.payload.text().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(written, ["guard", "x"]);
}

#[test]
fn recursion_preserves_only_proven_zero_and_counting_never_wraps() {
    let source = format!(
        r#"{CLIENT}
pure(@dest<logger>, s<string>) => <string>
  ├ (*, "stop") => s
  └ (*, *) => pure(@dest, "stop").
recursive(@dest<logger>, s<string>) => <string>
  ├ (*, "stop") => log(@dest, s)
  └ (*, *) => recursive(@dest, "stop").
<+ pure
<+ recursive
"#
    );
    let interface = decoded(&relay());
    let client = Module::compile("client", &source, &[interface]).unwrap();
    assert_eq!(
        client.interface().function("pure").unwrap().summary.writes,
        Bound::ZERO
    );
    assert_eq!(
        client
            .interface()
            .function("recursive")
            .unwrap()
            .summary
            .writes,
        Bound::Unknown
    );

    let unit = Bound::Finite(1);
    assert_eq!(Bound::Finite(u64::MAX).sequence(unit), Bound::Unknown);
    assert_eq!(
        Bound::Finite(u64::MAX).times(Bound::Finite(2)),
        Bound::Unknown
    );
    assert_eq!(
        Bound::repetition(unit, unit, Bound::Finite(3), unit),
        Bound::Finite(8)
    );
    assert_eq!(
        Bound::repetition(Bound::ZERO, unit, Bound::ZERO, Bound::Unknown),
        unit
    );
    assert_eq!(
        Bound::repetition(unit, Bound::ZERO, Bound::Unknown, Bound::ZERO),
        unit
    );
}

#[test]
fn a_write_limit_does_not_reserve_payload_bytes_or_delivery_slots() {
    let mut host = logger();
    host.grant("stdout", Operation::Write, "line", None)
        .unwrap();
    let mut state = State::default();
    let run = program(r#"reply := record-line(log, @out, "four")"#);
    for (actions, bytes) in [(0, 4), (1, 3)] {
        host.set_budget(actions, bytes, |v| v.text().unwrap().len())
            .unwrap();
        assert!(run.run("client", &mut host, &mut state).is_err());
        assert!(state.get("reply").is_none());
        assert!(host.pending().is_empty());
    }
    host.set_budget(1, 4, |v| v.text().unwrap().len()).unwrap();
    run.run("client", &mut host, &mut state).unwrap();
    assert_eq!(host.pending_bytes(), Some(4));
    assert_eq!(state.get("reply").unwrap().text(), Some("four"));
}

#[test]
fn a_failed_replacement_preserves_the_previous_source_or_host_implementation() {
    use crate::draft16::SendIntent;
    let relay = relay();
    let api = decoded(&relay);
    let client = Module::compile(
        "client",
        &format!(
            r#"{CLIENT}
~slot<limited> := echo
~> tick {{
  slot(@out, "x")
}}"#
        ),
        std::slice::from_ref(&api),
    )
    .unwrap();
    let mut program = Program::default();
    let twice = decoded(&client).function("twice").unwrap().clone();
    program.link(relay).unwrap();
    program.link(client).unwrap();
    let mut host = logger();
    host.grant("stdout", Operation::Write, "line", None)
        .unwrap();
    let mut state = State::default();
    program.run("client", &mut host, &mut state).unwrap();
    program.replace(&mut state, "slot", "relay", "log").unwrap();
    assert!(
        program
            .replace(&mut state, "slot", "client", "twice")
            .is_err()
    );
    program
        .trigger("client", "tick", &mut host, &mut state)
        .unwrap();
    assert_eq!(host.pending()[0].payload.text(), Some("x"));
    assert!(
        program
            .replace_host(&mut state, "slot", twice, |_| panic!(
                "rejected before entry"
            ))
            .is_err()
    );
    let log = api.function("log").unwrap().clone();
    program
        .replace_host(&mut state, "slot", log, |args| {
            Ok((
                args[1].clone(),
                vec![SendIntent {
                    input: 0,
                    path: "line".into(),
                    payload: Value::string("host"),
                }],
            ))
        })
        .unwrap();
    program
        .trigger("client", "tick", &mut host, &mut state)
        .unwrap();
    assert_eq!(host.pending()[1].payload.text(), Some("host"));
}

#[test]
fn closed_initializer_reuse_preserves_rounding_and_ordered_actions() {
    let source = include_str!("../../../../examples/draft16/client.mec");
    let relay = relay();
    let client = Module::compile(
        "client",
        &format!(
            r#"{source}
direct<cm_f64> := 0.5<m_f64> + 1<ft_f64>
meters := 0.5<m_f64> + 1<ft_f64>
indirect<cm_f64> := meters
"#
        ),
        &[decoded(&relay)],
    )
    .unwrap();
    let mut program = Program::default();
    program.link(relay).unwrap();
    program.link(client).unwrap();
    for reuse in [false, true] {
        let mut host = logger();
        host.grant("stdout", Operation::Write, "line", None)
            .unwrap();
        let mut state = State::default();
        program
            .run_with_constant_reuse("client", &mut host, &mut state, reuse)
            .unwrap();
        let bits = |name| {
            state
                .get(name)
                .unwrap()
                .number()
                .unwrap()
                .as_f64()
                .unwrap()
                .to_bits()
        };
        assert_eq!(bits("direct"), 0x40541eb851eb851f);
        assert_eq!(bits("indirect"), 0x40541eb851eb851e);
        let lines = host
            .pending()
            .iter()
            .map(|i| i.payload.text().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(lines, ["hello", "audit", "x"]);
    }
}

const SENSORS: &str = include_str!("../../../../examples/draft16/sensors.mec");
const LINES: [&str; 8] = ["1", "2", "3", "4", "5", "6", "7", "8"];

fn sensor_program(source: &str, limited: bool) -> Program {
    let relay = relay();
    let api = decoded(&relay);
    let source = if limited {
        source.to_owned()
    } else {
        source.replace("<limited>", "<writer>")
    };
    let sensors = Module::compile("sensors", &source, std::slice::from_ref(&api)).unwrap();
    assert_eq!(
        sensors.handler_writes("tick"),
        Some(if limited {
            Bound::Finite(8)
        } else {
            Bound::Unknown
        })
    );
    let mut program = Program::default();
    program.link(relay).unwrap();
    program.link(sensors).unwrap();
    // Independently compiled replacement bodies are invisible to the handler.
    program
        .link(Module::compile("client", CLIENT, &[api]).unwrap())
        .unwrap();
    program
}

fn sensor_host() -> Host<Value> {
    let mut host = logger();
    host.grant("stdout", Operation::Write, "line", None)
        .unwrap();
    host.set_budget(8, 8, |v| v.text().unwrap().len()).unwrap();
    host
}

fn deliver_lines(host: &mut Host<Value>) -> Vec<String> {
    let mut lines = vec![];
    while host
        .dispatch(|action| {
            assert_eq!(action.resource, "stdout");
            assert_eq!(action.path, "line");
            assert_eq!(action.schema, "string");
            lines.push(action.payload.text().unwrap().to_owned());
            Delivery::Delivered
        })
        .unwrap()
        .is_some()
    {}
    assert_eq!(host.pending_bytes(), Some(0));
    lines
}

#[test]
fn sensor_ticks_reuse_storage_only_with_an_optimized_finite_contract() {
    for limited in [false, true] {
        let mut run = sensor_program(SENSORS, limited);
        for optimized in [false, true] {
            run.set_optimized(optimized);
            let mut host = sensor_host();
            let mut state = State::default();
            run.run("sensors", &mut host, &mut state).unwrap();
            for tick in 0..3 {
                run.trigger("sensors", "tick", &mut host, &mut state)
                    .unwrap();
                let stats = host.staging_stats();
                assert_eq!(stats.staged_actions, 8);
                if optimized && limited {
                    assert_eq!(stats.reserved_slots, 8);
                    assert_eq!(stats.capacity_growths, usize::from(tick == 0));
                    assert_eq!(stats.commit_moves, 0);
                } else {
                    // Recognizing the current implementation of an open
                    // slot cannot justify a finite reservation.
                    assert_eq!(stats.reserved_slots, 0);
                    assert!(stats.capacity_growths > 0);
                    assert_eq!(stats.commit_moves, 8);
                }
                assert_eq!(host.pending_bytes(), Some(8));
                assert_eq!(deliver_lines(&mut host), LINES);
            }
        }
    }
}

#[test]
fn sensor_budget_aborts_and_replacements_preserve_the_advertised_slot() {
    // Advance retained state before the first callback so rollback is visible.
    let source = SENSORS.replace("~> tick {", "~turns<u64> := 0\n~> tick {\n  turns += 1u64");
    let turns = |s: &State| s.get("turns").unwrap().number().unwrap().as_u64().unwrap();
    for limited in [false, true] {
        let mut run = sensor_program(&source, limited);
        for optimized in [false, true] {
            run.set_optimized(optimized);
            let mut host = sensor_host();
            let mut state = State::default();
            run.run("sensors", &mut host, &mut state).unwrap();
            for (actions, bytes, error) in [(8, 7, "byte budget"), (7, 8, "action budget")] {
                host.set_budget(actions, bytes, |v| v.text().unwrap().len())
                    .unwrap();
                let failure = run
                    .trigger("sensors", "tick", &mut host, &mut state)
                    .unwrap_err();
                assert!(failure.contains(error), "{failure}");
                let stats = host.staging_stats();
                assert_eq!(stats.staged_actions, 7);
                assert_eq!(stats.commit_moves, 0);
                assert_eq!(
                    stats.reserved_slots,
                    if optimized && limited && actions == 8 {
                        8
                    } else {
                        0
                    }
                );
                assert!(host.pending().is_empty());
                assert_eq!(host.pending_bytes(), Some(0));
                assert_eq!(turns(&state), 0);
            }

            host.set_budget(16, 48, |v| v.text().unwrap().len())
                .unwrap();
            run.trigger("sensors", "tick", &mut host, &mut state)
                .unwrap();
            assert_eq!(deliver_lines(&mut host), LINES);
            assert_eq!(turns(&state), 1);

            run.replace(&mut state, "status", "client", "echo").unwrap();
            let replacement = run.replace(&mut state, "status", "client", "twice");
            assert_eq!(replacement.is_err(), limited);
            run.trigger("sensors", "tick", &mut host, &mut state)
                .unwrap();
            assert_eq!(turns(&state), 2);
            let stats = host.staging_stats();
            assert_eq!(
                stats.reserved_slots,
                if optimized && limited { 8 } else { 0 }
            );
            if limited {
                // Rejected replacement leaves the silent implementation installed.
                assert_eq!(stats.staged_actions, 0);
                assert!(deliver_lines(&mut host).is_empty());
            } else {
                assert_eq!(stats.staged_actions, 16);
                assert_eq!(host.pending_bytes(), Some(48));
                let expected = LINES
                    .into_iter()
                    .flat_map(|line| ["audit", line])
                    .collect::<Vec<_>>();
                assert_eq!(deliver_lines(&mut host), expected);
            }
            run.replace(&mut state, "status", "relay", "log").unwrap();
            run.trigger("sensors", "tick", &mut host, &mut state)
                .unwrap();
            assert_eq!(turns(&state), 3);
            assert_eq!(deliver_lines(&mut host), LINES);
        }
    }
}

#[test]
fn dynamic_row_capacity_snapshot_and_abort_are_independent() {
    use crate::draft16::{Kind, Number, NumericKind, Optimizations, Repr, Size, provider_schema};
    let fixture = r#"
@feed := sensor://flight/events{:read(row<[u16]>), :read(elapsed<f64>)}
~current<[mm_u16]> := []
~prior<[mm_u16]> := []
~rate<f64> := 0
~> gps {
    raw := @feed/row
    prior = current
    current = [r * 1<mm_u16> | r <- raw, r <= 30000u16]
    rate = 1.0 / @feed/elapsed
}
~> edit {
    prior = current
    current[1] = 33<mm_u16>
    rate = 1.0 / @feed/elapsed
}
~> exact {
    pair<[u16]:1,2> := @feed/row
}
"#;
    let mut program = Program::default();
    program
        .link(Module::compile("rows", fixture, &[]).unwrap())
        .unwrap();
    let k = NumericKind::scalar(Repr::U16);
    let schema = provider_schema(&Kind::Matrix(Box::new(Kind::Numeric(k.clone())), vec![]));
    let mut host = Host::default();
    host.bind(
        "sensor://flight/events",
        "src",
        vec![
            Capability::read("row", &schema),
            Capability::read("elapsed", "f64"),
        ],
    )
    .unwrap();
    host.grant("src", Operation::Read, "*", None).unwrap();
    let sample = |host: &mut Host<Value>, readings: &[u16]| {
        let row = Value::numeric_row(
            k.clone(),
            readings.iter().copied().map(Number::from_u16).collect(),
        )
        .unwrap();
        host.input("src", "row", &schema, row).unwrap();
    };
    let interval = |host: &mut Host<Value>, x| {
        host.input(
            "src",
            "elapsed",
            "f64",
            Value::numeric(Number::from_f64(x).unwrap()),
        )
        .unwrap();
    };
    let row = |state: &State, slot| {
        let value = state.get(slot).unwrap();
        let values = value.items().unwrap();
        assert!(matches!(value.kind(), Kind::Matrix(_, axes)
            if axes == &[Size::Fixed(1), Size::Fixed(values.len() as u64)]));
        values
            .iter()
            .map(|v| v.number().unwrap().as_u64().unwrap())
            .collect::<Vec<_>>()
    };
    for history in [false, true] {
        for capacity in [false, true] {
            program.set_optimizations(Optimizations {
                history,
                capacity,
                ..Optimizations::NONE
            });
            let mut state = State::default();
            program.run("rows", &mut host, &mut state).unwrap();
            sample(&mut host, &[5, 6]);
            program
                .trigger("rows", "exact", &mut host, &mut state)
                .unwrap();
            interval(&mut host, 1.);
            sample(&mut host, &[15, 30001, 0, 30000]);
            assert!(
                program
                    .trigger("rows", "exact", &mut host, &mut state)
                    .unwrap_err()
                    .contains("shape mismatch")
            );
            program
                .trigger("rows", "gps", &mut host, &mut state)
                .unwrap();
            assert_eq!(row(&state, "current"), [15, 0, 30000]);
            let first = program.execution_stats();
            assert_eq!(first.filter_reserved, if capacity { 4 } else { 0 });
            assert_eq!(first.filter_emitted, 3);
            assert_eq!(first.filter_growths > 0, !capacity);

            // Hold a reader through a failed edit and a successful retry.
            let pinned = state.clone();
            interval(&mut host, 0.);
            assert!(
                program
                    .trigger("rows", "edit", &mut host, &mut state)
                    .is_err()
            );
            assert_eq!(row(&state, "current"), [15, 0, 30000]);
            assert!(row(&state, "prior").is_empty());
            let failed = program.execution_stats();
            assert_eq!(failed.history_shared, usize::from(history));
            assert_eq!(failed.history_copies, usize::from(!history));
            assert_eq!(failed.history_bytes_shared, if history { 6 } else { 0 });
            assert_eq!(failed.history_bytes_copied, if history { 0 } else { 6 });
            interval(&mut host, 1.);
            program
                .trigger("rows", "edit", &mut host, &mut state)
                .unwrap();
            assert_eq!(row(&state, "current"), [33, 0, 30000]);
            assert_eq!(row(&state, "prior"), [15, 0, 30000]);
            assert_eq!(row(&pinned, "current"), [15, 0, 30000]);

            // An unchanged input axis does not determine the fresh result.
            sample(&mut host, &[65535; 4]);
            program
                .trigger("rows", "gps", &mut host, &mut state)
                .unwrap();
            assert!(row(&state, "current").is_empty());
            assert_eq!(row(&state, "prior"), [33, 0, 30000]);
            assert_eq!(program.execution_stats().filter_emitted, 0);
            sample(&mut host, &[4; 4]);
            program
                .trigger("rows", "gps", &mut host, &mut state)
                .unwrap();
            assert_eq!(row(&state, "current"), [4; 4]);
            assert!(row(&state, "prior").is_empty());
            sample(&mut host, &[]);
            program
                .trigger("rows", "gps", &mut host, &mut state)
                .unwrap();
            assert!(row(&state, "current").is_empty());
            assert_eq!(row(&state, "prior"), [4; 4]);
        }
    }
    assert!(Value::numeric_row(k.clone(), vec![Number::unknown(k.clone())]).is_err());
    assert!(Value::numeric_row(k.clone(), vec![Number::from_f64(2.).unwrap()]).is_err());
    // A checked module can expose a symbolic row, but a provider must
    // supply an actual sample, including a concrete width.
    let reader = Module::compile(
        "reader",
        "@feed := sensor://flight/events{:read(row<[u16]>)}\nsample := @feed/row",
        &[],
    )
    .unwrap();
    let unresolved = reader.checked().get("sample").unwrap().clone();
    host.input("src", "row", &schema, unresolved).unwrap();
    let mut state = State::default();
    program.run("rows", &mut host, &mut state).unwrap();
    assert!(
        program
            .trigger("rows", "gps", &mut host, &mut state)
            .unwrap_err()
            .contains("invalid provider value")
    );
    assert!(
        Module::compile(
            "fixed",
            "~x<[u16]:1,2> := [1 2]\n~> tick { x = [1 2 3] }",
            &[]
        )
        .is_err()
    );
}

#[test]
fn folding_and_integer_unit_products_can_be_selected_independently() {
    use crate::draft16::Optimizations;
    let module = Module::compile(
        "units",
        r#"
width<u16> := 4
~scalar<u16> := 5
~sample<mm_u16> := 0
~> tick {
    sample = scalar * 1<mm_u16>
}
"#,
        &[],
    )
    .unwrap();
    let mut p = Program::default();
    p.link(module).unwrap();
    for folding in [false, true] {
        for tagging in [false, true] {
            p.set_optimizations(Optimizations {
                folding,
                tagging,
                ..Optimizations::NONE
            });
            let mut host = Host::default();
            let mut state = State::default();
            p.run("units", &mut host, &mut state).unwrap();
            assert_eq!(
                p.execution_stats().folded_initializers,
                usize::from(folding)
            );
            p.trigger("units", "tick", &mut host, &mut state).unwrap();
            let stats = p.execution_stats();
            assert_eq!(stats.tagged_products, usize::from(tagging));
            assert_eq!(stats.host_lanes, usize::from(!tagging));
            assert_eq!(
                state.get("sample").unwrap().number().unwrap().as_u64(),
                Some(5)
            );
        }
    }
}

#[test]
fn send_only_slots_reject_assignment_through_imports_aliases_and_replacement() {
    let writer = Module::compile(
        "writer",
        r#"
<logger> := <@{:write(line<string>)}>
assign(@o<logger>, s<string>) => (y<string>) :=
  @o/line = s
  y := s.
via(@o<logger>, s<string>) => <string> := assign(@o, s).
<+ assign
<+ via
"#,
        &[],
    )
    .unwrap();
    let api = decoded(&writer);
    for name in ["assign", "via"] {
        let requirement = &api.function(name).unwrap().summary.requires[0];
        assert!(requirement.assignment, "lost assignment in {name}");
    }
    let provider = relay();
    let imports = [decoded(&provider), api];
    let preamble =
        "+> relay/{<writer>, <limited>, log, emit}\n+> writer/{assign, via}\n+> @out := cli/stdout";
    for action in [
        r#"@out/line = "test""#,
        r#"assign(@out, "test")"#,
        r#"via(@out, "test")"#,
        r#"emit(assign, @out, "test")"#,
        "slot<writer> := assign",
        "slot<limited> := via",
        "slot := assign",
    ] {
        let err =
            Module::compile("consumer", &format!("{preamble}\n{action}"), &imports).unwrap_err();
        assert!(err.contains("send-only"), "{action} failed for {err}");
    }

    let client = Module::compile(
        "consumer",
        &format!("{preamble}\n~slot<limited> := log\n~> tick {{ slot(@out, \"x\") }}"),
        &imports,
    )
    .unwrap();
    let mut p = Program::default();
    p.link(provider).unwrap();
    p.link(writer).unwrap();
    p.link(client).unwrap();
    let mut host = logger();
    host.grant("stdout", Operation::Write, "line", None)
        .unwrap();
    let mut state = State::default();
    p.run("consumer", &mut host, &mut state).unwrap();
    assert!(p.replace(&mut state, "slot", "writer", "via").is_err());
    assert!(host.pending().is_empty());
    p.trigger("consumer", "tick", &mut host, &mut state)
        .unwrap();
    assert_eq!(host.pending()[0].payload.text(), Some("x"));
}

#[test]
fn a_mutable_pure_callback_with_literal_arguments_is_checked_as_open() {
    let module = Module::compile(
        "ops",
        r#"
inc(x<f64>) => <f64> := x + 1.
dec(x<f64>) => <f64> := x - 1.
<+ dec
~slot<f64 => f64> := inc
~value<f64> := 0
~> tick { value = slot(1) }
"#,
        &[],
    )
    .unwrap();
    let mut p = Program::default();
    p.link(module).unwrap();
    for optimized in [false, true] {
        p.set_optimized(optimized);
        let mut host = Host::default();
        let mut state = State::default();
        p.run("ops", &mut host, &mut state).unwrap();
        for expected in [2., 0.] {
            p.trigger("ops", "tick", &mut host, &mut state).unwrap();
            assert_eq!(
                state.get("value").unwrap().number().unwrap().as_f64(),
                Some(expected)
            );
            p.replace(&mut state, "slot", "ops", "dec").unwrap();
        }
    }
}

#[test]
fn terminal_views_share_the_checked_write_contract_across_aliases() {
    use crate::{
        CanonicalSourceFrontend, decode_program_artifact_bytecode_v1,
        encode_program_artifact_bytecode_v1,
    };
    use mech_core::{ApplicationRequirement, FunctionCatalog, ResourceDelivery, ResourceIntent};

    let frontend = CanonicalSourceFrontend::default();
    for stream in ["stdout", "stderr"] {
        let canonical = format!("cli://cli/{stream}");
        for key in [
            format!("cli/{stream}"),
            format!("cli://{stream}"),
            canonical.clone(),
        ] {
            let binding = if key.contains("://") {
                format!("@stream := {key}{{:write(line), :write(text)}}")
            } else {
                format!("+> @stream := {key}")
            };
            for path in ["line", "text"] {
                let view = format!("{binding}\n@sink := @stream{{:write({path})}}");
                let source = format!("{view}\n@sink/{path} <- \"sent\"\nresult := 1");
                let doc = mech_syntax::draft16::parse_document(&source).unwrap();
                let checked = frontend.check_module(&doc, "app", &[], None).unwrap();
                assert_eq!(checked.requirements()[0].provider, key);
                let mut program = Program::default();
                program.link(checked).unwrap();
                let graph = frontend
                    .compile_resolved_sources(
                        &[(0, "app", doc.clone())],
                        1,
                        &program,
                        std::sync::Arc::new(FunctionCatalog::empty()),
                        Default::default(),
                    )
                    .unwrap();
                let artifact = graph.compile_artifact().unwrap();
                let bytes = encode_program_artifact_bytecode_v1(&artifact).unwrap();
                let decoded = decode_program_artifact_bytecode_v1(&bytes).unwrap();
                assert_eq!(decoded.requirements(), artifact.requirements());
                assert_eq!(artifact.requirements().len(), 1);
                let (_, ApplicationRequirement::Resource(request)) =
                    artifact.requirements().iter().next().unwrap()
                else {
                    panic!("expected a terminal request");
                };
                assert_eq!(request.base_uri, canonical);
                assert_eq!(request.context_name, stream);
                assert_eq!(request.path, path);
                assert_eq!(request.operation, "write");
                assert_eq!(request.intent, ResourceIntent::Send);
                assert_eq!(request.delivery, ResourceDelivery::Snapshot);

                let assignment = source.replace("<-", "=");
                let error = Module::compile("app", &assignment, &[]).unwrap_err();
                assert!(error.contains("send-only"), "{source}: {error}");
            }
        }
    }
    let unrelated = "@sink := other://cli/stderr{:write(line)}\n@sink/line <- \"x\"";
    let error = Module::compile("app", unrelated, &[]).unwrap_err();
    assert!(error.contains("has no schema"), "{error}");
}

#[test]
fn closed_callbacks_compile_to_ordered_send_edges_in_canonical_bytecode() {
    use crate::{
        CanonicalSourceFrontend, decode_program_artifact_bytecode_v1,
        encode_program_artifact_bytecode_v1,
    };
    use mech_core::{ApplicationRequirement, FunctionCatalog, ResourceIntent};

    let compile = |body: &str| {
        let doc = mech_syntax::draft16::parse_document(&format!("{CLIENT}\n{body}")).unwrap();
        let frontend = CanonicalSourceFrontend::default();
        let provider = relay();
        let client = frontend
            .check_module(&doc, "client", &[decoded(&provider)], None)
            .unwrap();
        let mut linked = Program::default();
        linked.link(provider).unwrap();
        linked.link(client).unwrap();
        frontend.compile_resolved_sources(
            &[(0, "client", doc.clone())],
            1,
            &linked,
            std::sync::Arc::new(FunctionCatalog::empty()),
            Default::default(),
        )
    };
    let graph = compile(
        r#"
one<limited> := log
answer := forward(twice, @out, record-line(one, @out, "x"))
"#,
    )
    .unwrap();
    let source = graph.program();
    assert_eq!(source.requirements.len(), 1);
    let (_, ApplicationRequirement::Resource(request)) = source.requirements.iter().next().unwrap()
    else {
        panic!("expected a resource request");
    };
    assert_eq!(request.base_uri, "cli://cli/stdout");
    assert_eq!(request.intent, ResourceIntent::Send);
    assert_eq!(request.path, "line");
    assert_eq!(source.nodes.len(), 3);
    assert!(
        graph
            .source_map()
            .nodes
            .iter()
            .all(|node| node.operation == "resource/send")
    );
    // Evaluate the inner argument before the two body sends. The two
    // observations of the same message share an edge but remain two sends.
    let result = &source.outputs[0].source;
    assert_eq!(&source.nodes[0].inputs[0], result);
    assert_ne!(&source.nodes[1].inputs[0], result);
    assert_eq!(&source.nodes[2].inputs[0], result);
    let artifact = graph.compile_artifact().unwrap();
    let decoded = decode_program_artifact_bytecode_v1(
        &encode_program_artifact_bytecode_v1(&artifact).unwrap(),
    )
    .unwrap();
    assert_eq!(decoded.nodes(), artifact.nodes());
    assert_eq!(decoded.requirements(), artifact.requirements());
    assert_eq!(decoded.nodes().len(), 3);
    // Specialization to a silent implementation must preserve the open
    // slot's grant through serialization without emitting a live send.
    let silent = compile(r#"forward(echo, @out, "x")"#).unwrap();
    assert_eq!(silent.program().requirements, source.requirements);
    assert_eq!(silent.program().nodes.len(), 1);
    assert_eq!(silent.source_map().nodes[0].operation, "resource/send-if");
    let crate::SourceValue::Constant(disabled) = silent.program().nodes[0].inputs[1] else {
        panic!("a dormant requirement must be disabled");
    };
    assert!(matches!(
        silent.constants().get(disabled).unwrap().data(),
        mech_core::ValueData::Bool(false)
    ));
    let silent = silent.compile_artifact().unwrap();
    let decoded =
        decode_program_artifact_bytecode_v1(&encode_program_artifact_bytecode_v1(&silent).unwrap())
            .unwrap();
    assert_eq!(decoded.requirements(), artifact.requirements());
    assert_eq!(decoded.nodes(), silent.nodes());
    // A document-level mutable binding now uses the same checked selector
    // as a call inside a handler. Only compatible exports can be installed.
    let replaceable = compile("~slot<limited> := log\nslot(@out, \"x\")")
        .unwrap()
        .compile_artifact()
        .unwrap();
    let decoded = decode_program_artifact_bytecode_v1(
        &encode_program_artifact_bytecode_v1(&replaceable).unwrap(),
    )
    .unwrap();
    assert_eq!(decoded.requirements(), artifact.requirements());
    assert_eq!(
        decoded.callback_selectors(),
        replaceable.callback_selectors()
    );
    assert_eq!(decoded.callback_selectors().len(), 1);
    let slot = decoded.callback_selectors().values().next().unwrap();
    assert_eq!(slot.name, "slot");
    assert_eq!(
        slot.targets.as_ref(),
        &[
            Some(("relay".into(), "log".into())),
            Some(("client".into(), "echo".into()))
        ]
    );
}
