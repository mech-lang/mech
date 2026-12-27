//! Shared by the runtime suite and the hardware-required execution suite.
use mech_core::ValueData;
use mech_engine::{draft16::Optimizations, resident::GraphNumericBackend};
use mech_runtime::{ResidentDurabilityPolicy::Retained, RuntimeBuilder};

fn builder() -> RuntimeBuilder {
    RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog())
}

const RATE: &str = "rate(d<quantity(*L<unit(length)>, r64)>, t<s_r64>) => <(L / s)_r64> := d / t.\nx := rate(10<ft>, 2<s>)";

pub fn quantities(executor: &GraphNumericBackend, options: Optimizations) {
    checked_stores(executor, options);
    refined_stores(executor, options);
    enum Expected {
        Bits(u64),
        Bool(bool),
        Count(u32),
        Ratio(i64, u64),
    }
    use Expected::*;
    for (source, expected) in [
        ("a<in> := 7\nb<m> := 0.1778\nx := a < b", Bool(true)),
        (
            "a<in> := 7.000000000000001\nb<m> := 0.1778\nx := b < a",
            Bool(true),
        ),
        ("a<in> := 12\nb<ft> := 1\nx := a == b", Bool(true)),
        ("a<in> := 12\nb<m> := 0.3048\nx := a == b", Bool(false)),
        ("a<in> := -0.0\nb<m> := 0\nx := a == b", Bool(true)),
        (
            "a<m_u64> := 18446744073709551615\nb<cm_u64> := 18446744073709551615\nx := a > b",
            Bool(true),
        ),
        ("a<ft_u32> := 5\nx<m_f64> := a", Bits(1.524f64.to_bits())),
        (
            "f(x<m>) => <m> := x.\na<ft_f32> := 5\nx := f(a)",
            Bits(1.524f64.to_bits()),
        ),
        ("a<ft_u32> := 5\nx<m_r64> := a", Ratio(381, 250)),
        ("a<cm_u32> := 300\nx<m_u32> := a", Count(3)),
        ("a<ft_u32> := 10\nx<mm_u32> := a", Count(3048)),
        ("a<m_u32> := 42949672\nx<cm_u32> := a", Count(4294967200)),
        (
            "a<m_u32> := 450\nx<m_u32:0..360> := a % 360<m_u32>",
            Count(90),
        ),
        ("distance<m> := 100", Bits(100f64.to_bits())),
        ("distance<m_f64> := 100", Bits(100f64.to_bits())),
        ("distance⟨m⟩ := 100", Bits(100f64.to_bits())),
        ("d := 1<ft>\ndistance<m> := d", Bits(0x3fd381d7dbf487fd)),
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
            .with_graph_optimizations(options);
        let compiled = compiler
            .compile_source_artifact(source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(compiled.artifact()).unwrap();
        for decode in [false, true] {
            let mut rt = builder().build().unwrap();
            rt.set_graph_optimizations(options);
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
            let v = loaded.initial_value.value();
            match (&expected, v.data()) {
                (Count(want), ValueData::U32(found)) => assert_eq!(want, found, "{source}"),
                (Bool(want), ValueData::Bool(found)) => assert_eq!(want, found, "{source}"),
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
        "x<m_u32> := 301<cm>",
        "f(x<m>) => <m> := x.\na<ft_u64> := 5\nx := f(a)",
        "f(x<m_u32>) => <m_u32> := x.\ng(x<cm_u32>) => <m_u32> := f(x).\nx := g(100<cm>)",
        "x := 1<m_u32> / 0<s_u32>",
        &RATE.replace("10<ft>", "0"),
        &RATE.replace("10<ft>", "10<s>"),
    ] {
        let mut compiler = builder()
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options);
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
        &SLOT.replace("slot(value)", "slot(slot(value)) + 2.0"),
        &SLOT.replace("value = slot(value)", "value = slot(value)\n  slot = twice"),
    ] {
        let mut compiler = builder()
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options);
        let product = compiler
            .compile_source_artifact(source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for decode in [false, true] {
            let mut rt = builder().build().unwrap();
            rt.set_graph_optimizations(options);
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
                assert!(rt.select_callback("slot", "main", "wrong").is_err());
                assert!(rt.select_callback("slot", "unknown", "twice").is_err());
                executor.with(|| rt.step_active_program()).unwrap();
                assert_eq!(read(&rt), 4.0);
                rt.select_callback("slot", "main", "twice").unwrap();
                executor.with(|| rt.step_active_program()).unwrap();
                assert_eq!(read(&rt), 8.0);
                rt.select_callback("slot", "main", "bad").unwrap();
                assert!(executor.with(|| rt.step_active_program()).is_err());
                assert_eq!(read(&rt), 8.0);
                rt.select_callback("slot", "main", "inc").unwrap();
                executor.with(|| rt.step_active_program()).unwrap();
                assert_eq!(read(&rt), 9.0);
            } else if source.contains("slot(slot") {
                assert_eq!(read(&rt), 6.0);
                rt.select_callback("slot", "main", "twice").unwrap();
                executor.with(|| rt.step_active_program()).unwrap();
                assert_eq!(read(&rt), 26.0);
            } else if source.contains("slot = twice") {
                assert_eq!(read(&rt), 3.0);
                executor.with(|| rt.step_active_program()).unwrap();
                assert_eq!(read(&rt), 6.0);
            }
        }
    }
}

fn checked_stores(executor: &GraphNumericBackend, options: Optimizations) {
    let mut compiler = builder()
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options);
    for update in ["d /= 2", "d = d / 2", "d = half(d)"] {
        let helper = if update.contains("half") {
            "half(x<m_u32>) => <m_u32> := x / 2.\n"
        } else {
            ""
        };
        let source = format!("{helper}~d<m_u32> := 10\n~> tick {{ {update} }}");
        let product = compiler
            .compile_source_artifact(&source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for decode in [false, true] {
            let mut runtime = builder().build().unwrap();
            runtime.set_graph_optimizations(options);
            executor.with(|| {
                if decode {
                    runtime.load_bytecode_program(&bytes, Retained)
                } else {
                    runtime.load_source_program(&source, Retained)
                }
                .unwrap_or_else(|e| panic!("{source} decoded={decode}: {e:?}"));
                runtime.step_active_program().unwrap();
                for attempt in 0..=2 {
                    if attempt != 0 {
                        assert!(
                            runtime.step_active_program().is_err(),
                            "fractional store accepted: {source}, decoded={decode}"
                        );
                    }
                    let value = runtime.root_symbol_value("d").unwrap();
                    assert!(
                        matches!(value.value().data(), ValueData::U32(5)),
                        "stale or truncated store in {source}: {value:?}"
                    );
                }
            });
        }
    }
}

fn refined_stores(executor: &GraphNumericBackend, options: Optimizations) {
    for (source, expected) in [
        ("~d<m_u32:0..=3> := 2\n~> tick { d += 1<m_u32> }", 3),
        (
            "~d<m_u32> := 0\n~c<cm_u32> := 300\n~> tick {\n d = c\n c += 1<cm_u32>\n}",
            3,
        ),
        (
            "~d<cm_u32> := 0\n~magnitude<m_u32> := 42949672\n~> tick {\n d = magnitude\n magnitude += 1<m_u32>\n}",
            4294967200,
        ),
    ] {
        let mut compiler = builder()
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options);
        let product = compiler
            .compile_source_artifact(source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for decoded in [false, true] {
            let mut rt = builder().build().unwrap();
            rt.set_graph_optimizations(options);
            executor.with(|| {
                if decoded {
                    rt.load_bytecode_program(&bytes, Retained)
                } else {
                    rt.load_source_program(source, Retained)
                }
                .unwrap_or_else(|e| panic!("{source}: {e:?}"));
                rt.step_active_program()
                    .unwrap_or_else(|e| panic!("{source}: {e:?}"));
                assert!(rt.step_active_program().is_err(), "{source}");
                let value = rt.root_symbol_value("d").unwrap();
                assert!(
                    matches!(value.value().data(), ValueData::U32(x) if *x == expected),
                    "{source}"
                );
            });
        }
    }
}
