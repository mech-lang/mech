//! An independent trigger cannot change the rules for the rest of a document.
use super::*;

#[test]
fn tick_and_explicit_clocks_preserve_inputs_and_outputs() {
    cpu(independent_clocks);
}

pub fn independent_clocks(ex: &GraphNumericBackend, opt: Optimizations) {
    let tick = "~> tick { x += 1u64 }";
    let idle = "~> idle { token := 1u64 }";
    for prefix in ["", "tag<m> := 1\n"] {
        for entries in [
            tick.to_owned(),
            format!("{tick}\n{idle}"),
            format!("{idle}\n{tick}"),
        ] {
            let source = format!(
                "{prefix}heading(n<u64>) => <u64:0..=359> := n % 360.\nidle := 0u64\n~x<u64> := 357u64 + 1u64\n{entries}\nout := heading(x)\nout"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::U64(358), "{source}");
                for expected in [359, 0] {
                    rt.step_active_program().unwrap();
                    assert_eq!(output(rt), Data::U64(expected), "{source}");
                }
            });
        }
    }
}

#[test]
fn four_handlers_keep_separate_local_and_retained_bindings() {
    cpu(many_clocks);
}

pub fn many_clocks(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = "a := 0u64\nb := 1u64\nc := 2u64\n~x<m_u32> := 0\n~y<m_u32> := 0\n~z<m_u32> := 0\n~w<m_u32> := 0\n~> b { n := 3<m_u32>\n y += n }\n~> a { n := 2<m_u32>\n x += n }\n~> tick { n := 1<m_u32>\n w += n }\n~> c { n := 5<m_u32>\n z += n }\ntotal := x + y + z + w\ntotal";
    // The three literal producers never arrive. Only the fourth handler
    // runs on an explicit step. Then exercise all four as tick observers.
    on_routes(ex, opt, source, |rt| {
        for expected in [1, 2] {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U32(expected));
        }
    });
    let all = source
        .replace("~> a ", "~> tick ")
        .replace("~> b ", "~> tick ")
        .replace("~> c ", "~> tick ");
    on_routes(ex, opt, &all, |rt| {
        assert_eq!(output(rt), Data::U32(0));
        for expected in [11, 22] {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U32(expected));
        }
    });
}

#[test]
fn handlers_on_one_event_keep_separate_bindings_and_writers() {
    cpu(same_event);
}

pub fn same_event(ex: &GraphNumericBackend, opt: Optimizations) {
    let first = "~> tick { amount := 2u64\n x += amount }";
    let second = "~> tick { amount := 3u64\n y += amount }";
    for prefix in ["", "d<m> := 1\n"] {
        for (a, b) in [(first, second), (second, first)] {
            let source = format!(
                "{prefix}~x<u64> := 0\n~y<u64> := 0\n{a}\n{b}\nresult := x * 10u64 + y\nresult"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::U64(0), "{source}");
                for value in [23, 46, 69] {
                    rt.step_active_program().unwrap();
                    assert_eq!(output(rt), Data::U64(value), "{source}");
                }
            });
        }
        rejects(
            opt,
            &format!("{prefix}~x<u64> := 0\n{first}\n~> tick {{ x += 3u64 }}\nx"),
            "multiple-activation-state-owners",
        );
    }
}

#[test]
fn state_writers_are_owned_by_a_single_activation() {
    cpu(|_, opt| {
        rejects(
            opt,
            "gate := 1u64\n~x<m_u32> := 0\n~> tick { x += 1<m_u32> }\n~> gate { x += 2<m_u32> }\nx",
            "multiple-activation-state-owners",
        );
        rejects(
            opt,
            "~x<m_u32> := 0\n~> x { x = 1<m_u32> }\nx",
            "activation-trigger-write",
        );
    })
}

#[test]
fn history_captures_precede_all_state_writers() {
    cpu(history);
}

pub fn history(ex: &GraphNumericBackend, opt: Optimizations) {
    for declarations in [
        "~x<m_u32> := 1\n~y<m_u32> := 2\n~z<m_u32> := 3",
        "~z<m_u32> := 3\n~y<m_u32> := 2\n~x<m_u32> := 1",
    ] {
        let source = format!(
            "{declarations}\n~> tick {{ z = y\n y = x\n x += 1<m_u32> }}\nout := x * 100u32 + y * 10u32 + z\nout"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::U32(123));
            for expected in [212, 321, 432] {
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), Data::U32(expected), "{source}");
            }
        });
    }
}

#[test]
fn retained_constraints_guard_publication_after_the_activation() {
    cpu(document_guards);
}

pub fn document_guards(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        for sibling in ["", "~> idle { local := 3u64 }\n"] {
            let source = format!(
                "{prefix}idle := 0u64\n~x<u64> := 1\n~> tick {{ x += 1u64 }}\n{sibling}safe! := x <= 2u64\nx"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::U64(1));
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), Data::U64(2));
                for _ in 0..2 {
                    let err = rt.step_active_program().unwrap_err();
                    assert!(format!("{err:?}").contains("Integrity"), "{err:?}");
                    assert_eq!(output(rt), Data::U64(2));
                }
            });
        }
    }
}

#[test]
fn a_final_owner_cannot_publish_a_previous_value_in_its_place() {
    cpu(|_, opt| {
        for suffix in ["", "\nowner"] {
            rejects(
                opt,
                &format!("<ticket!> ::= <u64>\nold := 3u64\nowner := ticket(7u64){suffix}"),
                "export of an affine owner",
            );
        }
    })
}

#[test]
fn context_arguments_retain_read_evidence_across_calls() {
    cpu(forwarded_observation);
}

#[test]
fn document_observations_reuse_checked_views() {
    cpu(document_observation);
}

pub fn forwarded_observation(ex: &GraphNumericBackend, opt: Optimizations) {
    observations(ex, opt, true);
}

pub fn document_observation(ex: &GraphNumericBackend, opt: Optimizations) {
    observations(ex, opt, false);
}

fn observations(ex: &GraphNumericBackend, opt: Optimizations, handler: bool) {
    use super::super::sample_feed::{SampleFeed, one, sample_and_step};
    let feed = SampleFeed {
        base: "sensor://measurement/sample",
        fields: &["value"],
    };
    let helpers = r#"<reader> := <@{:read(value<m_f64>)}>
<sample> := <reader => m_f64>
<silent> := <no-writes(sample)>
measure(@input<reader>) => <m> := (@input/value).
relay(@other<reader>) => <m> := measure(@other).
through(f<silent>, @source<reader>) => <m> := f(@source)."#;
    for expr in [
        "@feed/value",
        "measure(@feed)",
        "relay(@feed)",
        "through(relay, @feed)",
    ] {
        let value = if handler {
            format!("~out<cm> := 0\n~> tick {{ out = {expr} }}")
        } else {
            format!("out<cm> := {expr}")
        };
        let source = format!(
            "@feed := {}{{:read(value<m_f64>)}}\n{helpers}\n{value}\nout",
            feed.base
        );
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                for (value, expected) in [(1.25, 125.), (2.5, 250.)] {
                    if handler {
                        sample_and_step(feed, rt, value).unwrap();
                    } else {
                        one(feed, rt, value).unwrap();
                    }
                    assert_eq!(
                        output(rt),
                        Data::F64(F64Bits::from_f64(expected)),
                        "{source}"
                    );
                }
            },
        );
    }
}

/// A recursive parameter denotes a view. Read-only callbacks must carry
/// the sampled values through recursive edges and through ordinary calls.
#[test]
fn recursive_observations_follow_the_current_sample() {
    cpu(recursive_observation);
}

pub fn recursive_observation(ex: &GraphNumericBackend, opt: Optimizations) {
    use super::super::sample_feed::{SampleFeed, sample_and_step};
    let feed = SampleFeed {
        base: "sensor://measurement/sample",
        fields: &["value"],
    };
    let helpers = r#"<reader> := <@{:read(value<m_f64>)}>
<query> := <(u64, reader) => m_f64>
<read-only> := <no-writes(query)>
measure(@input<reader>) => <m> := (@input/value).
seek(n<u64>, @input<reader>) => <m>
  ├ (0u64, *) => measure(@input)
  └ (*, *) => seek(n - 1u64, @input) + 1<m>.
relay(f<read-only>, @source<reader>, n<u64>) => <m> := f(n, @source)."#;
    for call in ["seek(n, @feed)", "relay(seek, @feed, n)"] {
        let source = format!(
            "@feed := {}{{:read(value<m_f64>)}}\n{helpers}\n~n<u64> := 0\n~out<cm> := 0\n~> tick {{ n += 1u64\n  out = {call} }}\nout",
            feed.base
        );
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                for (value, expected) in [(1.25, 225.), (2.5, 450.), (0.25, 325.)] {
                    sample_and_step(feed, rt, value).unwrap();
                    assert_eq!(
                        output(rt),
                        Data::F64(F64Bits::from_f64(expected)),
                        "{source}"
                    );
                }
            },
        );
    }
}

/// A sample packet and a division request are independent clocks. The
/// current odd length would fail if the division ran on the sample clock.
#[test]
fn inactive_quantity_updates_leave_no_store_obligation_on_another_clock() {
    cpu(inactive_quantity_updates);
}

pub fn inactive_quantity_updates(ex: &GraphNumericBackend, opt: Optimizations) {
    use super::super::sample_feed::{SampleFeed, one};
    let provider = SampleFeed {
        base: "sensor://measurement/events",
        fields: &["value", "divide"],
    };
    let sample = SampleFeed {
        fields: &["value"],
        ..provider
    };
    let division = SampleFeed {
        fields: &["divide"],
        ..provider
    };
    let source = r#"@feed := sensor://measurement/events{:read(value<m>), :read(divide<f64>)}
~d<m_u32> := 10
~seen<m> := 0
~> measurement { seen = @feed/value }
~> request {
  signal := @feed/divide
  d /= 2
}
d"#;
    on_host(
        ex,
        opt,
        source,
        Default::default(),
        &[],
        Some(provider),
        |rt| {
            let seen = |rt: &mech_runtime::MechRuntime| {
                rt.root_symbol_value("seen")
                    .unwrap()
                    .value()
                    .canonical_data_draft()
                    .unwrap()
            };
            // Seed both observations before advancing each clock independently.
            provider
                .submit(rt, [("value", 0.), ("divide", 1.)])
                .unwrap();
            assert_eq!(rt.drain_host_inputs(1).unwrap().len(), 1);
            assert_eq!(output(rt), Data::U32(5));
            one(sample, rt, 1.25).unwrap();
            assert_eq!(output(rt), Data::U32(5));
            for _ in 0..2 {
                let error = one(division, rt, 1.).unwrap_err();
                assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
                assert_eq!(output(rt), Data::U32(5));
                assert_eq!(seen(rt), Data::F64(F64Bits::from_f64(1.25)));
            }
            one(sample, rt, 2.5).unwrap();
            assert_eq!(output(rt), Data::U32(5));
            assert_eq!(seen(rt), Data::F64(F64Bits::from_f64(2.5)));
        },
    );
}
