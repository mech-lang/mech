//! Evidence carried over a state-machine transition must still describe
//! the value actually indexed when the continuation resumes.
use super::*;

const MACHINE: &str = r#"#Window(row<[u64]>, index<u64>) => <u64>
  | :Start(row<[u64]>, index<u64>)
  | :Saved(row<[u64]>, index<u64>)
  | :Ready(row<[u64]>, index<u64>).
#Window(row, index) -> :Start(row, index)
  :Start(x, i) ~> :Saved(x, i)
  :Saved(x, i) ~> :Ready(x, i)
  :Ready(x, i) => x[i]."#;
const ROW: &str = "[1u64 2u64 3u64 4u64 5u64 6u64 7u64 8u64 9u64 10u64]";

const TICKET: &str = r#"<ticket!> ::= <{id<u64>}>
finish(t<ticket!>) => <u64> := t.id.
#Hold() => <u64>
  | :Start(t<ticket>)
  | :Saved(t<ticket>).
#Hold() -> :Start(ticket({id: 7u64}))
  :Start(x) ~> :Saved(x)
  :Saved(x) => finish(x).
#Hold()"#;

#[test]
fn a_suspended_ticket_has_one_consumer() {
    cpu(saved_ticket);
}

pub fn saved_ticket(ex: &GraphNumericBackend, opt: Optimizations) {
    let direct = "<ticket!> ::= <{id<u64>}>\nfinish(t<ticket!>) => <u64> := t.id.\nfinish(ticket({id: 7u64}))";
    for source in [direct, TICKET, &TICKET.replace("~>", "->")] {
        on_declared(ex, opt, source, |rt| assert_eq!(output(rt), Data::U64(7)));
    }
    // Observation is legal before the move. Only one arm transfers the ticket,
    // even if a previous guard inspected it and fell through.
    let guarded = TICKET.replace(
        ":Saved(x) => finish(x).",
        ":Saved(x)\n    ├ x.id == 7u64 => finish(x) + 1u64\n    └ * => finish(x) + 2u64.",
    );
    for (id, expected) in [(7, 8), (9, 11)] {
        let program = guarded.replace("id: 7u64", &format!("id: {id}u64"));
        on_declared(ex, opt, &program, |rt| {
            assert_eq!(output(rt), Data::U64(expected));
        });
    }
}

#[test]
fn a_saved_ticket_cannot_be_consumed_twice_or_shared_with_a_guard() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        rejects(
            opt,
            &TICKET.replace("finish(x).", "finish(x) + finish(x)."),
            "stale owner x",
        );
        let duplicate = TICKET
            .replace(":Saved(t<ticket>)", ":Saved(t<ticket>, u<ticket>)")
            .replace("~> :Saved(x)", "~> :Saved(x, x)")
            .replace(":Saved(x) =>", ":Saved(x, y) =>");
        rejects(opt, &duplicate, "stale owner x");
        let guard = TICKET.replace(
            ":Saved(x) => finish(x).",
            ":Saved(x)\n    ├ finish(x) == 0u64 => 0u64\n    └ * => finish(x).",
        );
        rejects(opt, &guard, "cannot transfer observed x");
        let borrowed = TICKET
            .replacen("#Hold()", "#Hold(t<ticket>)", 1)
            .replace("#Hold() ->", "#Hold(t) ->")
            .replace("finish(x).", "finish(t).")
            .replace("\n#Hold()", "\n#Hold(ticket({id: 1u64}))");
        rejects(opt, &borrowed, "cannot transfer observed t");
        let other = format!(
            "<other!> ::= <{{id<u64>}}>\n{}",
            TICKET.replace("~> :Saved(x)", "~> :Saved(other({id: 7u64}))"),
        );
        rejects(opt, &other, "expected <ticket>, found <other>");
    }
}

#[test]
fn a_suspended_row_keeps_its_position_witness() {
    cpu(held_row);
}

pub fn held_row(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        let source = format!("{prefix}{MACHINE}\n#Window({ROW}, 8u64)\n");
        on_declared(ex, opt, &source, |rt| assert_eq!(output(rt), Data::U64(8)));
    }
}

#[test]
fn a_function_cannot_suspend_by_calling_a_machine() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n"] {
            let source = format!(
                "{prefix}{MACHINE}\nbad(i<u64>) => <u64> := #Window({ROW}, i).\nbad(8u64)\n"
            );
            rejects(opt, &source, "cannot suspend inside a function");
            rejects(
                opt,
                &source.replace("bad(8u64)", "8u64"),
                "cannot suspend inside a function",
            );
        }
    }
}

#[test]
fn an_index_must_still_fit_the_row_on_resume() {
    cpu(changed_row);
}

pub fn changed_row(ex: &GraphNumericBackend, opt: Optimizations) {
    let machine = MACHINE.replace(
        "~> :Ready(x, i)",
        "~> :Ready([1u64 2u64 3u64 4u64 5u64], i)",
    );
    for prefix in ["", "tag<m> := 1\n"] {
        let good = format!("{prefix}{machine}\n#Window({ROW}, 5u64)\n");
        on_declared(ex, opt, &good, |rt| assert_eq!(output(rt), Data::U64(5)));
        let source = format!("{prefix}{machine}\n#Window({ROW}, 8u64)\n");
        failed_resume(
            ex,
            opt,
            &source,
            "IndexOutOfRange { index: 8, upper_bound: 5 }",
            &good,
            Data::U64(5),
        );
    }
}

#[test]
fn a_synchronous_machine_is_legal_inside_a_function() {
    let machine = MACHINE.replace("~>", "->");
    cpu(|ex, opt| {
        for prefix in ["", "tag<m> := 1\n"] {
            let source = format!(
                "{prefix}{machine}\nread(i<u64>) => <u64> := #Window(index: i, row: {ROW}).\nread(8u64)\n"
            );
            on_declared(ex, opt, &source, |rt| assert_eq!(output(rt), Data::U64(8)));
        }
    });
}

#[test]
fn a_machine_resolves_declared_aliases_before_its_arguments() {
    let machine = MACHINE.replace("<[u64]>", "<samples>");
    cpu(|ex, opt| {
        for prefix in ["", "tag<m> := 1\n"] {
            let source = format!(
                "{prefix}<samples> := <[u64]>\n{machine}\n#Window(index: 8u64, row: {ROW})\n"
            );
            on_declared(ex, opt, &source, |rt| assert_eq!(output(rt), Data::U64(8)));
        }
    });
}

const MEASURE: &str = r#"#Measure(distance<cm_u32>) => <cm_u32>
  | :Start(distance<cm_u32>)
  | :Saved(distance<cm_u32>).
#Measure(distance) -> :Start(distance)
  :Start(x) ~> :Saved(x)
  :Saved(x) => x.
#Measure(100<cm_u32>)"#;
const GUARDED: &str = r#"whole(x<m_u32>) => <m_u32> := x.
#Measure(distance<cm_u32>) => <m_u32>
  | :Start(distance<cm_u32>)
  | :Saved(distance<cm_u32>).
#Measure(distance) -> :Start(distance)
  :Start(x) ~> :Saved(x)
  :Saved(x)
    ├ x % 100<cm_u32> == 0 => whole(x)
    └ * => 0.
#Measure(100<cm_u32>)"#;

#[test]
fn measured_continuations_keep_their_declared_kind() {
    cpu(measured);
}

pub fn measured(ex: &GraphNumericBackend, opt: Optimizations) {
    let alias = format!(
        "<reading> := <cm_u32>\n{}",
        MEASURE.replace("cm_u32", "reading")
    );
    for code in [MEASURE, &alias] {
        on_declared(ex, opt, code, |rt| assert_eq!(output(rt), Data::U32(100)));
        assert_eq!(
            semantic_key(code, opt),
            semantic_key("x<cm_u32> := 100", opt)
        );
    }
    let scaled = r#"#Measure(distance<cm_f64>) => <m_f64>
  | :Start(distance<cm_f64>)
  | :Saved(distance<cm_f64>).
#Measure(distance) -> :Start(distance)
  :Start(x) ~> :Saved(x + 50<cm>)
  :Saved(x) => x.
#Measure(100<cm_f64>)"#;
    let local = scaled.replace(
        ":Start(x) ~> :Saved(x + 50<cm>)",
        ":Start(x)\n    -> offset<cm> := 25\n    -> {shifted := x + offset\n        result := shifted + offset}\n    ~> :Saved(result)",
    );
    for code in [scaled.to_owned(), scaled.replace("~>", "->"), local] {
        on_declared(ex, opt, &code, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(1.5)));
        });
        assert_eq!(semantic_key(&code, opt), semantic_key("x<m> := 1.5", opt));
    }
}

#[test]
fn function_and_state_arms_share_the_local_store() {
    cpu(local_steps);
}

pub fn local_steps(ex: &GraphNumericBackend, opt: Optimizations) {
    let function = r#"convert(x<cm>) => <m> :=
  ~d<cm> := x
  d += 25<cm>
  d += 25<cm>
  d.
convert(100<cm>)"#;
    let machine = r#"#Convert(input<cm>) => <m>
  | :Start(input<cm>)
  | :Saved(value<cm>).
#Convert(x) -> :Start(x)
  :Start(x)
    -> ~d<cm> := x
    -> d += 25<cm>
    -> d += 25<cm>
    ~> :Saved(d)
  :Saved(d) => d.
#Convert(100<cm>)"#;
    let expected = semantic_key("x<m> := 1.5", opt);
    for code in [function, machine] {
        on_declared(ex, opt, code, |rt| assert_eq!(output(rt), bits(1.5)));
        assert_eq!(semantic_key(code, opt), expected);
        rejects(
            opt,
            &code.replacen("25<cm>", "25<s>", 1),
            "arithmetic requires matching dimensions",
        );
    }
}

#[test]
fn the_resumed_guard_only_proves_its_own_payload() {
    cpu(guarded_units);
}

pub fn guarded_units(ex: &GraphNumericBackend, opt: Optimizations) {
    for (next, want) in [("x", 1), ("101<cm_u32>", 0), ("200<cm_u32>", 2)] {
        let src = GUARDED.replace("~> :Saved(x)", &format!("~> :Saved({next})"));
        on_declared(ex, opt, &src, |rt| assert_eq!(output(rt), Data::U32(want)));
        assert_eq!(semantic_key(&src, opt), semantic_key("x<m_u32> := 1", opt));
    }
}

#[test]
fn machine_dimensions_are_checked_before_graph_emission() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for source in [
            MEASURE.replace("#Measure(100<cm_u32>)", "#Measure(1<s_u32>)"),
            MEASURE.replace("~> :Saved(x)", "~> :Saved(1<s_u32>)"),
            MEASURE.replace("=> x.", "=> 1<s_u32>."),
        ] {
            rejects(opt, &source, "incompatible dimensions");
        }
        rejects(
            opt,
            &MEASURE.replace("~> :Saved(x)", "~> :Saved(x + 1<s_u32>)"),
            "arithmetic requires matching dimensions",
        );
    }
}

#[test]
fn a_guard_never_proves_the_next_state_or_a_sibling_arm() {
    let crossing = r#"whole(x<m_u32>) => <m_u32> := x.
#Measure(distance<cm_u32>) => <m_u32>
  | :Start(distance<cm_u32>)
  | :Saved(distance<cm_u32>).
#Measure(distance) -> :Start(distance)
  :Start(x)
    ├ x % 100<cm_u32> == 0 ~> :Saved(101<cm_u32>)
    └ * => 0
  :Saved(x) => whole(x).
#Measure(100<cm_u32>)"#;
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for source in [
            crossing.to_owned(),
            GUARDED.replace("% 100<cm_u32>", "% 10<cm_u32>"),
            GUARDED.replace("└ * => 0.", "└ * => whole(x)."),
        ] {
            rejects(opt, &source, "unproved scaling or refinement");
        }
    }
}

#[test]
fn a_binding_after_resumption_checks_the_current_distance() {
    cpu(checked_resume);
}

pub fn checked_resume(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = r#"whole(x<m_u32>) => <m_u32> := x.
checked(c<cm_u32>) => <m_u32> :=
  meters<m_u32> := c
  whole(meters).
#Measure(distance<cm_u32>) => <m_u32>
  | :Start(distance<cm_u32>)
  | :Saved(distance<cm_u32>).
#Measure(distance) -> :Start(distance)
  :Start(x) ~> :Saved(x)
  :Saved(x) => checked(x).
#Measure(100<cm_u32>)"#;
    let bad = source.replace("~> :Saved(x)", "~> :Saved(x + 1<cm_u32>)");
    failed_resume(ex, opt, &bad, "Arithmetic", source, Data::U32(1));
}

#[test]
fn a_measured_rational_must_fit_after_reduction() {
    cpu(rational_resume);
}

pub fn rational_resume(ex: &GraphNumericBackend, opt: Optimizations) {
    let direct = "meter(x<m_r64>) => <m_r64> := x.\nc<cm_r64> := 25\nout := meter(c)\nout";
    let valid = Data::Rational64 {
        numerator: 1,
        denominator: 4,
    };
    on_routes(ex, opt, direct, |rt| assert_eq!(output(rt), valid));
    rejects(
        opt,
        &direct.replace("c<cm_r64>", "~c<cm_r64>"),
        "unproved scaling or refinement",
    );
    rejects(
        opt,
        &direct.replace("25", "1/9223372036854775807"),
        "reduced rational exceeds r64",
    );
    let checked = r#"meter(x<m_r64>) => <m_r64> := x.
#Convert(distance<cm_r64>) => <m_r64>
  | :Start(distance<cm_r64>)
  | :Saved(distance<cm_r64>).
#Convert(d) -> :Start(d)
  :Start(x) ~> :Saved(x)
  :Saved(x)
    -> {meters<m_r64> := x}
    => meter(meters).
c<cm_r64> := 25
#Convert(c)"#;
    let implicit = checked.replace(
        "    -> {meters<m_r64> := x}\n    => meter(meters)",
        "    => meter(x)",
    );
    rejects(opt, &implicit, "unproved scaling or refinement");
    let bad = checked.replace("25", "1/9223372036854775807");
    failed_resume(ex, opt, &bad, "Arithmetic", checked, valid);
}

fn failed_resume(
    ex: &GraphNumericBackend,
    opt: Optimizations,
    bad: &str,
    reason: &str,
    good: &str,
    want: Data,
) {
    let mut compiler = builder()
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt);
    let programs = [bad, good].map(|source| {
        let compiled = compiler
            .compile_source_artifact(source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let artifact = compiled.artifact();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
        (source, artifact.clone(), bytes)
    });
    for route in [Route::Source, Route::Artifact, Route::Bytecode] {
        let mut rt = builder().build().unwrap();
        rt.set_graph_optimizations(opt);
        ex.with(|| {
            for (i, (source, artifact, bytes)) in [0, 0, 1].map(|i| (i, &programs[i])) {
                let load = match route {
                    Route::Source => rt.load_source_program(source, Retained),
                    Route::Artifact => rt.load_compiled_program(artifact.clone(), Retained),
                    Route::Bytecode => rt.load_bytecode_program(bytes, Retained),
                };
                if i == 1 {
                    load.unwrap();
                    assert_eq!(output(&rt), want);
                    continue;
                }
                let error = load.unwrap_err();
                let diagnostic = format!("{error:?}");
                assert!(
                    diagnostic.contains("ActivationFailure: resident continuation failed")
                        && diagnostic.contains(reason),
                    "{route:?} {error:?}"
                );
                assert!(rt.program_output_value().unwrap().is_none());
            }
        });
    }
}

#[test]
fn retained_arguments_and_saved_payloads_survive_a_changing_resume_guard() {
    cpu(resume_guard);
}

pub fn resume_guard(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::{ReactiveInstanceId, ResidentValueRef};
    use mech_engine::resident::{ActivationFacts, CapturedSignalInput, ReactiveInstance, activate};

    // The argument comes from a different producer than the live port.
    // The first publication and saved payload depend on the same argument.
    let source = r#"#Held(seed<f64>) => <f64>
  | :Start
  | :Saved(copy<f64>).
#Held(seed) -> :Start
  :Start
    => seed
    ~> :Saved(seed + 1.0)
  :Saved(copy)
    ├ signal < 0.0 => seed + copy - signal
    └ * => seed / signal + copy / signal.
derived := signal<f64> + 1.0
#Held(derived)
"#;
    let product = builder()
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .compile_source_artifact(source)
        .unwrap();
    let artifact = product.artifact();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let catalog = mech_stdlib::source_catalog();
    for (ordinal, graph) in [artifact, &decoded].into_iter().enumerate() {
        ex.with(|| {
            let mut instance = activate(
                ReactiveInstanceId::new(0x830, 1 + ordinal as u32),
                graph,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            assert_eq!(instance.plan.inputs.len(), 1);
            let slot = instance.plan.inputs[0].slot;
            let published = |rt: &ReactiveInstance| {
                rt.copied_output(0).unwrap().canonical_data_draft().unwrap()
            };
            instance
                .turn(&[CapturedSignalInput {
                    slot,
                    value: ResidentValueRef::F64(&[10.0]),
                }])
                .unwrap();
            assert_eq!(published(&instance), bits(11.));
            let first = instance.copied_output(0).unwrap();
            let saved = instance.continuation_wakeup().unwrap();
            let epoch = instance.published_epoch();
            let unchanged = |rt: &ReactiveInstance| {
                assert_eq!(rt.published_epoch(), epoch);
                assert_eq!(rt.ready_continuation_count(), 1);
                assert!(rt.accepts_continuation_wakeup(saved));
                assert_eq!(published(rt), bits(11.));
            };

            // A valid candidate uses (11 + 12) / 2. Aborting it preserves
            // the original argument, saved payload and wakeup together.
            let candidate = instance
                .prepare_continuation_turn(&[CapturedSignalInput {
                    slot,
                    value: ResidentValueRef::F64(&[2.]),
                }])
                .unwrap();
            assert_eq!(
                candidate
                    .copied_output(0)
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                bits(11.5)
            );
            candidate.abort();
            unchanged(&instance);
            for x in [0.0, -0.0] {
                let error = instance
                    .prepare_continuation_turn(&[CapturedSignalInput {
                        slot,
                        value: ResidentValueRef::F64(&[x]),
                    }])
                    .err()
                    .expect("zero divisor in selected arm");
                assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
                unchanged(&instance);
            }
            // The live guard now takes the other arm, still using 11 and 12.
            instance
                .prepare_continuation_turn(&[CapturedSignalInput {
                    slot,
                    value: ResidentValueRef::F64(&[-2.]),
                }])
                .unwrap()
                .publish()
                .unwrap();
            assert_eq!(published(&instance), bits(25.));
            assert!(!instance.has_suspended_continuation());
            assert!(!instance.accepts_continuation_wakeup(saved));
            assert_eq!(first.canonical_data_draft().unwrap(), bits(11.));
        });
    }
}
