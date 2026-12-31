//! Check the production scheduler with no override, then exercise the
//! same overflow and recovery cases with each selected numeric executor.
use super::*;

fn installed(source: &str, test: impl Fn(&mut MechRuntime, &Sensor)) {
    for options in [None, Some(Optimizations::NONE), Some(Optimizations::ALL)] {
        let feed = Sensor::new();
        let mut runtime = graph_sensor::runtime(&feed, true, RuntimeConfig::default());
        let loaded = if let Some(options) = options {
            let mut compiler = graph_sensor::builder(&feed)
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options);
            let product = compiler.compile_source_artifact(source).unwrap();
            let bytes = encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
            runtime.load_bytecode_program(&bytes, Volatile)
        } else {
            runtime.load_source_program(source, Volatile)
        };
        assert_eq!(
            loaded.unwrap().info.route,
            RuntimeProgramRoute::ResidentExternal
        );
        feed.assert_inactive();
        test(&mut runtime, &feed);
    }
}

fn packet(readings: Vec<u16>, elapsed: f64) -> Rc<Frame> {
    Frame::new("edge", "gps", readings, [0.; 3], elapsed)
}

/// Calls inside events must use the same specialization and activation
/// scope as a direct operation, including a failure after a staged write.
#[test]
fn checked_packet_helper_preserves_failure_and_retry() {
    let source = SOURCE
        .replace(
            "echo(@dest",
            "inverse(t<f64>) => <f64> := 1.0 / t.\n\necho(@dest",
        )
        .replace("1.0 / @feed/elapsed", "inverse(@feed/elapsed)");
    installed(&source, |runtime, feed| {
        let mut expected = Expected::default();
        for elapsed in [0.5, 0.0, 0.0, 0.125] {
            let frame = packet(vec![2, 30001, 3], elapsed);
            let success = elapsed != 0.0;
            let result = graph_sensor::turn(runtime, feed, &frame);
            assert_eq!(result.is_ok(), success, "{result:?}");
            if success {
                expected.commit(&frame);
            } else {
                assert_eq!(runtime.resident_staged_effect_count(), Some(1));
            }
            feed.verify(&frame, success);
            expected.verify(runtime);
        }
    });
}

#[test]
fn forwarded_packet_callback_keeps_the_selected_target_and_trigger() {
    let source = SOURCE.replace(
        "echo(@dest",
        "announce(f<limited>, @dest<logger>, s<string>) => <string> := f(@dest, s).\n\necho(@dest",
    ).replace(r#"status(@feed, "gps")"#, "message := \"gps\"\n  announce(status, @feed, message)");
    installed(&source, |runtime, feed| {
        let sample = packet(vec![2, 30001, 3], 0.125);
        for (home, name, sends) in [("main", "echo", false), ("relay", "log", true)] {
            runtime.select_callback("status", home, name).unwrap();
            assert!(runtime.select_callback("status", "main", "twice").is_err());
            graph_sensor::turn(runtime, feed, &sample).unwrap();
            feed.verify(&sample, sends);
        }
    });
}

fn event_integer_peer() {
    // A fresh result width is a live u64 witness. Its peer must be
    // resolved before division, even with a floating handler alongside it.
    let source = SOURCE.replace(
        "current_length + lag-one_length + lag-two_length",
        "current_length / 2",
    );
    installed(&source, |runtime, feed| {
        let first = packet(vec![4, 5, 6], 0.5);
        graph_sensor::turn(runtime, feed, &first).unwrap();
        feed.verify(&first, true);
        let points = runtime.root_symbol_value("points").unwrap();
        assert!(matches!(
            points.value().data(),
            mech_core::ValueData::U64(1)
        ));
    });
}

fn conversion() {
    for (src, dst, input, output, invalid) in
        [("mm", "cm", 20, 2, 21), ("cm", "mm", 200, 2000, 10000)]
    {
        // A filter stored directly into a differently scaled row is one
        // conversion. Copying that stored row to history must not scale it again.
        let direct = SOURCE
            .replace("mm_u16", &format!("{dst}_u16"))
            .replace(&format!("1<{dst}_u16>"), &format!("1<{src}_u16>"));
        installed(&direct, |runtime, feed| {
            let first = packet(vec![input, 30_001], 0.5);
            graph_sensor::turn(runtime, feed, &first).unwrap();
            feed.verify(&first, true);
            Expected::check_row(&runtime.root_symbol_value("current").unwrap(), &[output]);
            let failed = packet(vec![invalid], 0.5);
            assert!(graph_sensor::turn(runtime, feed, &failed).is_err());
            feed.verify(&failed, false);
            let next = packet(vec![0], 0.5);
            graph_sensor::turn(runtime, feed, &next).unwrap();
            feed.verify(&next, true);
            Expected::check_row(&runtime.root_symbol_value("lag-one").unwrap(), &[output]);
        });
        let source = SOURCE
            .replace("mm_u16", &format!("{src}_u16"))
            .replace(
                "~points",
                &format!("~converted<[{dst}_u16]:1,*> := []\n~points"),
            )
            .replace(
                "  points =",
                "  alias := current\n  converted = alias\n  points =",
            );
        installed(&source, |runtime, feed| {
            let first = packet(vec![input, 0, 30001], 0.5);
            graph_sensor::turn(runtime, feed, &first).unwrap();
            feed.verify(&first, true);
            let pinned = runtime.root_symbol_value("converted").unwrap();
            Expected::check_row(&pinned, &[output, 0]);
            let failed = packet(vec![0, invalid], 0.5);
            assert!(graph_sensor::turn(runtime, feed, &failed).is_err());
            feed.verify(&failed, false);
            Expected::check_row(&runtime.root_symbol_value("current").unwrap(), &[input, 0]);
            Expected::check_row(
                &runtime.root_symbol_value("converted").unwrap(),
                &[output, 0],
            );
            let retry = packet(vec![0, input], 0.5);
            graph_sensor::turn(runtime, feed, &retry).unwrap();
            feed.verify(&retry, true);
            Expected::check_row(
                &runtime.root_symbol_value("converted").unwrap(),
                &[0, output],
            );
            Expected::check_row(&pinned, &[output, 0]);
        });
    }
}

fn guarded_product() {
    let source = SOURCE.replace("1<mm_u16>", "3<mm_u16>");
    for packed in [false, true] {
        installed(&source, |runtime, feed| {
            let run = |runtime: &mut MechRuntime, frame: &Rc<Frame>| {
                let (result, stats) =
                    with_filter_options(true, packed, || graph_sensor::turn(runtime, feed, frame));
                assert_eq!(stats.packed_filters, u64::from(packed));
                feed.verify(frame, result.is_ok());
                result
            };
            // The rejected lane would overflow. Only accepted lanes may multiply.
            let prior = packet(vec![0, 65535, 17, 17], 0.5);
            run(runtime, &prior).unwrap();
            let pinned = runtime.root_symbol_value("current").unwrap();
            Expected::check_row(&pinned, &[0, 51, 51]);
            let failed = packet(vec![1, 30_000], 0.5);
            assert!(run(runtime, &failed).is_err());
            assert_eq!(runtime.resident_staged_effect_count(), Some(0));
            Expected::check_row(&runtime.root_symbol_value("current").unwrap(), &[0, 51, 51]);
            let retry = packet(vec![21_845], 0.5);
            run(runtime, &retry).unwrap();
            Expected::check_row(&runtime.root_symbol_value("current").unwrap(), &[65_535]);
            Expected::check_row(&pinned, &[0, 51, 51]);
        });
    }
}

fn finite() {
    installed(SOURCE, |runtime, feed| {
        let prior = packet(vec![42], 0.5);
        graph_sensor::turn(runtime, feed, &prior).unwrap();
        let mut expected = Expected::default();
        expected.commit(&prior);
        for elapsed in [f64::from_bits(1), -f64::from_bits(1), -0.0] {
            let failed = packet(vec![1, 2, 3], elapsed);
            assert!(
                graph_sensor::turn(runtime, feed, &failed).is_err(),
                "elapsed={elapsed:?}"
            );
            assert_eq!(runtime.resident_staged_effect_count(), Some(1));
            feed.verify(&failed, false);
            expected.verify(runtime);
        }
        let retry = packet(vec![1, 2, 3], f64::MAX);
        graph_sensor::turn(runtime, feed, &retry).unwrap();
        feed.verify(&retry, true);
        expected.commit(&retry);
        expected.verify(runtime);
    });
    // Check a non-final matrix operation. The very next primitive would
    // otherwise carry the non-finite lane to a state writer.
    let scaled = SOURCE.replace("* 0.125", "* 2.0");
    installed(&scaled, |runtime, feed| {
        let failed = Frame::new("overflow", "imu", vec![], [1., f64::MAX, 1.], 0.);
        assert!(graph_sensor::turn(runtime, feed, &failed).is_err());
        feed.verify(&failed, false);
        Expected::default().verify(runtime);
    });
}

fn grants() {
    // The installed logger sends exactly once, but the open slot permits
    // that single send to either path. The narrow implementation cannot
    // erase the second path, even after decoding the imported interface.
    let source=SOURCE.replace(":write(line<string>)",":write(line<string>), :write(audit<string>)")
        .replace("~status<limited>", "<wide> := <@{:write(line<string>), :write(audit<string>)}>\n<callback> := <(wide, string) => string>\n~status<writes-at-most(callback, 1)>");
    use mech_runtime::{BasicCapability, CapabilityId};
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let available = Sensor::new().with_writes(true, true);
        let product = graph_sensor::builder(&available)
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options)
            .compile_source_artifact(&source)
            .unwrap();
        let bytes = encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for decoded in [false, true] {
            for (support, grant, protocol, expected) in [
                (false, true, true, Some("audit")),
                (true, false, true, Some("authorization")),
                (true, true, false, Some("contract")),
                (true, true, true, None),
            ] {
                let feed = Sensor::new().with_writes(support, protocol);
                let mut rt = graph_sensor::runtime(&feed, true, RuntimeConfig::default());
                rt.set_graph_optimizations(options);
                if grant {
                    let subject = rt.runtime_context().unwrap().subject().to_owned();
                    rt.grant_capability(std::sync::Arc::new(BasicCapability::from_keys(
                        CapabilityId(414),
                        subject,
                        format!("{}/audit", sensor::BASE),
                        ["write"],
                    )))
                    .unwrap();
                }
                let load = if decoded {
                    rt.load_bytecode_program(&bytes, Volatile)
                } else {
                    rt.load_source_program(&source, Volatile)
                };
                feed.assert_inactive();
                if let Some(reason) = expected {
                    let err = load.err().expect("required admission rejection");
                    assert!(
                        format!("{err:?}").to_lowercase().contains(reason),
                        "{reason}: {err:?}"
                    );
                } else {
                    load.unwrap();
                    let packet = Frame::new("granted", "gps", vec![1, 2], [0.; 3], 1.);
                    graph_sensor::turn(&mut rt, &feed, &packet).unwrap();
                    feed.verify(&packet, true);
                }
            }
        }
    }
}

pub(super) fn check_numeric(name: &'static str) {
    for optimize in [false, true] {
        let numeric = GraphNumericBackend::new(backend(name), optimize, optimize);
        numeric.with(|| with_filter_options(optimize, optimize, finite));
        assert!(numeric.stats().binary_plans > 0);
        assert!(numeric.take_error().is_some(), "{name} missed overflow");
    }
}

pub(super) fn check() {
    event_integer_peer();
    conversion();
    guarded_product();
    finite();
    grants();
    independent_events();
}

#[cfg(test)]
#[test]
fn checked_event_boundaries_survive_source_and_bytecode() {
    check();
}

fn independent_events() {
    use mech_runtime::{BasicCapability, CapabilityId};
    let (source, _) = SOURCE.split_once("~> both").unwrap();
    let source = source
        .replace(":write(line<string>)", ":write(measurement<f64>)")
        .replace("~status<limited> := log", "")
        .replace(
            "status(@feed, \"gps\")",
            "@feed/measurement <- @feed/elapsed",
        );
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let feed = Sensor::new();
        let product = graph_sensor::builder(&feed)
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options)
            .compile_source_artifact(&source)
            .unwrap();
        let bytes = encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for route in ["source", "artifact", "bytecode"] {
            let feed = Sensor::new();
            let mut rt = graph_sensor::runtime(&feed, false, RuntimeConfig::default());
            rt.set_graph_optimizations(options);
            let subject = rt.runtime_context().unwrap().subject().to_owned();
            rt.grant_capability(std::sync::Arc::new(BasicCapability::from_keys(
                CapabilityId(415),
                subject,
                format!("{}/measurement", sensor::BASE),
                ["write"],
            )))
            .unwrap();
            match route {
                "source" => rt.load_source_program(&source, Volatile),
                "artifact" => rt.load_compiled_program(product.artifact().clone(), Volatile),
                _ => rt.load_bytecode_program(&bytes, Volatile),
            }
            .unwrap();
            feed.assert_inactive();
            graph_sensor::turn(
                &mut rt,
                &feed,
                &Frame::new("independent", "imu", vec![], [1.; 3], 0.),
            )
            .unwrap();
            assert!(feed.measurements().is_empty());
            for elapsed in [0.25f64, 0., 0.5] {
                let turn = graph_sensor::turn(&mut rt, &feed, &packet(vec![1], elapsed));
                if elapsed == 0. {
                    assert!(turn.is_err());
                    assert_eq!(rt.resident_staged_effect_count(), Some(1));
                } else {
                    turn.unwrap();
                }
            }
            assert_eq!(feed.measurements(), [0.25f64.to_bits(), 0.5f64.to_bits()]);
        }
    }
}

#[test]
fn packet_guards_share_the_activation_scope_with_an_independent_sibling() {
    let source = SOURCE
        .replace(
            "~points<u64> := 0",
            "~points<u64> := 4u64 - 4u64\nidle := 0u64",
        )
        .replace(
            "rate = 1.0 / @feed/elapsed",
            "period := @feed/elapsed\n  positive! := period > 0.0\n  rate = 1.0 / period",
        )
        + "\n~> idle { token := 1u64 }\n";
    installed(&source, |rt, feed| {
        let mut expected = Expected::default();
        for (frame, accepted) in [
            (Frame::new("sibling", "imu", vec![], [1.; 3], 0.), true),
            (packet(vec![1, 30001, 2], 0.5), true),
            (packet(vec![3, 4], -0.5), false),
            (packet(vec![5], -0.25), false),
            (packet(vec![6], 0.25), true),
        ] {
            let turn = graph_sensor::turn(rt, feed, &frame);
            if accepted {
                turn.unwrap();
                expected.commit(&frame);
            } else {
                let error = turn.unwrap_err();
                assert!(
                    format!("{error:?}").contains("LexicalIntegrity"),
                    "{error:?}"
                );
                assert_eq!(rt.resident_staged_effect_count(), Some(1));
            }
            feed.verify(&frame, accepted);
            expected.verify(rt);
        }
    });
}
