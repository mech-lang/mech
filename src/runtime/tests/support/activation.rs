//! All inputs go through versioned host ingress, including sparse first turns.
use super::*;
use mech_core::ValueDataDraft as Data;
use mech_runtime::{
    MechRuntime, RuntimeHostInput, RuntimeHostInputSource, RuntimeHostInputUpdate,
    RuntimeHostInputValue as Input,
};
use sample_feed::SampleFeed;

const INTS: &str = "sensor://activation/integers";
const C: &str = include_str!("../../../engine/tests/fixtures/activation/c-latest.mec");

fn batch(
    rt: &mut MechRuntime,
    base: &str,
    inputs: impl IntoIterator<Item = (&'static str, Input)>,
) -> mech_core::MResult<usize> {
    attested(rt, base, inputs.into_iter().map(|(k, v)| (k, v, None)))
}

fn numbered_batch(
    rt: &mut MechRuntime,
    fields: &[(&str, u64)],
    version: u64,
) -> mech_core::MResult<usize> {
    attested(
        rt,
        INTS,
        fields
            .iter()
            .map(|&(k, n)| (k, Input::U64(n), Some(version))),
    )
}

fn numbers(rt: &mut MechRuntime, fields: &[(&'static str, u64)]) {
    let count = batch(
        rt,
        INTS,
        fields.iter().map(|&(key, n)| (key, Input::U64(n))),
    )
    .unwrap();
    assert_eq!(count, 1, "{fields:?}");
}

const A: &str = include_str!("../../../engine/tests/fixtures/activation/a-observers.mec");
const B: &str = include_str!("../../../engine/tests/fixtures/activation/b-variants.mec");
const D: &str = include_str!("../../../engine/tests/fixtures/activation/d-guard.mec");
const E: &str = include_str!("../../../engine/tests/fixtures/activation/e-gps.mec");

#[test]
fn activation_tree_shared_observers() {
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b"],
    };
    crate::each_recovery_executor(|ex, opt| {
        for source in [A.to_owned(), A.replace("&&", "∧")] {
            on_host(
                ex,
                opt,
                &source,
                Default::default(),
                &[],
                Some(feed),
                |rt| {
                    for (fields, x, y, expected_firings) in [
                        (&[("b", 3)][..], 0, 0, 0),
                        (&[("a", 2)], 0, 5, 1),
                        (&[("a", 4), ("b", 6)], 10, 10, 2),
                        (&[("b", 6), ("a", 4)], 10, 10, 2),
                        // The last batch consumed both slots. Equal payloads in
                        // later turns are new arrivals in either producer order.
                        (&[("a", 4)], 10, 10, 0),
                        (&[("b", 4)], 10, 8, 1),
                        (&[("b", 4)], 10, 8, 0),
                        (&[("a", 4)], 10, 8, 1),
                        (&[("a", 4), ("b", 4)], 8, 8, 2),
                    ] {
                        let n = rt.resident_production_probe().activation_firings;
                        numbers(rt, fields);
                        let fired = rt.resident_production_probe().activation_firings - n;
                        assert_eq!(fired, expected_firings, "{fields:?}");
                        for (name, n) in [("simultaneous", x), ("paired", y)] {
                            let actual = rt
                                .root_symbol_value(name)
                                .unwrap()
                                .value()
                                .canonical_data_draft()
                                .unwrap();
                            assert_eq!(actual, Data::U64(n), "{name} after {fields:?}");
                        }
                    }
                },
            );
        }
    });
}

#[test]
fn activation_tree_boolean_false_and_both() {
    let feed = SampleFeed {
        base: "sensor://activation/mixed",
        fields: &["a", "b"],
    };
    let fallback = B
        .lines()
        .filter(|line| !line.contains(":both"))
        .collect::<Vec<_>>()
        .join("\n")
        .replace("\n\nout", "\n  | * => { out = 99u64 }\n\nout");
    crate::each_recovery_executor(|ex, opt| {
        for (source, both) in [
            (B.to_owned(), 8),
            (B.replace("||", "∨"), 8),
            (fallback.clone(), 99),
        ] {
            on_host(
                ex,
                opt,
                &source,
                Default::default(),
                &[],
                Some(feed),
                |rt| {
                    for (inputs, n) in [
                        (vec![("a", Input::U64(7))], 7),
                        (vec![("b", Input::Bool(false))], 0),
                        (vec![("b", Input::Bool(true))], 1),
                        (vec![("a", Input::U64(7)), ("b", Input::Bool(true))], both),
                        (
                            vec![("b", Input::Bool(false)), ("a", Input::U64(7))],
                            if both == 8 { 7 } else { 99 },
                        ),
                    ] {
                        let before = rt.resident_production_probe().activation_firings;
                        assert_eq!(batch(rt, feed.base, inputs).unwrap(), 1);
                        assert_eq!(
                            rt.resident_production_probe().activation_firings,
                            before + 1
                        );
                        assert_eq!(output(rt), Data::U64(n));
                    }
                },
            );
        }
    });
}

fn tag_source() -> String {
    qualify(
        C,
        &[
            (
                "~result<u64> := 0u64",
                "~result := (0u64, 0u64, 0u64, 0u64)",
            ),
            ("result = x + y }", "result = (1u64, x, y, 0u64) }"),
            ("result = x * y }", "result = (2u64, x, y, 0u64) }"),
            ("result = x + y + z }", "result = (3u64, x, y, z) }"),
        ],
    )
}

#[test]
fn activation_tree_latest_tagged_arrival() {
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b", "c"],
    };
    let rows: &[(&[&[(&str, u64)]], u64)] = &[
        (&[&[("a", 2)], &[("b", 3)], &[("c", 10)]], 30),
        (&[&[("b", 3)], &[("a", 2)], &[("c", 10)]], 12),
        (&[&[("a", 2), ("b", 3)], &[("c", 10)]], 15),
        (&[&[("a", 2), ("b", 3)], &[("b", 4)], &[("c", 10)]], 40),
        (&[&[("c", 10)], &[("b", 3), ("a", 2)]], 15),
        (&[&[("c", 8)], &[("c", 10)], &[("a", 2)]], 12),
        (&[&[("b", 3), ("c", 10), ("a", 2)]], 15),
        (&[&[("a", 2)], &[("b", 3)]], 0),
    ];
    crate::each_recovery_executor(|ex, opt| {
        // Publish all the bound data in a companion run. The first lane
        // is the selected tag (a=1, b=2, both=3), the second is c.
        let witness = tag_source();
        let tags = [
            [2, 10, 3, 0],
            [1, 10, 2, 0],
            [3, 10, 2, 3],
            [2, 10, 4, 0],
            [3, 10, 2, 3],
            [1, 10, 2, 0],
            [3, 10, 2, 3],
            [0, 0, 0, 0],
        ];
        for (i, &(turns, expected)) in rows.iter().enumerate() {
            for (variant, source) in [("tag", witness.as_str()), ("value", C)] {
                on_products(
                    ex,
                    opt,
                    source,
                    Default::default(),
                    builder,
                    Some(feed),
                    None,
                    |rt, load| {
                        let value = |n, fields: [u64; 4]| {
                            if variant == "tag" {
                                Data::Tuple(Box::new(fields.map(Data::U64)))
                            } else {
                                Data::U64(n)
                            }
                        };
                        let actual = |rt: &MechRuntime| match output(rt) {
                            Data::U64(x) => serde_json::json!(x),
                            Data::Tuple(xs) => serde_json::json!(
                                xs.iter()
                                    .map(|v| match v {
                                        Data::U64(x) => *x,
                                        _ => panic!(),
                                    })
                                    .collect::<Vec<_>>()
                            ),
                            _ => panic!(),
                        };
                        for (j, &fields) in turns.iter().enumerate() {
                            assert_eq!(numbered_batch(rt, fields, j as u64 + 1).unwrap(), 1);
                            let done = j + 1 == turns.len();
                            let probe = rt.resident_production_probe();
                            assert_eq!(probe.activation_firings, u64::from(done && expected != 0));
                            assert_eq!(probe.activation_guards, 0);
                            assert_eq!(probe.activation_snapshots, (j + 1) as u64);
                            assert_eq!(
                                output(rt),
                                if done {
                                    value(expected, tags[i])
                                } else {
                                    value(0, [0; 4])
                                }
                            );
                        }
                        let p = rt.resident_production_probe();
                        let first = actual(rt);
                        let mut deltas = Vec::new();
                        let mut continuation = Vec::new();
                        let held = expected == 0;
                        let last = if held { ("c", 10) } else { ("a", 8) };
                        for (step, input) in [("c", 10), last].into_iter().enumerate() {
                            let before = rt.resident_production_probe().activation_firings;
                            let version = (turns.len() + step + 1) as u64;
                            assert_eq!(numbered_batch(rt, &[input], version).unwrap(), 1);
                            let now = rt.resident_production_probe();
                            let delta = now.activation_firings - before;
                            assert_eq!(delta, u64::from((step == 0) == held));
                            assert_eq!(now.activation_guards, 0);
                            let wanted = if held {
                                value(30, [2, 10, 3, 0])
                            } else if step == 0 {
                                value(expected, tags[i])
                            } else {
                                value(18, [1, 10, 8, 0])
                            };
                            assert_eq!(output(rt), wanted);
                            deltas.push(delta);
                            continuation.push(actual(rt));
                        }
                        let stats = ex.stats();
                        load.record(ex,opt,&format!("C{}",i+1),variant,serde_json::json!({
                        "versioned_batches":turns.len()+2,
                        "first":first,"fires":p.activation_firings,"guards":p.activation_guards,
                        "snapshots":p.activation_snapshots,"next_firings":deltas,
                        "next_output":actual(rt),"continuation":continuation,"host":stats.host_lanes,
                        "dispatched":stats.dispatched_lanes,"dispatches":stats.dispatched_kernels,
                        "readbacks":stats.device_readbacks
                    }));
                    },
                );
            }
        }
    });
}

#[test]
fn activation_tree_three_way_sampled_guard() {
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b", "c", "limit"],
    };
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, D, Default::default(), &[], Some(feed), |rt| {
            let cycle = [("a", 2), ("b", 3), ("c", 6)];
            for order in [
                [2, 0, 1],
                [0, 1, 2],
                [0, 2, 1],
                [1, 0, 2],
                [1, 2, 0],
                [2, 1, 0],
            ] {
                let before = output(rt);
                let count = |rt: &MechRuntime| {
                    let p = rt.resident_production_probe();
                    (p.activation_firings, p.activation_guards)
                };
                let initial = count(rt);
                batch(rt, INTS, [("limit", Input::U64(5))]).unwrap();
                assert_eq!(output(rt), before);
                for &i in &order {
                    assert_eq!(count(rt), initial);
                    numbers(rt, &[cycle[i]]);
                }
                assert_eq!(count(rt), (initial.0 + 1, initial.1 + 1));
                assert_eq!(output(rt), Data::U64(11));
                let fallback = [("a", 2), ("b", 3), ("c", 5)];
                for i in order {
                    assert_eq!(count(rt), (initial.0 + 1, initial.1 + 1));
                    numbers(rt, &[fallback[i]]);
                }
                assert_eq!(count(rt), (initial.0 + 2, initial.1 + 2));
                assert_eq!(output(rt), Data::U64(2));
            }
        });
    });
}

#[test]
fn activation_tree_sensor_dimensions() {
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["gps", "imu"],
    };
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, E, Default::default(), &[], Some(feed), |rt| {
            for (path, x, expected) in [("gps", 8., 0.), ("gps", 10., 0.), ("imu", 2., 11.)] {
                assert_eq!(batch(rt, feed.base, [(path, Input::F64(x))]).unwrap(), 1);
                assert_eq!(
                    rt.resident_production_probe().activation_firings,
                    u64::from(path == "imu")
                );
                assert_eq!(
                    output(rt),
                    Data::F64(mech_core::snapshot::F64Bits::from_f64(expected))
                );
            }
        });
    });
}

// Both children of a conjunction must arrive together. Only the complete
// pair can wait on c. Parentheses also keep the inner comma independent.
#[test]
fn activation_tree_nested_and_aliased() {
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b", "c"],
    };
    let header = C.split_once("~> c").unwrap().0;
    crate::each_recovery_executor(|ex, opt| {
        for (trigger, count) in [("(a && b), c", 0), ("(a, b), c", 1)] {
            let source = format!(
                "{header}~> {trigger}\n  | ((x, y), z) => {{ result = x + y + z }}\nresult"
            );
            on_host(
                ex,
                opt,
                &source,
                Default::default(),
                &[],
                Some(feed),
                |rt| {
                    for f in [("a", 2), ("b", 3), ("c", 10)] {
                        numbers(rt, &[f]);
                    }
                    assert_eq!(rt.resident_production_probe().activation_firings, count);
                    numbers(rt, &[("b", 4), ("a", 3)]);
                    if count == 1 {
                        numbers(rt, &[("c", 10)]);
                    }
                    assert_eq!(output(rt), Data::U64(17));
                    assert_eq!(rt.resident_production_probe().activation_firings, count + 1);
                },
            );
        }
        let source = format!(
            "{header}sample := b\n~> (a || sample) || c\n  | :left(:sample(n)) => {{ result = n }}\n  | * => {{ result = 99u64 }}\nresult"
        );
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                numbers(rt, &[("b", 3)]);
                assert_eq!(output(rt), Data::U64(3));
                numbers(rt, &[("b", 3), ("c", 10)]);
                assert_eq!(output(rt), Data::U64(99));
            },
        );
    });
}

const DUAL: &str = r#"fuse(x<f64 ~ {:fresh(gps), :fresh(imu)}>) => <f64> := x.
@feed := sensor://flight/events{:read(row<f64>), :read(accel<f64>)}
gps := @feed/row
imu := @feed/accel
~total<f64> := 0
~> gps && imu
  | (x,y) => { total = fuse(x + y) }
answer<f64 ~ :on(gps,imu)> := total
answer"#;

fn versioned(
    rt: &mut MechRuntime,
    fields: &[(&str, f64, Option<u64>)],
) -> mech_core::MResult<usize> {
    attested(
        rt,
        "sensor://flight/events",
        fields.iter().map(|&(k, n, v)| (k, Input::F64(n), v)),
    )
}

fn attested<'a>(
    rt: &mut MechRuntime,
    base: &str,
    fields: impl IntoIterator<Item = (&'a str, Input, Option<u64>)>,
) -> mech_core::MResult<usize> {
    let mut updates = Vec::new();
    let mut versions = Vec::new();
    for (path, value, v) in fields {
        let source = RuntimeHostInputSource::new(base, path)?;
        rt.authorize_resident_input(&source)?;
        if let Some(v) = v {
            versions.push((source.clone(), v));
        }
        updates.push(RuntimeHostInputUpdate { source, value });
    }
    let mut packet = RuntimeHostInput::new(updates)?;
    for (source, v) in versions {
        packet = packet.with_sample_version(source, v)?;
    }
    rt.ingress().submit(packet)?;
    Ok(rt.drain_host_inputs(1)?.len())
}

#[test]
fn activation_tree_current_data_follows_each_bound_component() {
    use mech_core::snapshot::F64Bits;
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["row", "accel"],
    };
    let f = |n| Data::F64(F64Bits::from_f64(n));
    crate::each_recovery_executor(|ex, opt| {
        for invalid in [
            DUAL.replace("gps && imu", "gps, imu"),
            DUAL.replace("x + y", "1.0"),
            DUAL.replace("x + y", "y"),
        ] {
            let message = mech_engine::draft16::Module::compile("main", &invalid, &[]).unwrap_err();
            assert!(message.contains(":fresh("), "{message}");
        }
        on_host(ex, opt, DUAL, Default::default(), &[], Some(feed), |rt| {
            let joint = |a, b| [("row", 10., a), ("accel", 2., b)];
            versioned(rt, &[("row", 10., Some(1))]).unwrap();
            assert_eq!(rt.resident_production_probe().activation_firings, 0);
            assert_eq!(rt.resident_production_probe().live_sample_checks, 0);
            assert!(versioned(rt, &joint(Some(2), None)).is_err());
            assert_eq!(output(rt), f(0.));
            versioned(rt, &joint(Some(2), Some(1))).unwrap();
            assert_eq!(output(rt), f(12.));
            assert!(versioned(rt, &joint(Some(2), Some(2))).is_err());
            versioned(rt, &joint(Some(3), Some(2))).unwrap();
            assert_eq!(output(rt), f(12.));
        });
    });
}

#[test]
fn activation_tree_unselected_arithmetic_is_lazy() {
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b", "c"],
    };
    crate::each_recovery_executor(|ex, opt| {
        let source = C.replace("x + y }", "x / (y - y) }");
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                numbers(rt, &[("b", 3), ("c", 10)]);
                assert_eq!(output(rt), Data::U64(30));
                assert!(batch(rt, INTS, [("a", Input::U64(2)), ("c", Input::U64(10))]).is_err());
                assert_eq!(output(rt), Data::U64(30));
            },
        );
    });
}

#[test]
fn activation_tree_failure_retries_one_delivery() {
    use crate::writer_parity::Sink;
    use mech_runtime::{BasicCapability, CapabilityId, ResidentDurabilityPolicy::Volatile};
    use std::sync::Arc;
    let source = format!(
        r#"+> @out := cli/stdout
<logger> := <@{{:write(line<string>)}}>
deliver(@o<logger>, n<u64>, divisor<u64>) => (v<u64>) :=
  @o/line <- "b"
  v := n / divisor.
{}"#,
        C.replace(":read(c<u64>)", ":read(c<u64>), :read(limit<u64>)")
            .replace("c := @feed/c", "c := @feed/c\nlimit := @feed/limit")
            .replace("result = x * y", "result = deliver(@out, x * y, limit)")
            .replace("result = x + y }", "result = deliver(@out, x + y, y - y) }")
    );
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b", "c", "limit"],
    };
    let build = |sink| {
        feed.install(builder())
            .resource_provider(Box::new(mech_terminal::CliResourceProvider::new(sink)))
    };
    crate::each_recovery_executor(|ex, opt| {
        let product = build(Sink::default())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&source)
            .unwrap();
        let artifact = product.artifact();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
        for route in [Route::Source, Route::Artifact, Route::Bytecode] {
            let sink = Sink::default();
            let mut rt = build(sink.clone()).build().unwrap();
            rt.set_graph_optimizations(opt);
            feed.grant(&mut rt);
            let subject = rt.runtime_context().unwrap().subject().to_owned();
            rt.grant_capability(Arc::new(BasicCapability::from_keys(
                CapabilityId(90),
                subject,
                "cli://cli/stdout/line",
                ["write"],
            )))
            .unwrap();
            ex.with(|| {
                match route {
                    Route::Source=>rt.load_source_program(&source,Volatile),
                    Route::Artifact=>rt.load_compiled_program(artifact.clone(),Volatile),
                    Route::Bytecode=>rt.load_bytecode_program(&bytes,Volatile),
                }.unwrap();
                let sent=||sink.0.lock().unwrap().len();
                batch(&mut rt,INTS,[("limit",Input::U64(0))]).unwrap();
                numbers(&mut rt,&[("a",2)]);
                numbers(&mut rt,&[("b",3)]);
                assert_eq!(sent(),0);
                let err=batch(&mut rt,INTS,[("c",Input::U64(10))]).unwrap_err();
                assert!(err.kind_message().contains("Arithmetic"),"{err:?}");
                assert_eq!(sent(),0);
                assert_eq!(output(&rt),Data::U64(0));
                batch(&mut rt,INTS,[("limit",Input::U64(1))]).unwrap();
                numbers(&mut rt,&[("c",10)]);
                assert_eq!(output(&rt),Data::U64(30));
                assert_eq!(sent(),1);
                assert_eq!(rt.resident_staged_effect_count(),Some(1));
                numbers(&mut rt,&[("c",10)]);
                assert_eq!(output(&rt),Data::U64(30));
                assert_eq!(sent(),1);
                numbers(&mut rt,&[("a",2),("b",3)]);
                assert_eq!(output(&rt),Data::U64(15));
                assert_eq!(rt.resident_staged_effect_count(),Some(0));
                assert_eq!(sent(),1);
                eprintln!("C {route:?} arithmetic abort prior=0 sent=0 retry=30 sent=1 next-c=waiting both=15 sent=1");
            });
        }
    });
}

fn numbered(
    rt: &mut MechRuntime,
    key: &'static str,
    n: u64,
    version: u64,
) -> mech_core::MResult<usize> {
    numbered_batch(rt, &[(key, n)], version)
}

#[test]
fn activation_tree_replay_is_not_an_arrival() {
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b", "c"],
    };
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, C, Default::default(), &[], Some(feed), |rt| {
            numbered(rt, "a", 2, 1).unwrap();
            numbered(rt, "c", 10, 1).unwrap();
            assert_eq!(output(rt), Data::U64(12));
            numbered(rt, "b", 3, 1).unwrap();
            for n in [10, 99] {
                let err = numbered(rt, "c", n, 1).unwrap_err();
                assert!(err.kind_message().contains("committed version"), "{err:?}");
                assert_eq!(rt.resident_production_probe().activation_firings, 1);
                assert_eq!(output(rt), Data::U64(12));
            }
            numbered(rt, "c", 10, 2).unwrap();
            assert_eq!(rt.resident_production_probe().activation_firings, 2);
            assert_eq!(output(rt), Data::U64(30));
        });
    });
}

#[test]
fn activation_tree_only_selected_data_supplies_current_origin() {
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["row", "accel"],
    };
    let f = |n| Data::F64(mech_core::snapshot::F64Bits::from_f64(n));
    let direct = DUAL
        .replace("{:fresh(gps), :fresh(imu)}",":fresh(gps)")
        .replace("gps && imu","gps || imu")
        .replace("| (x,y) => { total = fuse(x + y) }","| :gps(x) => { total = fuse(x) }\n  | :imu(y) => { total = y }\n  | :both((x,y)) => { total = fuse(x) + y }");
    let alias = direct
        .replace("~> gps", "fix := gps\nsample := fix\n~> sample")
        .replace(":gps(x)", ":sample(x)");
    for source in [&direct, &alias] {
        for invalid in [
            source.replace("total = y }", "total = fuse(y) }"),
            source.replace("fuse(x) + y", "fuse(y) + x"),
            source.replace("fuse(x) }", "fuse(1.0) }"),
        ] {
            let message = mech_engine::draft16::Module::compile("main", &invalid, &[]).unwrap_err();
            assert!(message.contains(":fresh(gps)"), "{message}");
        }
        crate::each_recovery_executor(|ex, opt| {
            on_host(ex, opt, source, Default::default(), &[], Some(feed), |rt| {
                versioned(rt, &[("accel", 2., None)]).unwrap();
                assert_eq!(rt.resident_production_probe().live_sample_checks, 0);
                assert_eq!(output(rt), f(2.));
                let err = versioned(rt, &[("row", 10., None)]).unwrap_err();
                assert!(err.kind_message().contains(":fresh(gps)"), "{err:?}");
                assert_eq!(output(rt), f(2.));
                versioned(rt, &[("row", 10., Some(1))]).unwrap();
                assert_eq!(output(rt), f(10.));
                versioned(rt, &[("accel", 2., None), ("row", 10., Some(2))]).unwrap();
                assert_eq!(output(rt), f(12.));
            });
        });
    }
}

#[cfg(all(feature = "resident-recovery", unix))]
fn activation_restarts(label: &str, run: impl Fn(Optimizations, &std::path::Path, usize)) {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let path = std::env::temp_dir().join(format!(
            "mech-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        run(opt, &path, 4 * 1024 * 1024);
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[cfg(all(feature = "resident-recovery", unix))]
fn suspended_pair() -> String {
    let carry = r#"#Pending(value<f64>) => <f64>
  | :Start
  | :Saved
  | :Done.
#Pending(value) -> :Start
  :Start ~> :Saved
  :Saved ~> :Done
  :Done => value.
"#;
    format!(
        "{carry}{}#Pending(answer)",
        DUAL.strip_suffix("answer").unwrap()
    )
}

#[cfg(all(feature = "resident-recovery", unix))]
#[test]
fn activation_tree_restores_each_committed_yield_without_replaying_the_joint_sample() {
    use mech_runtime::ResidentDurabilityPolicy::SynchronousDurable;
    // The result is a frozen lexical argument. Only the machine state and
    // that value can survive a yield, never the observation's authority.
    let source = suspended_pair();
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["row", "accel"],
    };
    let document = declared_document(&source);
    let joint = |v| [("row", 10., Some(v)), ("accel", 2., Some(v))];
    activation_restarts("continuation", |opt, path, limit| {
        let open = |max_steps| {
            let mut config = mech_runtime::RuntimeConfig::default();
            config.limits.max_steps_per_turn = max_steps;
            let mut rt = feed.install(builder()).config(config).build().unwrap();
            rt.set_graph_optimizations(opt);
            feed.grant(&mut rt);
            rt
        };
        let product = feed
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_document_artifact(&document)
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        let mut first = open(Some(1));
        first.create_resident_journal(path, limit).unwrap();
        first
            .load_compiled_program(product.artifact().clone(), SynchronousDurable)
            .unwrap();
        let error = versioned(&mut first, &joint(1)).unwrap_err();
        assert!(
            format!("{error:?}").contains("continuation wakeup limit exhausted"),
            "{error:?}"
        );
        assert_eq!(first.resident_production_probe().activation_firings, 1);
        assert_eq!(first.resident_production_probe().live_sample_checks, 2);
        drop(first);

        // The same shape and declaration names do not authorize another
        // body to consume a frame saved by this program.
        let changed = declared_document(&source.replace(":Done => value.", ":Done => value + 1."));
        let mut stale = open(None);
        stale.resume_resident_journal(path, limit).unwrap();
        let denied = stale
            .load_document_program(&changed, SynchronousDurable)
            .unwrap_err();
        assert!(
            denied.kind_message().contains("another program revision"),
            "{denied:?}"
        );
        assert_eq!(stale.resident_production_probe().resident_turns, 0);
        drop(stale);

        // Loading the committed continuation finishes the final transition.
        // A second reopen has no pending work. Both must retain the latest
        // accepted versions, independently of the equal payloads below.
        let expected = Data::F64(mech_core::snapshot::F64Bits::from_f64(12.));
        for resumed in [true, false] {
            let mut rt = open(None);
            rt.resume_resident_journal(path, limit).unwrap();
            if resumed {
                rt.load_bytecode_program(&bytes, SynchronousDurable)
                    .unwrap();
            } else {
                rt.load_document_program(&document, SynchronousDurable)
                    .unwrap();
            }
            assert_eq!(output(&rt), expected);
            let probe = rt.resident_production_probe();
            assert_eq!(probe.activation_firings, 0);
            assert_eq!(probe.live_sample_checks, 0);
            assert_eq!(probe.resident_turns, u64::from(resumed));
            assert!(versioned(&mut rt, &joint(1)).is_err());
            assert_eq!(output(&rt), expected);
            if !resumed {
                versioned(&mut rt, &joint(2)).unwrap();
                assert_eq!(rt.resident_production_probe().activation_firings, 1);
                assert_eq!(rt.resident_production_probe().live_sample_checks, 2);
                assert_eq!(output(&rt), expected);
            }
        }
    });
}

#[cfg(all(feature = "resident-recovery", unix))]
#[test]
fn activation_tree_journal_binds_same_schema_captures_and_queue_ranks() {
    use crate::writer_parity::Sink;
    use mech_core::snapshot::F64Bits;
    use mech_runtime::{
        BasicCapability, CapabilityId, ResidentDurabilityPolicy::SynchronousDurable,
    };
    use std::{fs, sync::Arc};

    let source = format!(
        r#"+> @out := cli/stdout
#Pending(value<f64>) => <f64>
  | :Start
  | :Saved
  | :Done.
#Pending(value) -> :Start
  :Start ~> :Saved
  :Saved ~> :Done
  :Done => value.
{}
left := #Pending(answer)
right := #Pending(answer + 1.0)
(left, right)"#,
        DUAL.strip_suffix("answer").unwrap().replace(
            "total = fuse(x + y) }",
            "total = fuse(x + y)\n    @out/line <- \"joint\" }",
        )
    );
    let document = declared_document(&source);
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["row", "accel"],
    };
    let joint = [("row", 10., Some(1)), ("accel", 2., Some(1))];
    let build = |sink| {
        feed.install(builder())
            .resource_provider(Box::new(mech_terminal::CliResourceProvider::new(sink)))
    };
    activation_restarts("ranked-roots", |opt, path, limit| {
        let open = |sink: &Sink, max_steps| {
            let mut config = mech_runtime::RuntimeConfig::default();
            config.limits.max_steps_per_turn = max_steps;
            let mut rt = build(sink.clone()).config(config).build().unwrap();
            rt.set_graph_optimizations(opt);
            feed.grant(&mut rt);
            let subject = rt.runtime_context().unwrap().subject().to_owned();
            rt.grant_capability(Arc::new(BasicCapability::from_keys(
                CapabilityId(90),
                subject,
                "cli://cli/stdout/line",
                ["write"],
            )))
            .unwrap();
            rt
        };
        let product = build(Sink::default())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_document_artifact(&document)
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();

        let uninterrupted = Sink::default();
        let mut original = open(&uninterrupted, None);
        original.create_resident_journal(path, limit).unwrap();
        original
            .load_document_program(&document, SynchronousDurable)
            .unwrap();
        versioned(&mut original, &joint).unwrap();
        let expected = output(&original);
        assert_eq!(
            expected,
            Data::Tuple([12., 13.].map(|v| Data::F64(F64Bits::from_f64(v))).into())
        );
        let emitted = uninterrupted.0.lock().unwrap().clone();
        assert_eq!(emitted.len(), 1);
        let trace = original.resident_production_probe();
        assert_eq!(trace.activation_firings, 1);
        assert_eq!(trace.live_sample_checks, 2);
        drop(original);

        let path = path.join("interrupted");
        let sink = Sink::default();
        let mut interrupted = open(&sink, Some(1));
        interrupted.create_resident_journal(&path, limit).unwrap();
        interrupted
            .load_compiled_program(product.artifact().clone(), SynchronousDurable)
            .unwrap();
        let error = versioned(&mut interrupted, &joint).unwrap_err();
        assert!(
            format!("{error:?}").contains("continuation wakeup limit exhausted"),
            "{error:?}"
        );
        let before = interrupted.resident_production_probe();
        assert_eq!(before.activation_firings, trace.activation_firings);
        assert_eq!(before.live_sample_checks, trace.live_sample_checks);
        assert_eq!(*sink.0.lock().unwrap(), emitted);
        drop(interrupted);

        // Change only the two serialized fields, retaining the original
        // envelope. Both arrangements satisfy the per-root type and order
        // checks. The coordinator checks the whole committed image first.
        let current = path.join("current");
        let saved = fs::read(&current).unwrap();
        let header = b"MECHTX01".len() + 32;
        assert!(saved.starts_with(b"MECHTX01"));
        let body = std::str::from_utf8(&saved[header..]).unwrap();
        let roots = body.find("\"continuations\":[").unwrap();
        let fields = |key: &str| {
            let mut pairs = body[roots..].match_indices(key).map(|(at, _)| {
                let start = roots + at + key.len();
                let mut stream = serde_json::Deserializer::from_str(&body[start..])
                    .into_iter::<serde_json::Value>();
                let value = stream.next().unwrap().unwrap();
                (header + start..header + start + stream.byte_offset(), value)
            });
            [pairs.next().unwrap(), pairs.next().unwrap()]
        };
        let ranks = fields("\"pending\":{\"order\":");
        assert_eq!(ranks[0].1, 1);
        assert_eq!(ranks[1].1, 0);
        let captures = fields("\"captures\":[");
        assert!(captures[0].1["schema"].is_number(), "{captures:?}");
        assert_eq!(captures[0].1["schema"], captures[1].1["schema"]);
        assert_ne!(captures[0].1["data"], captures[1].1["data"]);
        for [(a, _), (b, _)] in [ranks, captures] {
            let mut changed = saved.clone();
            changed.splice(b.clone(), saved[a.clone()].iter().copied());
            changed.splice(a, saved[b].iter().copied());
            assert_ne!(changed, saved);
            serde_json::from_slice::<serde_json::Value>(&changed[header..]).unwrap();
            fs::write(&current, changed).unwrap();
            let mut denied = open(&sink, None);
            denied.resume_resident_journal(&path, limit).unwrap();
            let error = denied
                .load_bytecode_program(&bytes, SynchronousDurable)
                .unwrap_err();
            assert!(error.kind_message().contains("checksum"), "{error:?}");
            assert_eq!(denied.resident_production_probe().resident_turns, 0);
            assert_eq!(*sink.0.lock().unwrap(), emitted);
        }
        fs::write(&current, saved).unwrap();
        for pending in [true, false] {
            let mut restarted = open(&sink, None);
            restarted.resume_resident_journal(&path, limit).unwrap();
            restarted
                .load_bytecode_program(&bytes, SynchronousDurable)
                .unwrap();
            assert_eq!(output(&restarted), expected);
            let after = restarted.resident_production_probe();
            assert_eq!(
                after.resident_turns,
                if pending {
                    trace.resident_turns - before.resident_turns
                } else {
                    0
                }
            );
            assert_eq!(after.activation_firings, 0);
            assert_eq!(after.live_sample_checks, 0);
            assert_eq!(*sink.0.lock().unwrap(), emitted);
        }
    });
}

#[cfg(all(feature = "resident-recovery", unix))]
#[test]
fn activation_tree_restart_keeps_last_complete_tag() {
    use mech_runtime::ResidentDurabilityPolicy::SynchronousDurable;
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b", "c"],
    };
    activation_restarts("pending", |opt, path, limit| {
        let open = || {
            let mut rt = feed.install(builder()).build().unwrap();
            rt.set_graph_optimizations(opt);
            feed.grant(&mut rt);
            rt
        };
        let product = feed
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(C)
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        let mut first = open();
        first.create_resident_journal(path, limit).unwrap();
        first.load_source_program(C, SynchronousDurable).unwrap();
        numbered(&mut first, "a", 2, 1).unwrap();
        numbered(&mut first, "b", 3, 1).unwrap();
        drop(first);
        for (consumed, prior) in [(false, 0), (true, 30)] {
            let mut rt = open();
            rt.resume_resident_journal(path, limit).unwrap();
            rt.load_bytecode_program(&bytes, SynchronousDurable)
                .unwrap();
            assert_eq!(output(&rt), Data::U64(prior));
            if consumed {
                assert!(numbered(&mut rt, "b", 3, 1).is_err());
                numbered(&mut rt, "c", 11, 2).unwrap();
                assert_eq!(rt.resident_production_probe().activation_firings, 0);
                assert_eq!(output(&rt), Data::U64(30));
                numbered(&mut rt, "a", 2, 2).unwrap();
                assert_eq!(output(&rt), Data::U64(13));
            } else {
                numbered(&mut rt, "c", 10, 1).unwrap();
                assert_eq!(output(&rt), Data::U64(30));
            }
            assert_eq!(rt.resident_production_probe().activation_firings, 1);
        }
    });
}

#[test]
fn activation_tree_decode_rejects_swapped_protected_ports() {
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["row", "accel"],
    };
    crate::each_recovery_executor(|_, opt| {
        let program = feed
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(DUAL)
            .unwrap();
        let mut sections =
            mech_engine::encode_program_artifact_sections(program.artifact()).unwrap();
        let nodes: serde_json::Value = serde_json::from_slice(&sections.nodes).unwrap();
        assert_eq!(nodes["revision"], 24);
        for mutation in 0..3 {
            let mut wire = nodes.clone();
            let tree = wire["nodes"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find_map(|n| n["body"].get_mut("Trigger"))
                .unwrap()
                .as_array_mut()
                .unwrap();
            match mutation {
                0 => tree.swap(0, 1),
                1 => tree[0]["Input"]["producer"][1] = serde_json::json!("another-fix"),
                _ => wire["revision"] = serde_json::json!(23),
            }
            sections.nodes = serde_json::to_vec(&wire).unwrap();
            let reason = mech_engine::decode_program_artifact_sections(&sections)
                .err()
                .expect("changed graph must be rejected");
            let category = if mutation < 2 {
                "trigger producer does not match its linked sample"
            } else {
                "graph revision"
            };
            assert!(format!("{reason:?}").contains(category), "{reason:?}");
            eprintln!("activation mutation {mutation} {reason:?}");
        }
    });
}

#[test]
fn activation_tree_suspension_expires_data_and_consumes_once() {
    // The state machine yields through a separate execution of the existing
    // continuation route. No input may be replayed as a wakeup on resume.
    let carry = r#"#Pending(x<f64>) => <f64>
  | :Start(x<f64>)
  | :Saved(x<f64>).
#Pending(x) -> :Start(x)
  :Start(x) ~> :Saved(x)
  :Saved(x) => x.
"#;
    let checked = format!(
        "{carry}{}#Pending(answer)",
        DUAL.strip_suffix("answer").unwrap()
    );
    let stale = checked.replace(":Saved(x) => x.", ":Saved(x) => fuse(x).");
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["row", "accel"],
    };
    crate::each_recovery_executor(|ex, opt| {
        let error = feed
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&stale)
            .err()
            .expect("expired simultaneous evidence");
        assert!(
            error
                .kind_message()
                .contains("requires {:fresh(gps), :fresh(imu)}"),
            "{error:?}"
        );
        let document = declared_document(&checked);
        on_resolved_input(
            ex,
            opt,
            &checked,
            Default::default(),
            builder,
            Some(feed),
            Some(&document),
            |rt| {
                let joint = |v| [("row", 10., Some(v)), ("accel", 2., Some(v))];
                for v in 1..=2 {
                    versioned(rt, &joint(v)).unwrap();
                    let p = rt.resident_production_probe();
                    assert_eq!(p.activation_firings, v);
                    assert_eq!(p.live_sample_checks, 2 * v);
                    assert_eq!(
                        output(rt),
                        Data::F64(mech_core::snapshot::F64Bits::from_f64(12.))
                    );
                    assert!(versioned(rt, &joint(v)).is_err());
                }
            },
        );
    });
    let source = format!(
        "{}{}",
        carry.replace("f64", "u64"),
        C.strip_suffix("result\n").unwrap().to_owned() + "#Pending(result)"
    );
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b", "c"],
    };
    crate::each_recovery_executor(|ex, opt| {
        let document = declared_document(&source);
        on_resolved_input(
            ex,
            opt,
            &source,
            Default::default(),
            builder,
            Some(feed),
            Some(&document),
            |rt| {
                for (k, v, n) in [
                    ("a", 2, 0),
                    ("b", 3, 0),
                    ("c", 10, 30),
                    ("c", 11, 30),
                    ("a", 2, 13),
                ] {
                    numbers(rt, &[(k, v)]);
                    let held = rt
                        .root_symbol_value("result")
                        .unwrap()
                        .value()
                        .canonical_data_draft()
                        .unwrap();
                    assert_eq!(held, Data::U64(n));
                    if n != 0 {
                        assert_eq!(output(rt), Data::U64(n), "after {k}({v})");
                    }
                }
                assert_eq!(rt.resident_production_probe().activation_firings, 2);
            },
        );
    });
}

#[test]
fn activation_tree_precedence_collisions_and_static_captures() {
    let header = C.split_once("~> c").unwrap().0;
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b", "c"],
    };
    let precedence = format!(
        "{header}~> a || b && c\n  | (:a(x), z) => {{ result = x + z }}\n  | (:b(y), z) => {{ result = y * z }}\n  | (:both((x,y)), z) => {{ result = x + y + z }}\nresult"
    );
    let grouped = format!(
        "{header}~> a || (b && c)\n  | :left(x) => {{ result = x }}\n  | :right((y,z)) => {{ result = y * z }}\n  | :both((x,(y,z))) => {{ result = x + y * z }}\nresult"
    );
    let header = header
        .replace(", :read(c<u64>)", "")
        .replace("c := @feed/c\n", "");
    let collision = format!(
        "{header}both := b\n~> a || both\n  | :left(x) => {{ result = x }}\n  | :right(y) => {{ result = y }}\n  | :both((x,y)) => {{ result = x + y }}\nresult"
    );
    let header = header
        .replace(":read(a<u64>), ", "")
        .replace("a := @feed/a\n", "");
    let initial = format!(
        "{header}fixed-value := 3u64\n~> fixed-value || b\n  | :b(y) => {{ result = y }}\n  | * => {{ result = 99u64 }}\nresult"
    );
    crate::each_recovery_executor(|ex, opt| {
        on_host(
            ex,
            opt,
            &precedence,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                numbers(rt, &[("a", 2)]);
                numbers(rt, &[("c", 10)]);
                assert_eq!(rt.resident_production_probe().activation_firings, 0);
                numbers(rt, &[("a", 2), ("c", 10)]);
                assert_eq!(output(rt), Data::U64(12));
                numbers(rt, &[("b", 3), ("c", 10)]);
                assert_eq!(output(rt), Data::U64(30));
                numbers(rt, &[("a", 2), ("b", 3), ("c", 10)]);
                assert_eq!(output(rt), Data::U64(15));
            },
        );
        on_host(
            ex,
            opt,
            &grouped,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                numbers(rt, &[("a", 2)]);
                assert_eq!(output(rt), Data::U64(2));
                numbers(rt, &[("b", 3)]);
                numbers(rt, &[("c", 10)]);
                assert_eq!(rt.resident_production_probe().activation_firings, 1);
                numbers(rt, &[("b", 3), ("c", 10)]);
                assert_eq!(output(rt), Data::U64(30));
                numbers(rt, &[("c", 10), ("a", 2), ("b", 3)]);
                assert_eq!(output(rt), Data::U64(32));
            },
        );
        on_host(
            ex,
            opt,
            &collision,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                numbers(rt, &[("b", 3)]);
                assert_eq!(output(rt), Data::U64(3));
                numbers(rt, &[("a", 2), ("b", 3)]);
                assert_eq!(output(rt), Data::U64(5));
            },
        );
        on_host(
            ex,
            opt,
            &initial,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                assert_eq!(rt.resident_production_probe().activation_firings, 0);
                numbers(rt, &[("b", 2)]);
                assert_eq!(output(rt), Data::U64(2));
            },
        );
    });
}

#[test]
fn activation_tree_review_shared_observers_reject_replay() {
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b"],
    };
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, A, Default::default(), &[], Some(feed), |rt| {
            numbered(rt, "a", 2, 1).unwrap();
            for n in [2, 9] {
                let err = numbered(rt, "a", n, 1).unwrap_err();
                assert!(err.kind_message().contains("committed version"), "{err:?}");
            }
            numbered(rt, "b", 3, 1).unwrap();
            assert_eq!(
                output(rt),
                Data::Tuple(vec![Data::U64(0), Data::U64(5)].into())
            );
            assert_eq!(rt.resident_production_probe().activation_firings, 1);
        });
    });
}

#[test]
fn activation_tree_review_mixed_tick_is_an_explicit_step() {
    let feed = SampleFeed {
        base: INTS,
        fields: &["a"],
    };
    let src = r#"@feed := sensor://activation/integers{:read(a<u64>)}
a := @feed/a
~out<u64> := 0
~> tick || a
  | :a(n) => { out = n }
  | :tick(true) => { out = 10u64 }
  | * => { out = 99u64 }
out"#;
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, src, Default::default(), &[], Some(feed), |rt| {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U64(10));
            numbers(rt, &[("a", 7)]);
            assert_eq!(output(rt), Data::U64(7));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U64(10));
            numbers(rt, &[("a", 11)]);
            assert_eq!(output(rt), Data::U64(11));
            assert_eq!(rt.resident_production_probe().activation_firings, 4);
        });
    });
}

#[test]
fn activation_tree_review_aborted_capture_never_reaches_guard() {
    let feed = SampleFeed {
        base: "sensor://activation/mixed",
        fields: &["a", "b"],
    };
    let src = format!(
        "{}\n~> a || b\n  | :a(n), b => {{ out = n + 100u64 }}\n  | :a(n) => {{ out = n }}\n  | :b(true) => {{ out = out / (out - out) }}\n  | * => {{ out = 0u64 }}\nout",
        B.split_once("~>").unwrap().0
    );
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, &src, Default::default(), &[], Some(feed), |rt| {
            let b = |rt: &mut MechRuntime, v| batch(rt, feed.base, [("b", Input::Bool(v))]);
            let a = |rt: &mut MechRuntime| batch(rt, feed.base, [("a", Input::U64(2))]);
            assert!(b(rt, true).is_err());
            let first = a(rt);
            assert!(
                first.is_err(),
                "absent b read as {:?} after abort",
                output(rt)
            );
            b(rt, false).unwrap();
            assert!(b(rt, true).is_err());
            a(rt).unwrap();
            assert_eq!(output(rt), Data::U64(2));
        });
    });
}

#[test]
fn activation_tree_review_direct_conjuncts_have_current_data() {
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["row", "accel"],
    };
    let src = DUAL.replace(
        "\n  | (x,y) => { total = fuse(x + y)",
        " { total = fuse(gps + imu)",
    );
    for op in [",", "||"] {
        let negative = src.replace("&&", op);
        let error = mech_engine::draft16::Module::compile("main", &negative, &[]).unwrap_err();
        assert!(error.contains(":fresh("), "{error}");
    }
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, &src, Default::default(), &[], Some(feed), |rt| {
            assert!(versioned(rt, &[("row", 10., Some(1)), ("accel", 2., None)]).is_err());
            let failed = rt.resident_production_probe().live_sample_checks;
            assert_eq!(failed, 2);
            versioned(rt, &[("row", 10., Some(1)), ("accel", 2., Some(1))]).unwrap();
            assert_eq!(
                output(rt),
                Data::F64(mech_core::snapshot::F64Bits::from_f64(12.))
            );
            assert_eq!(
                rt.resident_production_probe().live_sample_checks - failed,
                2
            );
        });
    });
}

#[test]
fn activation_tree_review_bound_tick_remains_a_producer() {
    let feed = SampleFeed {
        base: "sensor://activation/mixed",
        fields: &["a", "tick"],
    };
    let source = B
        .replace("b<bool>", "tick<bool>")
        .replace("b := @feed/b", "tick := @feed/tick")
        .replace("a || b", "a || tick")
        .replace(":b(", ":tick(");
    crate::each_recovery_executor(|ex, opt| {
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                batch(rt, feed.base, [("a", Input::U64(7))]).unwrap();
                assert_eq!(output(rt), Data::U64(7));
                batch(rt, feed.base, [("tick", Input::Bool(false))]).unwrap();
                assert_eq!(output(rt), Data::U64(0));
                batch(
                    rt,
                    feed.base,
                    [("tick", Input::Bool(true)), ("a", Input::U64(9))],
                )
                .unwrap();
                assert_eq!(output(rt), Data::U64(10));
                assert_eq!(rt.resident_production_probe().activation_firings, 3);
            },
        );
    });
}

const MEASURED_CHOICE: &str = r#"@feed := sensor://flight/events{:read(gps<m>), :read(imu<cm>)}
gps := @feed/gps
imu := @feed/imu
~hit<u64> := 0
~> gps || imu
  | :both((x,x)) => { hit = 1u64 }
  | * => { hit = 0u64 }
hit"#;

#[test]
fn activation_tree_followup_repeated_name_checks_dimensions() {
    let invalid = MEASURED_CHOICE.replace("imu<cm>", "imu<m/s^2>");
    let failure = mech_engine::draft16::Module::compile("main", &invalid, &[])
        .err()
        .expect("incompatible repeated binding was accepted");
    assert!(
        failure.contains("dimension") || failure.contains("unit"),
        "{failure}"
    );
}

#[test]
fn activation_tree_followup_repeated_name_normalizes_units() {
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["gps", "imu"],
    };
    crate::each_recovery_executor(|ex, opt| {
        on_host(
            ex,
            opt,
            MEASURED_CHOICE,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                for (cm, hit) in [(100., 1), (1., 0)] {
                    batch(
                        rt,
                        feed.base,
                        [("gps", Input::F64(1.)), ("imu", Input::F64(cm))],
                    )
                    .unwrap();
                    assert_eq!(output(rt), Data::U64(hit), "1 m and {cm} cm");
                }
            },
        );
    });
}

#[test]
fn activation_tree_followup_arm_blocks_write_distinct_state() {
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b"],
    };
    let source = include_str!("../../../engine/tests/fixtures/activation/split-state.mec");
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, source, Default::default(), &[], Some(feed), |rt| {
            for (fields, want) in [
                (&[("a", 2)][..], 20),
                (&[("b", 3)], 23),
                (&[("b", 6), ("a", 4)], 46),
            ] {
                let prior = rt.resident_production_probe().activation_firings;
                numbers(rt, fields);
                assert_eq!(output(rt), Data::U64(want));
                assert_eq!(rt.resident_production_probe().activation_firings - prior, 1);
            }
        })
    });
}

#[test]
fn activation_tree_followup_alias_uses_same_current_observation() {
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["row", "accel"],
    };
    let source = DUAL.replace("~total", "fix := gps\n~total").replace(
        "\n  | (x,y) => { total = fuse(x + y)",
        " { total = fuse(fix + imu)",
    );
    crate::each_recovery_executor(|ex, opt| {
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                let prior = rt.resident_production_probe().live_sample_checks;
                assert!(versioned(rt, &[("row", 10., Some(1)), ("accel", 2., None)]).is_err());
                let failed = rt.resident_production_probe().live_sample_checks;
                assert_eq!(failed - prior, 2);
                versioned(rt, &[("row", 10., Some(1)), ("accel", 2., Some(1))]).unwrap();
                assert_eq!(
                    output(rt),
                    Data::F64(mech_core::snapshot::F64Bits::from_f64(12.))
                );
                assert_eq!(
                    rt.resident_production_probe().live_sample_checks - failed,
                    2
                );
            },
        );
    });
}

#[test]
fn activation_tree_followup_fixed_producer_dormant_on_explicit_step() {
    let source = "fixed<u64> := 7\n~count<u64> := 0\n~steps<u64> := 0\n~> fixed { count += 1u64 }\n~> tick { steps += 1u64 }\nanswer := count * 10u64 + steps\nanswer";
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, source, Default::default(), &[], None, |rt| {
            for i in 1..=2 {
                let prior = rt.resident_production_probe().activation_firings;
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), Data::U64(i));
                assert_eq!(rt.resident_production_probe().activation_firings - prior, 1);
            }
        });
    });
}

#[test]
fn activation_tree_review_guard_and_block_failure_preserve_pending_state() {
    let feed = SampleFeed {
        base: INTS,
        fields: &["a", "b", "limit", "divisor"],
    };
    let source = include_str!("../../../engine/tests/fixtures/activation/block-retry.mec");
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, source, Default::default(), &[], Some(feed), |rt| {
            // Establish an observable result before the first failed pairing.
            numbers(rt, &[("limit", 1), ("divisor", 1), ("a", 7), ("b", 8)]);
            assert_eq!(output(rt), Data::U64(78));
            let assert_preserved = |rt: &MechRuntime| {
                for (name, n) in [("left", 7), ("right", 8)] {
                    let value = rt.root_symbol_value(name).unwrap();
                    assert_eq!(value.value().canonical_data_draft().unwrap(), Data::U64(n));
                }
                assert_eq!(output(rt), Data::U64(78));
            };
            numbers(rt, &[("limit", 0), ("divisor", 0)]);
            numbers(rt, &[("a", 2)]);
            for phase in ["guard", "second assignment"] {
                let err = batch(rt, INTS, [("b", Input::U64(3))]).unwrap_err();
                assert!(
                    err.kind_message().contains("Arithmetic"),
                    "{phase}: {err:?}"
                );
                assert_preserved(rt);
                numbers(
                    rt,
                    &[(if phase == "guard" { "limit" } else { "divisor" }, 1)],
                );
                assert_preserved(rt);
            }
            numbers(rt, &[("b", 3)]);
            assert_eq!(output(rt), Data::U64(23));
            numbers(rt, &[("b", 5)]);
            assert_eq!(output(rt), Data::U64(23));
            numbers(rt, &[("a", 0)]);
            assert_eq!(output(rt), Data::U64(24));
        });
    });
}

#[test]
fn activation_tree_sensor_pair_uses_the_latest_acceleration_in_either_packet_order() {
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["gps", "imu"],
    };
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, E, Default::default(), &[], Some(feed), |rt| {
            // The reverse of the position replacement fixture. One second
            // after 10 m with a new acceleration of 6 m/s² gives 13 m.
            let mut send = |fields: &[(&'static str, f64)], value, fires| {
                let inputs = fields.iter().map(|&(k, v)| (k, Input::F64(v)));
                assert_eq!(batch(rt, feed.base, inputs).unwrap(), 1);
                assert_eq!(rt.resident_production_probe().activation_firings, fires);
                assert_eq!(
                    output(rt),
                    Data::F64(mech_core::snapshot::F64Bits::from_f64(value))
                );
            };
            send(&[("imu", 2.)], 0., 0);
            send(&[("imu", 6.)], 0., 0);
            send(&[("gps", 10.)], 13., 1);
            send(&[("gps", 8.), ("imu", 4.)], 10., 2);
            send(&[("imu", 4.), ("gps", 8.)], 10., 3);
            send(&[("gps", 20.)], 10., 3);
        });
    });
}

#[test]
fn activation_tree_guarded_gps_consumes_only_the_selected_observation() {
    let feed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["row", "accel"],
    };
    let source = r#"accept(x<f64 ~ :fresh(gps)>) => <f64> := x.
@feed := sensor://flight/events{:read(row<f64>), :read(accel<f64>)}
gps := @feed/row
imu := @feed/accel
~calls<u64> := 0
~last<f64> := 0
~> gps || imu
  | :gps(x), x > 0.0 => {
      last = accept(x)
      calls += 1u64
    }
  | :both((x, y)), x > 0.0 => {
      last = accept(x) + y
      calls += 1u64
    }
  | * => { last = 0.0 }
(last, calls)"#;
    crate::each_recovery_executor(|ex, opt| {
        let mixed = source.replace("last = 0.0", "last = accept(gps)");
        let error = feed
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&mixed)
            .err()
            .expect("the fallback can run on IMU alone");
        assert!(
            error.kind_message().contains("requires :fresh(gps)"),
            "{error:?}"
        );
        on_host(ex, opt, source, Default::default(), &[], Some(feed), |rt| {
            let expected = |last, calls| {
                Data::Tuple(
                    vec![
                        Data::F64(mech_core::snapshot::F64Bits::from_f64(last)),
                        Data::U64(calls),
                    ]
                    .into(),
                )
            };
            assert!(rt.drain_host_inputs(1).unwrap().is_empty());
            for (fields, last, calls, guards) in [
                (vec![("accel", 2., None)], 0., 0, 0),
                (vec![("row", -1., None)], 0., 0, 1),
                (vec![("row", 10., Some(1))], 10., 1, 2),
                (vec![("accel", 2., None)], 0., 1, 2),
                (vec![("accel", 2., None), ("row", 10., Some(2))], 12., 2, 3),
                (vec![("row", 10., Some(3)), ("accel", 2., None)], 12., 3, 4),
            ] {
                assert_eq!(versioned(rt, &fields).unwrap(), 1);
                let probe = rt.resident_production_probe();
                assert_eq!(probe.live_sample_checks, calls);
                assert_eq!(probe.activation_guards, guards);
                assert_eq!(output(rt), expected(last, calls));
            }
            for version in [None, Some(3)] {
                let error = versioned(rt, &[("row", 11., version)]).unwrap_err();
                assert!(error.kind_message().contains(":fresh(gps)"), "{error:?}");
                assert_eq!(output(rt), expected(12., 3));
            }
            assert_eq!(versioned(rt, &[("row", 11., Some(4))]).unwrap(), 1);
            assert_eq!(output(rt), expected(11., 4));
        });
    });
}

#[test]
fn activation_tree_runtime_only_products_keep_the_checked_revision() {
    let integers = SampleFeed {
        base: INTS,
        fields: &["a", "b", "c"],
    };
    let sensors = SampleFeed {
        base: "sensor://flight/events",
        fields: &["row", "accel"],
    };
    for (name, source, feed) in [
        ("value", C.to_owned(), integers),
        ("tag", tag_source(), integers),
        #[cfg(all(feature = "resident-recovery", unix))]
        ("yield", suspended_pair(), sensors),
        (
            "current",
            include_str!("../../../engine/tests/fixtures/temporal/15-joint-observations.mec")
                .to_owned(),
            sensors,
        ),
    ] {
        for opt in [Optimizations::NONE, Optimizations::ALL] {
            let mut compiler = feed
                .install(builder())
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt);
            let product = if name == "yield" {
                compiler.compile_document_artifact(&declared_document(&source))
            } else {
                compiler.compile_source_artifact(&source)
            }
            .unwrap();
            let graph = product.artifact();
            let bytes = mech_engine::encode_program_artifact_bytecode_v1(graph).unwrap();
            let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
            assert_eq!(decoded.revision(), graph.revision());
            if let Some(dir) = std::env::var_os("MECH_PHASE4_DIR") {
                let path = std::path::Path::new(&dir).join(format!("{name}-{}.mecb", opt.lanes));
                std::fs::write(&path, &bytes).unwrap();
                eprintln!("consumer {path:?} revision={:?}", graph.revision());
            }
        }
    }
}
