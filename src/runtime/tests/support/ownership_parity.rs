//! Public graph controls for observing, transferring and restoring owners.
use super::*;

const ENCODER: &str = r#"<encoder!> ::= <{
  position<u64>
  dictionary<[u8]>
}>
<compressor> := <encoder>
position(e<encoder>) => <u64> := e.position.
finish(e<encoder!>) => <u64> := e.position.
pass(e<encoder!>) => <encoder> := e."#;

const TRANSFER: &str = r#"original<compressor> := encoder({position: 7u64, dictionary: [1u8 2u8]})
before := position(original)
next := pass(original)
after := finish(next)
result := before + after
result"#;

#[test]
fn observations_end_before_transfer_through_a_nominal_alias() {
    cpu(|executor, options| {
        let source = format!("{ENCODER}\n{TRANSFER}");
        on_routes(executor, options, &source, |rt| {
            assert_eq!(output(rt), Data::U64(14));
        });
        rejects(
            options,
            &source.replace("pass(e<encoder!>", "pass(e<encoder>"),
            "cannot transfer observed e. Mark its input kind with ! as e<encoder!>",
        );
        rejects(
            options,
            &source.replace("finish(next)", "finish(original)"),
            "stale owner original, transferred on line 11 to pass",
        );
        rejects(
            options,
            &source.replace("before + after", "position(next)"),
            "stale owner next, transferred on line 12 to finish",
        );
        let moved = source
            .replace(
                "before := position",
                "active := original\nbefore := position",
            )
            .replace("pass(original)", "pass(active)");
        rejects(
            options,
            &moved,
            "stale owner original, transferred on line 10 to active",
        );
    });
}

#[test]
fn transfer_markers_constrain_declarations_and_entry_even_for_unused_arguments() {
    cpu(|executor, options| {
        let source = format!("{ENCODER}\n{TRANSFER}").replace(
            "finish(e<encoder!>) => <u64> := e.position.",
            "finish(e<compressor!>) => <u64> := 99u64.",
        );
        on_routes(executor, options, &source, |rt| {
            assert_eq!(output(rt), Data::U64(106));
        });
        rejects(
            options,
            &source.replace("before + after", "position(next)"),
            "stale owner next, transferred on line 12 to finish",
        );
        for (from, to) in [
            ("original<compressor>", "original<compressor!>"),
            ("=> <encoder>", "=> <encoder!>"),
            ("<compressor> :=", "<compressor!> :="),
            ("<compressor> := <encoder>", "<compressor> := <encoder!>"),
        ] {
            rejects(
                options,
                &source.replace(from, to),
                "transfer marker requires a function input or an affine declaration",
            );
        }
    });
}

#[test]
fn a_failed_successor_is_discarded_before_retrying_the_retained_owner() {
    cpu(|executor, options| {
        let program = r#"advance(e<encoder!>) => <encoder> :=
  encoder({position: e.position + 1u64, dictionary: e.dictionary}).
half(n<m_u32>) => <m_u32> := n / 2.
whole(n<m_u32>) => <m_u32> := n.
<+ half
<+ whole
~scale<m_u32 => m_u32> := half
~owner<compressor> := encoder({position: 7u64, dictionary: [1u8 2u8]})
~distance<m_u32> := 10
~> tick {
  owner = advance(owner)
  distance = scale(distance)
}
seen := position(owner)
seen"#;
        let source = format!("{ENCODER}\n{program}");
        rejects(
            options,
            &source.replace("owner = advance", "next := advance"),
            "retained owner owner needs a successor before commit",
        );
        on_routes(executor, options, &source, |rt| {
            let verify = |rt: &mech_runtime::MechRuntime, position, distance| {
                assert_eq!(output(rt), Data::U64(position));
                assert!(rt.root_symbol_value("owner").is_err());
                assert_eq!(
                    rt.root_symbol_value("distance")
                        .unwrap()
                        .value()
                        .canonical_data_draft()
                        .unwrap(),
                    Data::U32(distance)
                );
            };
            verify(rt, 7, 10);
            rt.step_active_program().unwrap();
            verify(rt, 8, 5);
            for _ in 0..2 {
                let err = rt.step_active_program().unwrap_err();
                assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
                verify(rt, 8, 5);
            }
            rt.select_callback("scale", "main", "whole").unwrap();
            rt.step_active_program().unwrap();
            verify(rt, 9, 5);
        });
    });
}

#[test]
fn selected_transfers_commit_one_successor_after_rollback() {
    cpu(selected_transfers);
}

pub fn selected_transfers(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = format!(
        r#"{ENCODER}
advance(e<compressor!>) => <encoder> :=
  encoder({{position: e.position + 1u64, dictionary: e.dictionary}}).
fail(e<compressor!>) => <encoder> :=
  encoder({{position: 10u64 / (e.position - 8u64), dictionary: e.dictionary}}).
inspect(e<compressor>) => <encoder> :=
  encoder({{position: 99u64, dictionary: e.dictionary}}).
apply(f<encoder! => encoder>, e<encoder!>) => <encoder> := f(e).
<+ pass
<+ advance
<+ fail
<+ inspect
~step<encoder! => encoder> := advance
~owner<compressor> := encoder({{position: 7u64, dictionary: [1u8 2u8]}})
~> tick {{
  owner = apply(step, owner)
}}
seen := position(owner)
seen"#
    );
    on_routes(ex, opt, &source, |rt| {
        let verify = |rt: &mech_runtime::MechRuntime, x| {
            assert_eq!(output(rt), Data::U64(x));
            assert!(rt.root_symbol_value("owner").is_err());
        };
        verify(rt, 7);
        rt.step_active_program().unwrap();
        verify(rt, 8);
        rt.select_callback("step", "main", "pass").unwrap();
        rt.step_active_program().unwrap();
        verify(rt, 8);
        rt.select_callback("step", "main", "fail").unwrap();
        for _ in 0..2 {
            let err = rt.step_active_program().unwrap_err();
            assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
            verify(rt, 8);
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
        rt.select_callback("step", "main", "advance").unwrap();
        rt.select_callback("step", "main", "inspect").unwrap_err();
        rt.step_active_program().unwrap();
        verify(rt, 9);
    });
    rejects(
        opt,
        &source.replace("owner = apply", "other := apply"),
        "needs a successor",
    );
    rejects(
        opt,
        &source.replace(
            "owner = apply(step, owner)",
            "other := apply(step, owner)\n  old := position(owner)\n  owner = other",
        ),
        "stale owner owner",
    );
}

#[test]
fn exclusive_arms_and_failed_guards_obey_the_same_transfer_rule() {
    let choose = r#"choose(e<encoder!>, direct<bool>) => <u64>
  ├ (*, true) => finish(e)
  └ (*, *) => finish(pass(e)) + 1u64."#;
    let source = format!(
        "{ENCODER}\n{choose}\n~flag<bool> := true\n~> tick {{ flag = false }}\ne := encoder({{position: 9u64, dictionary: [1u8]}})\nout := choose(e, flag)\nout"
    );
    cpu(|ex, opt| {
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::U64(9));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U64(10));
        });
        for edit in [
            "(*, *) if finish(e) == 1u64 => 1u64",
            "(*, *) if finish(e) == 1u64 => finish(e)",
        ] {
            rejects(
                opt,
                &source.replace("(*, true) => finish(e)", edit),
                "stale owner e",
            );
        }
    });
}

#[test]
fn observations_and_transfers_respect_nested_places_and_argument_order() {
    let prelude = format!(
        r#"{ENCODER}
pair(e<encoder>, n<u64>) => <u64> := e.position + n.
sum(a<u64>, b<u64>) => <u64> := a + b.
both(a<encoder!>, b<encoder!>) => <u64> := a.position + b.position.
move(x<*T!>) => <T> := x.
e := encoder({{position: 7u64, dictionary: [1u8 2u8]}})
packet := {{payload: {{owner: e}}, seq: 3u64}}"#
    );
    cpu(|ex, opt| {
        for (program, answer) in [
            (
                "n := packet.seq\nactive := move(packet.payload.owner)\nout := n + finish(active)",
                10,
            ),
            (
                "out := sum(position(packet.payload.owner), finish(packet.payload.owner))",
                14,
            ),
            (
                "out := sum(b: position(packet.payload.owner), a: finish(packet.payload.owner))",
                14,
            ),
        ] {
            on_routes(ex, opt, &format!("{prelude}\n{program}\nout"), |rt| {
                assert_eq!(output(rt), Data::U64(answer));
            });
        }
        for (program, reason) in [
            (
                "m := move(packet.payload.owner)\nx := packet.seq",
                "stale owner packet",
            ),
            (
                "x := both(packet.payload.owner, packet.payload.owner)",
                "conflicting uses of owner packet",
            ),
            (
                "x := pair(packet.payload.owner, finish(packet.payload.owner))",
                "stale owner packet",
            ),
            (
                "x := sum(a: finish(packet.payload.owner), b: position(packet.payload.owner))",
                "stale owner packet",
            ),
            (
                "x := [finish(packet.payload.owner) | v <- [1 2]]",
                "repeated transfer of packet",
            ),
        ] {
            rejects(opt, &format!("{prelude}\n{program}"), reason);
        }
    });
}

const PAIR: &str = r#"<ticket!> ::= <{value<u64>}>
<bundle> := <{first<ticket>, other<ticket>}>
finish(x<ticket!>) => <u64> := x.value.
move(x<*T!>) => <T> := x.
pair<bundle> := {first: ticket({value: 3u64}), other: ticket({value: 11u64})}"#;

#[test]
fn tuple_destructure_transfers_the_owner_once_for_disjoint_members() {
    cpu(|ex, opt| {
        let source = format!("{PAIR}\np := (pair.first, pair.other)\n(a, b) := p");
        on_routes(ex, opt, &format!("{source}\nfinish(a) + finish(b)"), |rt| {
            assert_eq!(output(rt), Data::U64(14));
        });
        rejects(opt, &format!("{source}\nfinish(p[1])"), "stale owner p");
        rejects(
            opt,
            &format!("{source}\nfinish(a) + finish(a)"),
            "stale owner a",
        );
    });
}

#[test]
fn a_second_projection_needs_an_explicit_remainder() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for body in [
            "a := pair.first\nb := pair.other",
            "a := move(pair.first)\nb := finish(pair.other)",
            "n := finish(pair.first)\nx := pair.other.value",
            "a := move(pair.first)\nx := move(pair)",
            "a := {whole: pair, part: pair.first}",
            "a := {part: pair.first, whole: pair}",
            "a := {part: pair.first, rest: move(pair)}",
        ] {
            rejects(opt, &format!("{PAIR}\n{body}"), "stale owner pair");
        }
    }
}

#[test]
fn a_product_can_return_disjoint_fields_as_one_successor() {
    let source = format!(
        r#"{PAIR}
<parts> := <{{taken<ticket>, rest<{{spare<ticket>}}>}}>
split(p<bundle!>) => <parts> := {{taken: p.first, rest: {{spare: p.other}}}}.
p := split(pair)
first := p.taken.value
result := first + finish(p.rest.spare)
result"#
    );
    cpu(|ex, opt| {
        on_routes(ex, opt, &source, |rt| assert_eq!(output(rt), Data::U64(14)));
        for (path, alias) in [("p.group", "p.group.first"), ("p.group.first", "p.group")] {
            let source =
                format!("{PAIR}\np := {{group: pair}}\nx := {{piece: {path}, rest: {alias}}}");
            rejects(opt, &source, "overlapping fields");
        }
        rejects(
            opt,
            &source.replace("split(p<bundle!>", "split(p<bundle>"),
            "cannot transfer observed p",
        );
        rejects(opt, &source.replace("p.other", "p.first"), "stale owner p");
        rejects(
            opt,
            &source.replace(
                "first + finish(p.rest.spare)",
                "finish(p.rest.spare) + p.taken.value",
            ),
            "stale owner p",
        );
    });
}

#[test]
fn each_iteration_can_observe_a_stable_owner_or_take_its_predecessor() {
    let steps = format!(
        r#"{ENCODER}
advance(e<compressor!>) => <encoder> :=
  encoder({{position: e.position + 1u64, dictionary: e.dictionary}}).
seed := encoder({{position: 7u64, dictionary: [1u8 2u8]}})"#
    );
    cpu(|ex, opt| {
        for count in [0, 1, 3] {
            let program =
                format!("{steps}\nnext := seed |{count}> advance\nout := finish(next)\nout");
            on_routes(ex, opt, &program, |rt| {
                assert_eq!(output(rt), Data::U64(7 + count));
            });
            rejects(
                opt,
                &program.replace("finish(next)", "finish(seed)"),
                "stale owner seed",
            );
        }
        let observe = format!(
            "{steps}\nxs := [position(seed) + v | v <- [1u64 2u64]]\nout := xs[2] + finish(seed)\nout"
        );
        on_routes(ex, opt, &observe, |rt| {
            assert_eq!(output(rt), Data::U64(16))
        });
        rejects(
            opt,
            &observe.replace("position(seed)", "finish(seed)"),
            "repeated transfer of seed",
        );
    });
}

#[test]
fn readers_survive_failed_and_committed_owner_iterations() {
    cpu(owner_iterations);
}

pub fn owner_iterations(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = format!(
        r#"{ENCODER}
advance(e<encoder!>) => <encoder> :=
  encoder({{position: e.position + 1u64, dictionary: [e.dictionary[1] + 1u8 e.dictionary[2] + 1u8]}}).
half(x<m_u32>) => <m_u32> := x / 2.
same(x<m_u32>) => <m_u32> := x.
<+ half
<+ same
~guard<m_u32 => m_u32> := half
~d<m_u32> := 10
~state<compressor> := encoder({{position: 7u64, dictionary: [1u8 2u8]}})
~> tick {{
  state = state |2> advance
  d = guard(d)
}}
index := position(state)
xs := state.dictionary
xs"#
    );
    on_routes(ex, opt, &source, |rt| {
        let row = |n| Data::Matrix(vec![Data::U8(n), Data::U8(n + 1)].into());
        let verify = |rt: &mech_runtime::MechRuntime, n, d| {
            assert_eq!(output(rt), row(n));
            assert!(rt.root_symbol_value("state").is_err());
            let read = |name| {
                rt.root_symbol_value(name)
                    .unwrap()
                    .value()
                    .canonical_data_draft()
                    .unwrap()
            };
            assert_eq!(read("index"), Data::U64(u64::from(n) + 6));
            assert_eq!(read("d"), Data::U32(d));
        };
        verify(rt, 1, 10);
        let seed = rt.program_output_value().unwrap().unwrap();
        rt.step_active_program().unwrap();
        verify(rt, 3, 5);
        let pinned = rt.program_output_value().unwrap().unwrap();
        for _ in 0..2 {
            let err = rt.step_active_program().unwrap_err();
            assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
            verify(rt, 3, 5);
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
        rt.select_callback("guard", "main", "same").unwrap();
        rt.step_active_program().unwrap();
        verify(rt, 5, 5);
        rt.unload_active_program().unwrap();
        assert_eq!(seed.value().canonical_data_draft().unwrap(), row(1));
        assert_eq!(pinned.value().canonical_data_draft().unwrap(), row(3));
    });
}

#[test]
fn transferred_input_diagnostic_names_the_available_successor() {
    let source = format!(
        r#"{ENCODER}
push(e<encoder!>, data<[u8]>) => <encoder> :=
  encoder({{position: e.position + 1u64, dictionary: data}}).
a := encoder({{position: 0u64, dictionary: [1u8 2u8]}})
b := a
before := position(b)
c := push(b, [2u8 3u8])
d := push(c, [3u8 4u8])
count := finish(d)
count"#
    );
    cpu(|ex, opt| {
        on_routes(ex, opt, &source, |rt| assert_eq!(output(rt), Data::U64(2)));
        rejects(
            opt,
            &source.replace("d := push(c", "d := push(b"),
            "stale owner b, transferred on line 14 to push. Use c instead",
        );
    });
}

#[test]
fn whole_tuple_iteration_preserves_the_schema_and_order_of_its_members() {
    let source = r#"<reading> := <tuple(m_u32,s_u32)>
next(x<reading>) => <reading> := (x.1 + 2<m_u32>, x.2 + 1<s_u32>).
seed<reading> := (10, 2)
after := seed |3> next
after"#;
    cpu(|ex, opt| {
        on_routes(ex, opt, source, |rt| {
            assert_eq!(
                output(rt),
                Data::Tuple(vec![Data::U32(16), Data::U32(5)].into())
            );
        })
    });
}

#[test]
fn a_generic_or_inline_body_must_transfer_each_specialized_owner_once() {
    let seed = format!("{ENCODER}\norigin := encoder({{position: 7u64, dictionary: [1u8 2u8]}})");
    cpu(|ex, opt| {
        for take in [
            "take(x<*T!>) => <T> := x.",
            "take<encoder! => encoder> := (x<encoder!>) => x",
        ] {
            let source = format!("{seed}\n{take}\nnext := take(origin)\nout := finish(next)\nout");
            on_routes(ex, opt, &source, |rt| assert_eq!(output(rt), Data::U64(7)));
            rejects(
                opt,
                &source.replace("finish(next)", "finish(origin)"),
                "stale owner origin",
            );
        }
        for (decl, reason) in [
            ("same(x<*T>) => <T> := x.", "cannot transfer observed x"),
            ("same(x<*T!>) => <tuple(T,T)> := (x,x).", "stale owner x"),
            (
                "same<encoder => encoder> := (x<encoder>) => x",
                "cannot transfer observed x",
            ),
        ] {
            rejects(
                opt,
                &format!("{seed}\n{decl}\ncopy := same(origin)"),
                reason,
            );
        }
    });
}
