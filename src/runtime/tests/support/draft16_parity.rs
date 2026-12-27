//! Shared by the runtime suite and the hardware-required execution suite.
use mech_core::ValueData;
use mech_engine::{draft16::Optimizations, resident::GraphNumericBackend};
use mech_runtime::{ResidentDurabilityPolicy::Retained, RuntimeBuilder};

fn builder() -> RuntimeBuilder {
    RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog())
}

const RATE: &str = "rate(d<quantity(*L<unit(length)>, r64)>, t<s_r64>) => <(L / s)_r64> := d / t.\nx := rate(10<ft>, 2<s>)";

pub fn quantities(executor: &GraphNumericBackend, options: Optimizations) {
    enum Expected {
        Bits(u64),
        Ratio(i64, u64),
    }
    use Expected::*;
    for (source, expected) in [
        ("x<cm_f64> := 1<m>", Bits(100.0f64.to_bits())),
        (
            "a<m_f64> := 0.5\nb<ft_f64> := 1\nx<cm_f64> := a + b",
            Bits(0x40541eb851eb851f),
        ),
        (
            "a<m_f64> := 0.5\nb<ft_f64> := 1\nc := a + b\nx<cm_f64> := c",
            Bits(0x40541eb851eb851e),
        ),
        ("d<m_u32> := 10\nt<s_u32> := 3\nx := d / t", Ratio(10, 3)),
        ("d<m_u32> := 10\nx := d / 2", Ratio(5, 1)),
        ("x := 1<m_u32> / 1<ft_u32>", Ratio(1250, 381)),
        ("d<m_u64> := 18446744073709551615\nx := d / d", Ratio(1, 1)),
        (RATE, Ratio(5, 1)),
        (&RATE.replace("x :=", "x<(m / s)_r64> :="), Ratio(381, 250)),
        (
            "read-length(x<m_f64>) => <m_f64> := x.\nx := read-length(1.3<ft>)",
            Bits(0x3fd95bff04577d95),
        ),
        (
            "read-length(x<m_f64>) => <m_f64> := x.\na := 1.3<ft>\nx := read-length(a)",
            Bits(0x3fd95bff04577d96),
        ),
    ] {
        let mut compiler = builder()
            .build_compiler()
            .unwrap()
            .with_draft16_graph_options(options);
        let compiled = compiler
            .compile_source_artifact(source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(compiled.artifact()).unwrap();
        for decode in [false, true] {
            let mut rt = builder().build().unwrap();
            rt.set_platform_optimizations(options);
            executor.reset_stats();
            let loaded = executor
                .with(|| {
                    if decode {
                        rt.load_bytecode_program(&bytes, Retained)
                    } else {
                        rt.load_source_program(source, Retained)
                    }
                })
                .unwrap_or_else(|e| panic!("{source}, decoded={decode}: {e:?}"));
            assert_eq!(
                loaded.info.program_revision,
                Some(compiled.artifact().revision())
            );
            assert!(rt.platform_stats().is_none());
            let v = loaded.initial_value.value();
            match (&expected, v.data()) {
                (Bits(bits), ValueData::F64(n)) => {
                    assert_eq!(*bits, n.to_f64().to_bits(), "{source}")
                }
                (Ratio(n, d), ValueData::Rational64(r)) => {
                    assert_eq!((*n, *d), (r.numerator(), r.denominator()), "{source}")
                }
                (_, data) => panic!("unexpected result for {source}: {data:?}"),
            }
            if source.contains("a + b") {
                assert_float_dispatch(executor);
            }
        }
    }
    for source in [
        "x := 1.0 / 0.0",
        "take(x<f64>) => <f64> := x.\nn<u64> := 5\nx := take(n)",
        "x<cm_f64> := 1<s>",
        "x := 1<m_u32> / 0<s_u32>",
        &RATE.replace("10<ft>", "0"),
        &RATE.replace("10<ft>", "10<s>"),
    ] {
        let mut compiler = builder()
            .build_compiler()
            .unwrap()
            .with_draft16_graph_options(options);
        assert!(
            compiler.compile_source_artifact(source).is_err(),
            "{source}"
        );
    }
}

fn assert_float_dispatch(executor: &GraphNumericBackend) {
    let stats = executor.stats();
    if executor.name() == "interpreter" {
        assert!(stats.host_lanes > 0, "{stats:?}")
    } else {
        assert!(stats.dispatched_lanes > 0, "{}: {stats:?}", executor.name())
    }
}

const SLOT: &str = r#"
inc(x<f64>) => <f64> := x + 1.
twice(x<f64>) => <f64> := x * 2.
bad(x<f64>) => <f64> := x / (x - x).
wrong(x<string>) => <string> := x.
<+ inc
<+ twice
<+ bad
<+ wrong
~slot<f64 => f64> := inc
~value<f64> := 2
~> tick { value = slot(value) }
"#;

pub fn callbacks(executor: &GraphNumericBackend, options: Optimizations) {
    for source in [
        "inc(x<f64>) => <f64> := x + 1.\n~slot<f64 => f64> := inc\n~> tick { slot(1) }",
        SLOT,
        &SLOT.replace("value = slot(value)", "value = slot(value)\n  slot = twice"),
    ] {
        let mut compiler = builder()
            .build_compiler()
            .unwrap()
            .with_draft16_graph_options(options);
        let product = compiler
            .compile_source_artifact(source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for decode in [false, true] {
            let mut rt = builder().build().unwrap();
            rt.set_platform_optimizations(options);
            executor.reset_stats();
            let initial = executor
                .with(|| {
                    if decode {
                        rt.load_bytecode_program(&bytes, Retained)
                    } else {
                        rt.load_source_program(source, Retained)
                    }
                })
                .unwrap_or_else(|e| panic!("{source}, decoded={decode}: {e:?}"));
            assert_eq!(
                initial.info.program_revision,
                Some(product.artifact().revision())
            );
            assert!(rt.platform_stats().is_none());
            assert_eq!(executor.stats().calls, [0; 4], "tick ran at activation");
            let read = |rt: &mech_runtime::MechRuntime| {
                let output = rt.root_symbol_value("value").unwrap();
                let ValueData::F64(n) = output.value().data() else {
                    panic!("expected f64")
                };
                n.to_f64()
            };
            if source == SLOT {
                assert_eq!(read(&rt), 2.0);
            }
            executor.with(|| rt.step_active_program()).unwrap();
            assert_float_dispatch(executor);
            if source == SLOT {
                assert_eq!(read(&rt), 3.0);
                assert!(
                    rt.replace_platform_callback("slot", "main", "wrong")
                        .is_err()
                );
                assert!(
                    rt.replace_platform_callback("slot", "unknown", "twice")
                        .is_err()
                );
                executor.with(|| rt.step_active_program()).unwrap();
                assert_eq!(read(&rt), 4.0);
                rt.replace_platform_callback("slot", "main", "twice")
                    .unwrap();
                executor.with(|| rt.step_active_program()).unwrap();
                assert_eq!(read(&rt), 8.0);
                rt.replace_platform_callback("slot", "main", "bad").unwrap();
                assert!(executor.with(|| rt.step_active_program()).is_err());
                assert_eq!(read(&rt), 8.0);
                rt.replace_platform_callback("slot", "main", "inc").unwrap();
                executor.with(|| rt.step_active_program()).unwrap();
                assert_eq!(read(&rt), 9.0);
            } else if source.contains("slot = twice") {
                assert_eq!(read(&rt), 3.0);
                executor.with(|| rt.step_active_program()).unwrap();
                assert_eq!(read(&rt), 6.0);
            }
        }
    }
}
