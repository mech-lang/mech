//! Shared by the runtime suite and the hardware-required execution suite.
use mech_core::ValueData;
use mech_engine::{draft16::Optimizations, resident::GraphNumericBackend};
use mech_runtime::{ResidentDurabilityPolicy::Retained, RuntimeBuilder};

#[path = "product_observations.rs"]
pub(crate) mod observations;
use observations::{Loaded, qualify};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Route {
    Source,
    Artifact,
    Bytecode,
}

fn builder() -> RuntimeBuilder {
    RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog())
}

const RATE: &str = "rate(d<quantity(*L<unit(length)>, r64)>, t<s_r64>) => <(L / s)_r64> := d / t.\nx := rate(10<ft>, 2<s>)";

#[path = "activation.rs"]
mod activation;
#[path = "callable_forms.rs"]
pub(crate) mod callable_forms;
#[path = "composable_options.rs"]
pub(crate) mod composable_options;
#[path = "composable_rows.rs"]
mod composable_rows;
#[path = "counted_calls.rs"]
pub(crate) mod counted_calls;
#[path = "platform_composition.rs"]
pub mod platform_composition;
#[path = "review_composition.rs"]
pub mod review_composition;
#[path = "sample_feed.rs"]
pub(crate) mod sample_feed;
#[path = "temporal.rs"]
mod temporal;

pub(crate) fn retained_text(executor: &GraphNumericBackend, options: Optimizations) {
    use mech_core::ValueDataDraft::String as Text;
    let header = r#"describe(x<m>) => <string>
  ├ * if x > 1<m> => "far"
  └ * => "near".
~d<m> := 0
~saved<string> := "initial""#;
    for (setup, next) in [
        ("", "describe(d)"),
        ("labels := [describe(d) \"other\"]\n  ", "labels[1]"),
        ("t := | label<string> | describe(d) |\n  ", "t[1].label"),
    ] {
        let source =
            format!("{header}\n~> tick {{\n  d += 1<m>\n  {setup}saved = {next}\n}}\nsaved");
        on_routes(executor, options, &source, |rt| {
            assert_eq!(output(rt), Text("initial".into()));
            for expected in ["near", "far"] {
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), Text(expected.into()), "{source}");
            }
        });
    }
}

pub fn quantities(executor: &GraphNumericBackend, options: Optimizations) {
    retained_text(executor, options);
    composable_options::check(executor, options);
    composable_rows::check(executor, options);
    table_sources(executor, options);
    optional_literals(executor, options);
    aggregate_boundaries(executor, options);
    retained_kinds(executor, options);
    fresh_rows(executor, options);
    filter_returns(executor, options);
    evidence_boundaries(executor, options);
    selected_and_nested_stores(executor, options);
    checked_stores(executor, options);
    refined_stores(executor, options);
    aggregate_stores(executor, options);
    enum Expected {
        Bits(u64),
        Dispatched(u64),
        Bool(bool),
        Count(u32),
        Signed(i64),
        Single(u32),
        Ratio(i64, u64),
    }
    use Expected::*;
    let ticket = "<ticket!> ::= <u64>\npass(v<ticket!>) => <ticket> := v.\nfinish(v<ticket!>) => <u32> := 7.\na := ticket(1)\nb := pass(a)";
    let depth = "depth(level<u8>) => <m>\n  ├ 0u8 => 100\n  └ * => 200.";
    let portion = "portion(k<u8>, x<m_u32>) => <m_u32>\n  ├ (0u8, *) => x / 2\n  └ (*, *) => x.";
    let cases: [(&str, Expected); _] = [
        (&format!("{depth}\nx := depth(0u8)"), Bits(100f64.to_bits())),
        (&format!("{depth}\nx := depth(1u8)"), Bits(200f64.to_bits())),
        (&format!("{portion}\nx := portion(0u8, 6<m_u32>)"), Count(3)),
        (&format!("{portion}\nx := portion(1u8, 5<m_u32>)"), Count(5)),
        (
            "<heading> ::= <u32:0..360>\nwrap(x<u32>) => <heading> := heading(x % 360).\ndegrees(h<heading>) => (out<u32>) :=\n  raw<u32:0..360> := h\n  out := raw.\nh := wrap(450)\nx := degrees(h)",
            Count(90),
        ),
        (&format!("{ticket}\nx := finish(b)"), Count(7)),
        (
            &format!(
                "{}\nx := finish(b)",
                ticket.replace("pass(v<ticket!>) => <ticket>", "pass(v<*T!>) => <T>")
            ),
            Count(7),
        ),
        ("f(n<u32>) => <u32> := n.\nx := f(5 / 2)", Count(2)),
        (
            "d<m> := 1\nf(n<u32>) => <u32> := n.\nx := f(5 / 2)",
            Count(2),
        ),
        ("x<u32> := 5 / 2 * 2", Count(5)),
        ("x<u32> := (5 / 2) * 2", Count(5)),
        ("d<m> := 1\nx<u32> := 5 / 2 * 2", Count(5)),
        ("d<m> := 1\nx<u32> := (5 / 2) * 2", Count(5)),
        ("x<u32> := 5 / 2", Count(2)),
        ("d<m> := 1\nx<u32> := 5 / 2", Count(2)),
        ("x<u32> := 5u32 / 2 * 2", Count(4)),
        ("d<m> := 1\nx<u32> := 5u32 / 2 * 2", Count(4)),
        ("n<u32> := 5\nx := n / 2", Count(2)),
        ("d<m> := 1\nn<u32> := 5\nx := n / 2", Count(2)),
        ("n<u32> := 2\nx := (5) / n", Count(2)),
        ("n<u32> := 5\nx := n / 2<f64>", Bits(2.5f64.to_bits())),
        (
            "d<m> := 1\nn<i64> := -9223372036854775808i64",
            Signed(i64::MIN),
        ),
        ("n<i64> := 9007199254740993", Signed(9007199254740993)),
        (
            "flag := true\nx := flag ? | true => 9007199254740993 | false => 0i64",
            Signed(9007199254740993),
        ),
        (
            "flag := true\nx := flag ? | false => 0i64 | true => -9007199254740993",
            Signed(-9007199254740993),
        ),
        ("n<i64> := -9007199254740993", Signed(-9007199254740993)),
        (
            "n<i64> := 1\nx := 9007199254740994 - n",
            Signed(9007199254740993),
        ),
        ("n<f32> := 1.000000059604644775390626", Single(0x3f800001)),
        ("x<r64> := 0.1", Ratio(1, 10)),
        ("x := 1 / 2", Bits(0.5f64.to_bits())),
        ("d<m> := 1\nx := 1 / 2", Bits(0.5f64.to_bits())),
        ("x<r64> := 1/2 + 1", Ratio(3, 2)),
        ("x<i64> := 0.5 + 0.5", Signed(1)),
        ("x := 1/2", Ratio(1, 2)),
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
        (
            "~measurements := | d<m> t<s> | 100 10 | 100<ft> 2 |\nmeasurements.d[1] += 2<m>\nmeasurements[2].t = 3000<ms>\nx := measurements[1].d",
            Bits(102f64.to_bits()),
        ),
        (
            "~measurements := | d<m> t<s> | 100 10 | 100<ft> 2 |\nx := measurements.d[2]",
            Bits(30.48f64.to_bits()),
        ),
        (
            "~measurements := | d<m> t<s> | 100 10 |\nmeasurements[1].t = 3000<ms>\nx := measurements.t[1]",
            Bits(3f64.to_bits()),
        ),
        (
            "a<m> := 1\np<[m]:1,2> := [a 100<cm>]\nx := p[2]",
            Bits(1f64.to_bits()),
        ),
        ("~d<m> := 5\nd += 2<m>\nx := d", Bits(7f64.to_bits())),
        ("a<cm_f32> := 125\nx<m_f32> := a", Single(1.25f32.to_bits())),
        (
            "a<cm_f32> := -0.0\nx<m_f32> := a",
            Single((-0.0f32).to_bits()),
        ),
        (
            "a<ft_f64> := 1\nb<m_f64> := 5\nx := a / b",
            Bits(0x3faf36262cba732e),
        ),
        (
            "a<ft_f32> := 1\nb<m_f32> := 5\nx := a / b",
            Single(0.06096f32.to_bits()),
        ),
        (
            "a<ft_f64> := 1\nb<(1 / m)_f64> := 0.5\nx := a * b",
            Bits(0.1524f64.to_bits()),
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
        (
            include_str!("../../../../examples/draft16/journey.mec"),
            Bits(0x4008624dd2f1a9fc),
        ),
        ("distance<m> := 100", Bits(100f64.to_bits())),
        ("distance<m_f64> := 100", Bits(100f64.to_bits())),
        ("distance⟨m⟩ := 100", Bits(100f64.to_bits())),
        ("d := 1<ft>\ndistance<m> := d", Bits(0x3fd381d7dbf487fd)),
        ("x<cm_f64> := 1<m>", Bits(100.0f64.to_bits())),
        (
            "a<m_f64> := 0.5\nb<ft_f64> := 1\nx<cm_f64> := a + b",
            Dispatched(0x40541eb851eb851f),
        ),
        (
            "a<m_f64> := 0.5\nb<ft_f64> := 1\nc := a + b\nx<cm_f64> := c",
            Dispatched(0x40541eb851eb851e),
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
    ];
    for (source, expected) in cases {
        let mut compiler = builder()
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options);
        let compiled = compiler
            .compile_source_artifact(source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(compiled.artifact()).unwrap();
        for route in [Route::Source, Route::Artifact, Route::Bytecode] {
            let mut rt = builder().build().unwrap();
            rt.set_graph_optimizations(options);
            executor.reset_stats();
            let loaded = executor
                .with(|| match route {
                    Route::Source => rt.load_source_program(source, Retained),
                    Route::Artifact => {
                        rt.load_compiled_program(compiled.artifact().clone(), Retained)
                    }
                    Route::Bytecode => rt.load_bytecode_program(&bytes, Retained),
                })
                .unwrap_or_else(|e| panic!("{source}, route={route:?}: {e:?}"));
            assert_eq!(
                loaded.info.program_revision,
                Some(compiled.artifact().revision())
            );
            let v = loaded.initial_value.value();
            match (&expected, v.data()) {
                (Signed(want), ValueData::I64(found)) => assert_eq!(want, found, "{source}"),
                (Single(bits), ValueData::F32(n)) => {
                    assert_eq!(*bits, n.to_f32().to_bits(), "{source}")
                }
                (Count(want), ValueData::U32(found)) => assert_eq!(want, found, "{source}"),
                (Bool(want), ValueData::Bool(found)) => assert_eq!(want, found, "{source}"),
                (Bits(bits) | Dispatched(bits), ValueData::F64(n)) => {
                    assert_eq!(*bits, n.to_f64().to_bits(), "{source}")
                }
                (Ratio(n, d), ValueData::Rational64(r)) => {
                    assert_eq!((*n, *d), (r.numerator(), r.denominator()), "{source}")
                }
                (_, data) => panic!("unexpected result for {source}: {data:?}"),
            }
            if matches!(expected, Dispatched(_)) {
                assert_float_dispatch(executor);
            }
        }
    }
    let rejected: [&str; _] = [
        "x := 1.0 / 0.0",
        "a := [1.0 2.5]\nb<[i64]:1,2> := a",
        &format!("{ticket}\nx := finish(a)"),
        &format!("{ticket}\nx := finish(b)\ny := finish(b)"),
        &format!(
            "{}\nx := finish(b)",
            ticket.replace("pass(v<ticket!>)", "pass(v<ticket>)")
        ),
        "measurements := | d<m> t<s> | 50 + 50 10 |",
        "measurements := | d<m> t<s> | 5<s> 10 |",
        "~measurements := | d<m> t<s> | 5 10 |\nmeasurements.d[1] = 5",
        &depth.replace("100", "50 + 50"),
        &portion.replace("(0u8, *)", "0u8"),
        "take(x<f64>) => <f64> := x.\nn<u64> := 5\nx := take(n)",
        "x<cm_f64> := 1<s>",
        "x<m_u32> := 301<cm>",
        "f(x<m>) => <m> := x.\na<ft_u64> := 5\nx := f(a)",
        "f(x<m_u32>) => <m_u32> := x.\ng(x<cm_u32>) => <m_u32> := f(x).\nx := g(100<cm>)",
        "x := 1<m_u32> / 0<s_u32>",
        &RATE.replace("10<ft>", "0"),
        &RATE.replace("10<ft>", "10<s>"),
    ];
    for source in rejected {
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

pub(super) fn assert_float_dispatch(executor: &GraphNumericBackend) {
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
    use mech_core::ValueDataDraft as Data;
    for prefix in ["", "d<m> := 1\n"] {
        for tail in [
            "g := double\ng(3)",
            "g := double\nh := g\nh(3)",
            "g<f64 => f64> := double\ng(3)",
        ] {
            let program = format!("{prefix}double(x<f64>) => <f64> := x * 2.\n{tail}");
            on_routes(executor, options, &program, |rt| {
                assert_eq!(
                    output(rt),
                    Data::F64(mech_core::snapshot::F64Bits::from_f64(6.0)),
                    "{program}"
                );
            });
        }
        let apply = "apply(f<f64 => f64>, x<f64>) => <f64> := f(x).";
        for body in [
            "apply(y => y * 2, 3)",
            "scale := 2.0\napply(y => y * scale, 3)",
            "scale := 2.0\napply(scale => scale + 3, 3)",
            "g<f64 => f64> := y => y * 2\ng(3)",
            "g<f64 => f64> := y => y * 2\napply(g, 3)",
            "again(f<f64 => f64>, v<f64>) => <f64> := apply(f, v).\nagain(y => y * 2, 3)",
        ] {
            let program = format!("{prefix}{apply}\n{body}");
            on_routes(executor, options, &program, |rt| {
                assert_eq!(
                    output(rt),
                    Data::F64(mech_core::snapshot::F64Bits::from_f64(6.0)),
                    "{program}"
                );
            });
        }
        rejects(
            options,
            &format!("{prefix}{apply}\n~scale := 2.0\napply(y => y * scale, 3)"),
            "cannot capture scale",
        );
        let program = format!("{prefix}x<<u8>> := <u8>\nx");
        on_routes(executor, options, &program, |rt| {
            assert!(matches!(output(rt), Data::Type(_)), "{program}");
        });
        rejects(
            options,
            &format!("{prefix}x<<u8>> := <string>\nx"),
            if prefix.is_empty() {
                "incompatible-definition-kind"
            } else {
                "expected <<u8>>, found <<string>>"
            },
        );
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Case {
        Unused,
        Replace,
        Nested,
        Assign,
    }
    for (case, source) in [
        (
            Case::Unused,
            "inc(x<f64>) => <f64> := x + 1.\n~slot<f64 => f64> := inc\n~> tick { slot(1) }",
        ),
        (Case::Replace, SLOT),
        (
            Case::Nested,
            &SLOT.replace("slot(value)", "slot(slot(value)) + 2.0"),
        ),
        (
            Case::Assign,
            &SLOT.replace("value = slot(value)", "value = slot(value)\n  slot = twice"),
        ),
    ] {
        on_routes(executor, options, source, |rt| {
            assert_eq!(executor.stats().calls, [0; 4], "tick ran at activation");
            let read = |rt: &mech_runtime::MechRuntime| {
                let output = rt.root_symbol_value("value").unwrap();
                let ValueData::F64(n) = output.value().data() else {
                    panic!("expected f64")
                };
                n.to_f64()
            };
            if case == Case::Replace {
                assert_eq!(read(rt), 2.0);
            }
            rt.step_active_program().unwrap();
            assert_float_dispatch(executor);
            if case == Case::Replace {
                assert_eq!(read(rt), 3.0);
                assert!(rt.select_callback("slot", "main", "wrong").is_err());
                assert!(rt.select_callback("slot", "unknown", "twice").is_err());
                rt.step_active_program().unwrap();
                assert_eq!(read(rt), 4.0);
                rt.select_callback("slot", "main", "twice").unwrap();
                rt.step_active_program().unwrap();
                assert_eq!(read(rt), 8.0);
                rt.select_callback("slot", "main", "bad").unwrap();
                assert!(rt.step_active_program().is_err());
                assert_eq!(read(rt), 8.0);
                rt.select_callback("slot", "main", "inc").unwrap();
                rt.step_active_program().unwrap();
                assert_eq!(read(rt), 9.0);
            } else if case == Case::Nested {
                assert_eq!(read(rt), 6.0);
                rt.select_callback("slot", "main", "twice").unwrap();
                rt.step_active_program().unwrap();
                assert_eq!(read(rt), 26.0);
            } else if case == Case::Assign {
                assert_eq!(read(rt), 3.0);
                rt.step_active_program().unwrap();
                assert_eq!(read(rt), 6.0);
            }
        });
    }
}

fn checked_stores(executor: &GraphNumericBackend, options: Optimizations) {
    for (helper, update) in [
        ("", "d /= 2"),
        ("", "d = d / 2"),
        ("half(x<m_u32>) => <m_u32> := x / 2.\n", "d = half(d)"),
    ] {
        let source = format!("{helper}~d<m_u32> := 10\n~> tick {{ {update} }}");
        on_routes(executor, options, &source, |rt| {
            rt.step_active_program().unwrap();
            for attempt in 0..=2 {
                if attempt != 0 {
                    let err = rt.step_active_program().err().expect("fractional store");
                    assert!(
                        format!("{err:?}").contains("Arithmetic"),
                        "{source} {err:?}"
                    );
                }
                let value = rt.root_symbol_value("d").unwrap();
                assert!(
                    matches!(value.value().data(), ValueData::U32(5)),
                    "stale or truncated store in {source}: {value:?}"
                );
            }
        });
    }
}

fn refined_stores(executor: &GraphNumericBackend, options: Optimizations) {
    use mech_core::ValueDataDraft as Data;
    for prefix in ["", "d<m> := 1\n"] {
        let inputs = format!("{prefix}x<u8:1..=10> := 8\ny<u8:1..=10> := 3\n");
        for (expression, expected) in [
            ("x + y", 11),
            ("(x + y) - y", 8),
            ("x * y", 24),
            ("x / y", 2),
            ("x % y", 2),
        ] {
            let source = format!("{inputs}sum := {expression}\nsum");
            on_routes(executor, options, &source, |rt| {
                assert_eq!(output(rt), Data::U8(expected), "{source}");
            });
        }
        for expression in ["x + y", "8 + 3", "x * y"] {
            rejects(
                options,
                &format!("{inputs}sum<u8:1..=10> := {expression}\nsum"),
                "outside interval",
            );
        }
        let live = format!(
            "{prefix}~x<u8:1..=10> := 3\n~s<u8:1..=10> := 1\n~> tick {{\n s = x + x\n x = 6\n}}\ns"
        );
        on_routes(executor, options, &live, |rt| {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U8(6), "{live}");
            for _ in 0..2 {
                assert!(rt.step_active_program().is_err(), "{live}");
                assert_eq!(output(rt), Data::U8(6), "{live}");
            }
        });
    }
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
        on_routes(executor, options, source, |rt| {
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

fn aggregate_stores(executor: &GraphNumericBackend, options: Optimizations) {
    use mech_core::{ValueDataDraft as Data, snapshot::F64Bits};
    for (source, successes) in [
        // A valid first store must commit. A fractional lane must abort the
        // next store, including any changes to the source in the same turn.
        (
            "~a<[f64]:1,2> := [1.0 2.0]\n~b<[i64]:1,2> := [0i64 0i64]\n~> tick {\n b = a\n a[2] += 0.5\n}\nb",
            1,
        ),
        (
            "~x<[i32]:1,2> := [1i32 2i32]\n~> tick { x[1] += 0.5<f64> }\nx",
            0,
        ),
        // The second visit would map infinity back to a finite zero.
        (
            "~x<[f64]:1,2> := [1.0e-200 1.0]\nidx := [1 1]\n~> tick { x[idx] ^= -2.0 }\nx",
            0,
        ),
        (
            "~x<[f32]:1,2> := [1.0e-30 1.0]\nidx := [1 1]\n~> tick { x[idx] ^= -2.0 }\nx",
            0,
        ),
    ] {
        on_routes(executor, options, source, |rt| {
            for _ in 0..successes {
                rt.step_active_program()
                    .unwrap_or_else(|e| panic!("{source}: {e:?}"));
            }
            let before = output(rt);
            if successes > 0 {
                assert_eq!(
                    before,
                    Data::Matrix(vec![Data::I64(1), Data::I64(2)].into())
                );
            }
            for _ in 0..2 {
                let err = rt.step_active_program().err().expect("invalid lane");
                assert!(
                    format!("{err:?}").contains("Arithmetic"),
                    "{source} {err:?}"
                );
                assert_eq!(output(rt), before);
            }
        });
    }
    let source = "~x<[f64]:1,2> := [2.0 1.0]\nidx := [1 1]\n~> tick { x[idx] ^= -2.0 }\nx";
    on_routes(executor, options, source, |rt| {
        rt.step_active_program().unwrap();
        let value = rt.program_output_value().unwrap().unwrap();
        assert_eq!(
            value.value().canonical_data_draft().unwrap(),
            Data::Matrix(
                [16.0, 1.0]
                    .map(|x| Data::F64(F64Bits::from_f64(x)))
                    .into_iter()
                    .collect()
            )
        );
    });
}

/// The load route may affect execution, never the independently expected kind or bits.
pub(super) fn on_routes(
    executor: &GraphNumericBackend,
    options: Optimizations,
    source: &str,
    check: impl Fn(&mut mech_runtime::MechRuntime),
) {
    on_routes_configured(
        executor,
        options,
        source,
        mech_runtime::RuntimeConfig::default(),
        check,
    );
}

pub(super) fn on_routes_configured(
    executor: &GraphNumericBackend,
    options: Optimizations,
    source: &str,
    config: mech_runtime::RuntimeConfig,
    check: impl Fn(&mut mech_runtime::MechRuntime),
) {
    on_modules(executor, options, source, config, &[], check);
}

fn module_builder(modules: &[(&str, &str)]) -> RuntimeBuilder {
    if modules.is_empty() {
        return builder();
    }
    let mut resolver = mech_runtime::InMemorySourceResolver::new();
    for &(name, text) in modules {
        resolver = resolver
            .with_string(name, text)
            .with_string(format!("./{name}.mec"), text);
    }
    builder().source_resolver(resolver)
}

fn on_modules(
    executor: &GraphNumericBackend,
    options: Optimizations,
    source: &str,
    config: mech_runtime::RuntimeConfig,
    modules: &[(&str, &str)],
    check: impl Fn(&mut mech_runtime::MechRuntime),
) {
    on_host(executor, options, source, config, modules, None, check);
}

fn on_host(
    executor: &GraphNumericBackend,
    options: Optimizations,
    source: &str,
    config: mech_runtime::RuntimeConfig,
    modules: &[(&str, &str)],
    feed: Option<sample_feed::SampleFeed>,
    check: impl Fn(&mut mech_runtime::MechRuntime),
) {
    on_resolver(
        executor,
        options,
        source,
        config,
        || module_builder(modules),
        feed,
        check,
    );
}

fn on_resolver(
    executor: &GraphNumericBackend,
    options: Optimizations,
    source: &str,
    config: mech_runtime::RuntimeConfig,
    resolve: impl Fn() -> RuntimeBuilder,
    feed: Option<sample_feed::SampleFeed>,
    check: impl Fn(&mut mech_runtime::MechRuntime),
) {
    on_resolved_input(
        executor, options, source, config, resolve, feed, None, check,
    );
}

fn on_declared(
    ex: &GraphNumericBackend,
    opt: Optimizations,
    source: &str,
    check: impl Fn(&mut mech_runtime::MechRuntime),
) {
    on_declared_modules(ex, opt, source, &[], check);
}

fn declared_document(source: &str) -> mech_runtime::SourceDocument {
    mech_runtime::SourceDocument::parse_resolved(
        "memory:signals.mec",
        mech_syntax::document::Revision(0),
        source,
        Default::default(),
    )
    .unwrap()
    .with_nominal_origin(mech_core::CanonicalNominalPath::new(vec!["signals".to_owned()]).unwrap())
}

fn on_declared_modules(
    ex: &GraphNumericBackend,
    opt: Optimizations,
    source: &str,
    modules: &[(&str, &str)],
    check: impl Fn(&mut mech_runtime::MechRuntime),
) {
    let doc = declared_document(source);
    on_resolved_input(
        ex,
        opt,
        source,
        Default::default(),
        || module_builder(modules),
        None,
        Some(&doc),
        check,
    );
}

// Independent snippets intentionally get distinct nominal origins. Retain the
// same document for both compilations when comparing a declared enum's key.
fn on_resolved_input(
    executor: &GraphNumericBackend,
    options: Optimizations,
    source: &str,
    config: mech_runtime::RuntimeConfig,
    resolve: impl Fn() -> RuntimeBuilder,
    feed: Option<sample_feed::SampleFeed>,
    document: Option<&mech_runtime::SourceDocument>,
    check: impl Fn(&mut mech_runtime::MechRuntime),
) {
    on_products(
        executor,
        options,
        source,
        config,
        resolve,
        feed,
        document,
        |rt, _| check(rt),
    );
}

fn on_products(
    executor: &GraphNumericBackend,
    options: Optimizations,
    source: &str,
    config: mech_runtime::RuntimeConfig,
    resolve: impl Fn() -> RuntimeBuilder,
    feed: Option<sample_feed::SampleFeed>,
    document: Option<&mech_runtime::SourceDocument>,
    check: impl Fn(&mut mech_runtime::MechRuntime, Loaded<'_>),
) {
    let host = |builder| match feed {
        Some(feed) => feed.install(builder),
        None => builder,
    };
    let sources = || host(resolve());
    let mut compiler = sources()
        .config(config.clone())
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options);
    let product = match document {
        Some(document) => compiler.compile_document_artifact(document),
        None => compiler.compile_source_artifact(source),
    }
    .unwrap_or_else(|e| panic!("{source}: {e:?}"));
    let artifact = product.artifact();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    assert_eq!(decoded.revision(), artifact.revision());
    for route in [Route::Bytecode, Route::Source, Route::Artifact] {
        let expected = if route == Route::Bytecode {
            &decoded
        } else {
            artifact
        };
        let base = if matches!(route, Route::Source) {
            sources()
        } else {
            host(builder())
        };
        let mut rt = base.config(config.clone()).build().unwrap();
        rt.set_graph_optimizations(options);
        let policy = if let Some(feed) = feed {
            feed.grant(&mut rt);
            mech_runtime::ResidentDurabilityPolicy::Volatile
        } else {
            Retained
        };
        executor.reset_stats();
        executor.with(|| {
            let loaded = match route {
                Route::Source => match document {
                    Some(document) => rt.load_document_program(document, policy),
                    None => rt.load_source_program(source, policy),
                },
                Route::Artifact => rt.load_compiled_program(artifact.clone(), policy),
                Route::Bytecode => rt.load_bytecode_program(&bytes, policy),
            }
            .unwrap_or_else(|e| panic!("{route:?} {source}: {e:?}"));
            let observation = Loaded::new(route, expected, loaded.info.program_revision, &rt);
            // The load outcome feeds the CLI. Querying the same graph must
            // not mask an initializer published ahead of its actual result.
            if let Some(result) = rt.program_output_value().unwrap() {
                assert_eq!(loaded.initial_value, result, "{route:?}: {source}");
            }
            check(&mut rt, observation);
        });
    }
}

fn output(rt: &mech_runtime::MechRuntime) -> mech_core::ValueDataDraft {
    rt.program_output_value()
        .unwrap()
        .unwrap()
        .value()
        .canonical_data_draft()
        .unwrap()
}

pub(super) fn rejects(options: Optimizations, source: &str, category: &str) {
    reject_module(options, source, &[], category);
}

fn reject_module(options: Optimizations, source: &str, modules: &[(&str, &str)], category: &str) {
    let error = module_builder(modules)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options)
        .compile_source_artifact(source)
        .err()
        .unwrap_or_else(|| panic!("required static rejection for {source}"));
    let diagnostic = format!("{error:?}");
    assert!(
        diagnostic.contains("CanonicalProgramCompilationError")
            && diagnostic.contains(category)
            && !diagnostic.contains("unsupported-checked-call"),
        "{source} expected {category}, found {diagnostic}"
    );
}

fn aggregate_boundaries(executor: &GraphNumericBackend, options: Optimizations) {
    use mech_core::{
        ValueDataDraft as Data,
        snapshot::{F32Bits, F64Bits},
    };
    for (header, cell, meters) in [
        ("ft", "100", 30.48),
        ("ft", "100<ft>", 30.48),
        ("m", "100", 100.0),
        ("m_f32", "16777217", 16777216.0),
    ] {
        for (column, expected) in [("d", meters), ("t", 10.0)] {
            let source = format!(
                "<samples> := <| d<m> t<s> |:1>\nmeasurements<samples> := | d<{header}> t<s> | {cell} 10 |\nx := measurements[1].{column}"
            );
            on_routes(executor, options, &source, |rt| {
                assert_eq!(
                    output(rt),
                    Data::F64(F64Bits::from_f64(expected)),
                    "{source}"
                );
            });
        }
    }
    let left = "[16777217<m_f64> 0<m_f64>]";
    let right = "[16777216<m_f64> 0<m_f64>]";
    for source in [
        format!("a<[m_f32]:1,2> := {left} - {right}\na"),
        format!("u := {left}\nv := {right}\na<[m_f32]:1,2> := u - v\na"),
        format!("~u := {left}\nv := {right}\na<[m_f32]:1,2> := u - v\na"),
    ] {
        on_routes(executor, options, &source, |rt| {
            let data = Data::Matrix(
                vec![
                    Data::F32(F32Bits::from_f32(1.0)),
                    Data::F32(F32Bits::from_f32(0.0)),
                ]
                .into(),
            );
            assert_eq!(output(rt), data, "{source}");
        });
    }
    rejects(
        options,
        "a := | d<m> t<s> | 100<s> 10 |\nx := a[1].d",
        "column d: incompatible dimensions",
    );
    rejects(
        options,
        &format!("a<[m_f32]:1,2> := {left} - [16777216<s_f64> 0<s_f64>]"),
        "arithmetic requires matching dimensions",
    );
}

fn selected_and_nested_stores(executor: &GraphNumericBackend, options: Optimizations) {
    use mech_core::{
        ValueDataDraft as Data,
        snapshot::{Complex32Bits, F32Bits, OptionDraft},
    };
    const EXACT: i64 = 9007199254740993;
    for (prefix, index, rhs) in [
        ("", "1", "9007199254740993"),
        ("", "1", "9007199254740993i64"),
        ("v<i64> := 9007199254740993\n", "1 + 0", "v"),
        ("~i<u32> := 1\n", "i", "9007199254740993"),
    ] {
        let source =
            format!("{prefix}~x<[i64]:1,2> := [0i64 0i64]\n~> tick {{ x[{index}] = {rhs} }}\nx");
        on_routes(executor, options, &source, |rt| {
            rt.step_active_program().unwrap();
            assert_eq!(
                output(rt),
                Data::Matrix(vec![Data::I64(EXACT), Data::I64(0)].into()),
                "{source}"
            );
        });
    }
    let bounds =
        "~x<[i64]:1,2> := [0i64 0i64]\n~i<u32> := 3\n~> tick { x[i] = 9007199254740993 }\nx";
    on_routes(executor, options, bounds, |rt| {
        for _ in 0..2 {
            let error = rt.step_active_program().unwrap_err();
            assert!(
                format!("{error:?}").contains("IndexOutOfRange"),
                "{error:?}"
            );
            assert_eq!(
                output(rt),
                Data::Matrix(vec![Data::I64(0), Data::I64(0)].into())
            );
        }
    });
    let live = "~v<f64> := 2.0\n~p<f64?> := 2.0\n~x<i64?> := 0i64\n~> tick { p = v\n x = p\n v += 0.5 }\nx";
    on_routes(executor, options, live, |rt| {
        rt.step_active_program().unwrap();
        for _ in 0..2 {
            let error = rt
                .step_active_program()
                .err()
                .expect("live fractional payload");
            assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
            assert_eq!(
                output(rt),
                Data::Option(OptionDraft {
                    present: true,
                    value: Some(Box::new(Data::I64(2)))
                })
            );
        }
    });
    let up = F32Bits::from_f32(f32::from_bits(0x3f800001));
    let zero = F32Bits::from_f32(0.0);
    for (suffix, r, i) in [("", up, zero), ("i", zero, up)] {
        let source = format!("n<c32> := 1.000000059604644775390626{suffix}");
        on_routes(executor, options, &source, |rt| {
            assert_eq!(output(rt), Data::Complex32(Complex32Bits::new(r, i)));
        });
    }
    rejects(
        options,
        "v := 2.5\np<f64?> := v\nx<i64?> := p",
        "fractional-integer-store",
    );
    for (source, value) in [
        ("v := 2.0\np<f64?> := v\nx<i64?> := p", Some(Data::I64(2))),
        ("v<f64?> := _\nx<i64?> := v", None),
    ] {
        on_routes(executor, options, source, |rt| {
            assert_eq!(
                output(rt),
                Data::Option(OptionDraft {
                    present: value.is_some(),
                    value: value.clone().map(Box::new)
                })
            );
        });
    }
    for source in [
        "a := [(1.0, 2.5) (2.0, 3.0)]\nx<{f64:i64}> := a",
        "a := [(1.5, 2.0) (2.0, 3.0)]\nx<{i64:f64}> := a",
    ] {
        let product = builder()
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options)
            .compile_source_artifact(source)
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for route in [Route::Source, Route::Artifact, Route::Bytecode] {
            let mut rt = builder().build().unwrap();
            rt.set_graph_optimizations(options);
            let err = executor
                .with(|| match route {
                    Route::Source => rt.load_source_program(source, Retained),
                    Route::Artifact => {
                        rt.load_compiled_program(product.artifact().clone(), Retained)
                    }
                    Route::Bytecode => rt.load_bytecode_program(&bytes, Retained),
                })
                .err()
                .expect("checked map store");
            let reason = format!("{err:?}");
            assert!(
                reason.contains("ActivationKernelExecution") && reason.contains("Arithmetic"),
                "{source}: {reason}"
            );
        }
    }
    for source in [
        "a := [(1.0, 2.0) (2.0, 3.0)]\nx<{i64:i64}> := a",
        "x<{i64:i64}> := [(1.0, 2.0) (2.0, 3.0)]",
    ] {
        on_routes(executor, options, source, |rt| {
            let Data::Map(map) = output(rt) else {
                panic!("expected map")
            };
            assert_eq!(map.len(), 2);
            for (i, entry) in map.iter().enumerate() {
                assert_eq!(
                    entry.items.as_ref(),
                    [Data::I64(i as i64 + 1), Data::I64(i as i64 + 2)]
                );
            }
        });
    }
}

fn evidence_boundaries(executor: &GraphNumericBackend, options: Optimizations) {
    use mech_core::{ValueDataDraft as Data, snapshot::F64Bits};
    let cap = "limit<m> := 2\ncap(x<m>) => <m>\n  ├ * if x > limit => limit\n  └ * => x.\nouter(limit<m>) => <m> := cap(limit).";
    for (x, value) in [(3, 2.), (1, 1.)] {
        on_routes(
            executor,
            options,
            &format!("{cap}\ny := outer({x}<m>)"),
            |rt| {
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(value)));
            },
        );
    }
    rejects(
        options,
        &format!("~{cap}\ny := outer(3<m>)"),
        "unknown name limit",
    );
    // The nested call and arithmetic occur at the same lexical sites but
    // use different specialized signatures and division representations.
    let twice = "half(x<*T>) => <T> := x / 2.\npart(x<*U>) => <U> := half(x).";
    for (last, value) in [
        ("integer", Data::U32(2)),
        ("real-part", Data::F64(F64Bits::from_f64(2.5))),
    ] {
        let source = format!("{twice}\ninteger := part(5u32)\nreal-part := part(5.0<f64>)\n{last}");
        on_routes(executor, options, &source, |rt| {
            assert_eq!(output(rt), value)
        });
    }
    let guarded = "whole(x<m_u32>) => <m_u32> := x.\nguarded(c<cm_u32>) => <m_u32>\n  ├ * if c % 100<cm_u32> == 0 => whole(c)\n  └ * => 0.";
    for (n, m) in [(100, 1), (101, 0), (200, 2)] {
        let source = format!("{guarded}\nx := guarded({n}<cm_u32>)");
        on_routes(executor, options, &source, |rt| {
            assert_eq!(output(rt), Data::U32(m))
        });
    }
    for source in [
        guarded.replace("100<cm_u32>", "10<cm_u32>"),
        guarded.replace("=> 0.", "=> whole(c)."),
    ] {
        rejects(
            options,
            &format!("{source}\nx := guarded(100<cm_u32>)"),
            "unproved scaling or refinement",
        );
    }
    for (from, to) in [("ft_u64", "m_f64"), ("ft_f64", "m_f32")] {
        rejects(
            options,
            &format!("f(x<{to}>) => <{to}> := x.\n~d<{from}> := 1\nx := f(d)"),
            "cannot be passed losslessly",
        );
    }
    for expr in [
        "identity(a[1].d)",
        "identity(v)",
        "identity(identity(a[1].d))",
    ] {
        let source = format!(
            "a := | d<m> t<s> | 100 10 |\nidentity(d<m>) => <m> := d.\nv := a[1].d\nx := {expr}"
        );
        on_routes(executor, options, &source, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(100.0)))
        });
    }
    let capture = "base<m> := 2\nadd(x<m>) => <m> := x + base.\nouter(base<m>) => <m> := add(base).\nx := outer(8<m>)";
    on_routes(executor, options, capture, |rt| {
        assert_eq!(output(rt), Data::F64(F64Bits::from_f64(10.0)))
    });
}

fn semantic_key(source: &str, options: Optimizations) -> [u8; 32] {
    optional_semantic_key(source, options).expect("semantic output identity")
}

fn optional_semantic_key(source: &str, options: Optimizations) -> Option<[u8; 32]> {
    let product = builder()
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options)
        .compile_source_artifact(source)
        .unwrap();
    let artifact = product.artifact();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    let k = artifact.slot_unit_key(artifact.outputs()[0].source);
    assert_eq!(decoded.slot_unit_key(decoded.outputs()[0].source), k);
    k
}

fn retained_kinds(executor: &GraphNumericBackend, options: Optimizations) {
    use mech_core::{ValueDataDraft as Data, snapshot::F64Bits};
    let table = "~a := | d<m> t<s> | 100 10 |\n~> tick { a[1].d += 2<m> }\na[1].d";
    on_routes(executor, options, table, |rt| {
        for (i, want) in [100.0, 102.0, 104.0].into_iter().enumerate() {
            if i > 0 {
                rt.step_active_program().unwrap();
            }
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(want)));
        }
    });
    let key = |source: &str| semantic_key(source, options);
    let meter = key("x<m> := 1");
    assert_ne!(meter, key("x<m_cr64> := 1"));
    assert_ne!(key("x<m_cr64> := 1"), key("x<s_cr64> := 1"));
    assert_eq!(key("x<Ohm_cr64> := 1"), key("x<(V / A)_cr64> := 1"));
    assert_eq!(meter, key("x<m_f64> := 1"));
    for result in ["a - b", "subtract(a, b)"] {
        let program = format!(
            "subtract(x<[m]:1,2>, y<[m]:1,2>) => <[m]:1,2> := x - y.\na<[m]:1,2> := [4 6]\nb<[m]:1,2> := [1 2]\nout := {result}"
        );
        assert_eq!(meter, key(&program));
    }
    assert_ne!(meter, key("x<cm> := 1"));
    assert_ne!(meter, key("x<s> := 1"));
    assert_eq!(meter, key("a := | d<m> t<s> | 1 2 |\nx := a[1].d"));
    let pass = "<ticket!> ::= <u32>\npass(x<ticket!>) => <ticket> := x.\n~owner := ticket(80)\n~d<m_u32> := 10\n~> tick { owner = pass(owner)\n  d /= 2 }";
    for source in [
        pass.to_owned(),
        pass.replace("<u32>\npass", "<[u32]:1,2>\npass")
            .replace("ticket(80)", "ticket([80u32 81u32])"),
    ] {
        let pass = &source;
        on_routes(executor, options, pass, |rt| {
            rt.step_active_program().unwrap();
            for _ in 0..2 {
                let err = rt.step_active_program().err().expect("fractional store");
                assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
                assert!(rt.root_symbol_value("owner").is_err());
                assert!(matches!(
                    rt.root_symbol_value("d").unwrap().value().data(),
                    ValueData::U32(5)
                ));
            }
        });
        rejects(
            options,
            &pass.replace("owner = pass(owner)", "next := pass(owner)"),
            "needs a successor",
        );
        rejects(
            options,
            &pass.replace(
                "owner = pass(owner)",
                "next := pass(owner)\n  old := pass(owner)\n  owner = next",
            ),
            "stale owner owner",
        );
    }
}

fn assert_row(rt: &mech_runtime::MechRuntime, expected: &[f64]) {
    assert_rectangle(rt, [1, expected.len() as u64], expected)
}

fn assert_rectangle(rt: &mech_runtime::MechRuntime, shape: [u64; 2], expected: &[f64]) {
    use mech_core::{FloatWidth, SchemaBody, ValueDataDraft as Data, snapshot::F64Bits};
    let snapshot = rt.program_output_value().unwrap().unwrap();
    let value = snapshot.value();
    let schemas = value.schemas().unwrap();
    let SchemaBody::Matrix {
        element,
        dimensions,
    } = schemas.get(value.schema()).unwrap().body()
    else {
        panic!("output must have a matrix schema");
    };
    assert_eq!(**element, SchemaBody::FloatingPoint(FloatWidth::W64));
    let axes: Vec<_> = dimensions
        .iter()
        .map(|d| value.shape().resolve_dimension(d).unwrap())
        .collect();
    assert_eq!(axes, shape);
    let cells = expected
        .iter()
        .map(|&x| Data::F64(F64Bits::from_f64(x)))
        .collect();
    assert_eq!(output(rt), Data::Matrix(cells));
}

fn fresh_rows(executor: &GraphNumericBackend, options: Optimizations) {
    let functions = "+> sequence\nsame(x<*T>) => <T> := x.\nselect-row(x<[*T]:1,*n>, mask<[bool]:1,n>) => <[T]:1,*k> := [x[j] | j <- 1..=x_length, mask[j]].";
    for (mask, expected) in [
        ("false false false", vec![]),
        ("true false true", vec![1., 3.]),
        ("true true true", vec![1., 2., 3.]),
    ] {
        let source = format!(
            "{functions}\nfew := select-row([1 2 3], [{mask}])\nresult<[f64]:1,{}> := same(few)",
            expected.len()
        );
        on_routes(executor, options, &source, |rt| assert_row(rt, &expected));
    }
    rejects(
        options,
        &format!(
            "{functions}\nfew := select-row([1 2 3], [true false true])\nresult<[f64]:1,1> := same(few)"
        ),
        "shape mismatch",
    );
}

fn optional_literals(executor: &GraphNumericBackend, options: Optimizations) {
    use mech_core::{
        ValueDataDraft as Data,
        snapshot::{F32Bits, OptionDraft},
    };
    let big = 9_007_199_254_740_993i64;
    for (kind, literal, expected) in [
        ("i64", "9007199254740993", Data::I64(big)),
        ("i64", "9007199254740993i64", Data::I64(big)),
        ("i64", "9007199254740993 + 0", Data::I64(big)),
        ("u32", "5 / 2", Data::U32(2)),
        ("u32", "5 / 2 * 2", Data::U32(5)),
        ("u32", "5u32 / 2 * 2", Data::U32(4)),
        ("i64", "-9007199254740993", Data::I64(-big)),
        ("i64", "(9007199254740993)", Data::I64(big)),
        (
            "f32",
            "1.000000059604644775390626",
            Data::F32(F32Bits::from_f32(f32::from_bits(0x3f800001))),
        ),
    ] {
        for source in [
            format!("a<{kind}?> := {literal}"),
            format!("d<m> := 1\na<{kind}?> := {literal}"),
            format!("d<m> := 1\n~a<{kind}?> := 0\na = {literal}"),
            format!("~a<{kind}?> := 0\na = {literal}\na"),
        ] {
            on_routes(executor, options, &source, |rt| {
                assert_eq!(
                    output(rt),
                    Data::Option(OptionDraft {
                        present: true,
                        value: Some(Box::new(expected.clone()))
                    }),
                    "{source}"
                );
            });
        }
    }
    for (prefix, category) in [
        ("", "non-numeric-arithmetic-kind"),
        ("d<m> := 1\n", "no + operation"),
    ] {
        rejects(
            options,
            &format!("{prefix}p<i64?> := 7\nx := p + 1"),
            category,
        );
        for (token, payload) in [("7", Some(Data::I64(7))), ("_", None)] {
            for (binding, tick) in [
                ("x<i64?> := p", false),
                ("~x<i64?> := 0\nx = p", false),
                ("~x<i64?> := 0\n~> tick { x = p }", true),
            ] {
                let source = format!("{prefix}p<i64?> := {token}\n{binding}\nx");
                let expect = |v: Option<Data>| {
                    Data::Option(OptionDraft {
                        present: v.is_some(),
                        value: v.map(Box::new),
                    })
                };
                on_routes(executor, options, &source, |rt| {
                    if tick {
                        assert_eq!(output(rt), expect(Some(Data::I64(0))));
                        rt.step_active_program().unwrap();
                    }
                    assert_eq!(output(rt), expect(payload.clone()), "{source}");
                });
            }
        }
    }
    for source in [
        "x<i64?> := 9007199254740992.5",
        "~x<i64?> := 1\nx = 9007199254740992.5",
    ] {
        rejects(options, source, "invalid-number-literal");
    }
}

const FILTER_ROWS: &str = "+> sequence\nkeep(x<[f64]:1,3>, mask<[bool]:1,3>) => <[f64]:1,3> :=\n  [x[j] | j <- 1..=x_length, mask[j]].";

#[test]
fn a_private_quantity_keeps_the_fixed_return_on_the_filter() {
    use mech_core::{DimensionExpr::Constant, SchemaBody};
    use mech_engine::{BindingDeclaration, ExecutableNodeBody};
    use mech_runtime::{InMemorySourceResolver, SourceRequest};
    let source = "+> rows/{keep}\n~mask<[bool]:1,3> := [true true true]\n\
                  ~> tick { mask[2] = false }\nout := keep([1 2 3], mask)\nout";
    for prefix in ["", "tag<m> := 1\n"] {
        for options in [Optimizations::NONE, Optimizations::ALL] {
            let rows = format!("{prefix}{FILTER_ROWS}\n<+ keep");
            let resolver = InMemorySourceResolver::new()
                .with_string("main.mec", source)
                .with_string("rows", rows.clone())
                .with_string("./rows.mec", rows);
            let product = builder()
                .source_resolver(resolver)
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options)
                .compile_canonical_root(SourceRequest::new("main.mec"))
                .unwrap();
            let decoded =
                mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
            for artifact in [product.artifact(), &decoded] {
                let row = artifact
                    .nodes()
                    .iter()
                    .find(|n| matches!(n.body, ExecutableNodeBody::Comprehension(_)))
                    .expect("a live filter");
                let BindingDeclaration::Output { target, .. } =
                    artifact.bindings()[row.output_bindings.start as usize]
                else {
                    panic!("missing filter output")
                };
                let schema = artifact.slots()[target.get() as usize].schema;
                assert!(matches!(artifact.schemas().get(schema).unwrap().body(),
                    SchemaBody::Matrix { dimensions, .. }
                        if dimensions.as_ref() == [Constant(1), Constant(3)]));
                let mut rt = builder().build().unwrap();
                rt.set_graph_optimizations(options);
                rt.load_compiled_program(artifact.clone(), Retained)
                    .unwrap();
                for _ in 0..2 {
                    assert_row(&rt, &[1., 2., 3.]);
                    let error = rt.step_active_program().expect_err("short filter return");
                    assert!(format!("{error:?}").contains("InvalidShape"), "{error:?}");
                }
                assert_row(&rt, &[1., 2., 3.]);
            }
        }
    }
}

fn filter_returns(executor: &GraphNumericBackend, options: Optimizations) {
    use mech_runtime::{InMemorySourceResolver, ModuleBuildOptions, SourceRequest};
    let rows = FILTER_ROWS;
    let request = || SourceRequest::new("main.mec");
    let config = || ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]);
    for imported in [false, true] {
        for linked in [false, true] {
            let fresh = rows.replace("=> <[f64]:1,3>", "=> <[f64]:1,*k>");
            for (body, fixed) in [(rows, true), (fresh.as_str(), false)] {
                // The starred return already selects typed shape resolution.
                if !fixed && linked {
                    continue;
                }
                let header = if imported { "+> rows/{keep}" } else { body };
                let neighbor = if linked { "length<m> := 1\n" } else { "" };
                let full = &[1., 2., 3.][..];
                for (mask, expected, live) in [
                    ("[true false true]", &[1., 3.][..], false),
                    ("[false false false]", &[][..], false),
                    ("[true true true]", full, false),
                    ("mask", full, true),
                ] {
                    let state = if live {
                        "~mask<[bool]:1,3> := [true true true]\n~> tick { mask[2] = false }\n"
                    } else {
                        ""
                    };
                    let receiver = if fixed { "<[f64]:1,3>" } else { "" };
                    let source = format!(
                        "{neighbor}{header}\n{state}out{receiver} := keep([1 2 3], {mask})\nout"
                    );
                    let sources = || {
                        builder().source_resolver(
                            InMemorySourceResolver::new()
                                .with_string("main.mec", source.clone())
                                .with_string("rows", format!("{body}\n<+ keep"))
                                .with_string("./rows.mec", format!("{body}\n<+ keep")),
                        )
                    };
                    let product = sources()
                        .build_compiler()
                        .unwrap()
                        .with_graph_optimizations(options)
                        .compile_canonical_roots_artifact(&[request()], config());
                    if fixed && expected.len() != 3 {
                        let error = product.err().unwrap_or_else(|| panic!("accepted {source}"));
                        let why = format!("{error:?}");
                        assert!(
                            why.contains("CanonicalProgramCompilationError")
                                && why.contains("shape mismatch")
                                && !why.contains("unsupported-checked-call"),
                            "{source}: {why}"
                        );
                        continue;
                    }
                    let product = product.unwrap_or_else(|e| panic!("{source}: {e:?}"));
                    let artifact = product.artifact();
                    let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
                    for route in [Route::Source, Route::Artifact, Route::Bytecode] {
                        let mut rt = match route {
                            Route::Source => sources(),
                            _ => builder(),
                        }
                        .build()
                        .unwrap();
                        rt.set_graph_optimizations(options);
                        executor.with(|| {
                            match route {
                                Route::Source => {
                                    rt.load_root_program(request(), config(), Retained)
                                }
                                Route::Artifact => {
                                    rt.load_compiled_program(artifact.clone(), Retained)
                                }
                                Route::Bytecode => rt.load_bytecode_program(&bytes, Retained),
                            }
                            .unwrap_or_else(|e| panic!("{source} {route:?}: {e:?}"));
                            assert_row(&rt, expected);
                            if live && !fixed {
                                rt.step_active_program().unwrap();
                                assert_row(&rt, &[1., 3.]);
                            } else if live {
                                for _ in 0..2 {
                                    let e = rt.step_active_program().err().unwrap_or_else(|| {
                                        panic!("published short return: {source}")
                                    });
                                    let why = format!("{e:?}");
                                    assert!(
                                        why.contains("InvalidShape") || why.contains("Constraint"),
                                        "{source}: {why}"
                                    );
                                    assert_row(&rt, full);
                                }
                            }
                        });
                    }
                }
            }
        }
    }
}

pub const NAMED_JOURNEY: &str = "<journey> := <| distance<m> duration<s> |:1>\nraw := | distance<ft> duration<s> | 100 10 |\ntrip<journey> := raw\nspeed<(m / s)_f64> := trip[1].distance / trip[1].duration";

fn table_sources(executor: &GraphNumericBackend, options: Optimizations) {
    use mech_core::{ValueDataDraft as Data, snapshot::F64Bits};
    let speed = |bits| Data::F64(F64Bits::from_f64(f64::from_bits(bits)));
    on_routes(executor, options, NAMED_JOURNEY, |rt| {
        assert_eq!(output(rt), speed(0x4008624dd2f1a9fc));
    });
    let two = NAMED_JOURNEY
        .replace(":1>", ":2>")
        .replace("100 10 |", "100 10 | 200 10 |")
        .replace("[1]", "[2]");
    on_routes(executor, options, &two, |rt| {
        assert_eq!(output(rt), speed(0x4018624dd2f1a9fc));
    });
    let widened = "<samples> := <| d<m_f64> |:1>\nraw := | d<m_f32> | 16777217 |\na<samples> := raw\nx := a[1].d";
    on_routes(executor, options, widened, |rt| {
        assert_eq!(output(rt), speed(0x4170000000000000));
    });
    rejects(
        options,
        &NAMED_JOURNEY.replace("distance<ft>", "distance<s>"),
        "incompatible dimensions",
    );
    let live = NAMED_JOURNEY.replace("raw :=", "~raw :=").replace(
        "trip<journey>",
        "~> tick { raw[1].distance += 100<ft> }\ntrip<journey>",
    ) + "\nspeed";
    on_routes(executor, options, &live, |rt| {
        assert_eq!(output(rt), speed(0x4008624dd2f1a9fc));
        executor.reset_stats();
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), speed(0x4018624dd2f1a9fc));
        assert_eq!(executor.stats().calls[3], 1, "one live division");
        eprintln!(
            "live journey {} {options:?} {:?}",
            executor.name(),
            executor.stats()
        );
        assert_float_dispatch(executor);
    });
    let fraction = "<samples> := <| d<m_u32> |:1>\n~raw := | d<cm_u32> | 100 |\n~> tick { raw[1].d += 1<cm_u32> }\ntrip<samples> := raw\ntrip[1].d";
    on_routes(executor, options, fraction, |rt| {
        assert_eq!(output(rt), Data::U32(1));
        for _ in 0..2 {
            let error = rt.step_active_program().err().expect("fractional column");
            assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
            assert_eq!(output(rt), Data::U32(1));
        }
    });
}

#[test]
fn retained_fences_preserve_ordered_results_and_presentation_slots() {
    use mech_core::ValueDataDraft::U32;
    use mech_runtime::{InMemorySourceResolver, ModuleBuildOptions, SourceRequest};

    let first = "```mech\nstart := 6u32\nfirst := start / 2u32\n```\n\n\
                 ```mech:worker\nfirst := 99u32\n```\n\n\
                 ```mech:disabled\nfirst := 22u32\n```\n\n\
                 ```mech:hidden\nnext := first + 1u32\n```\n";
    let second = "```mech{output: false}\nother := next + 2u32\n```\n\n\
                  ```mech\nanswer := other + 1u32\n```\n";
    for prefix in ["", "tag<m> := 1\n\n"] {
        let resolver = InMemorySourceResolver::new()
            .with_string("one.mec", format!("{prefix}{first}"))
            .with_string("two.mec", second);
        let mut compiler = builder()
            .source_resolver(resolver)
            .build_compiler()
            .unwrap();
        let product = compiler
            .compile_canonical_roots(
                &[SourceRequest::new("one.mec"), SourceRequest::new("two.mec")],
                ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
            )
            .unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
        for artifact in [product.artifact(), &decoded] {
            let outputs = artifact.outputs();
            assert_eq!(outputs.len(), 4);
            assert_eq!(outputs[0].name, "next");
            assert_eq!(outputs[1].name, "answer");
            assert!(
                outputs[2]
                    .name
                    .ends_with(&format!(":fence:{}", prefix.len()))
            );
            assert!(
                outputs[3]
                    .name
                    .ends_with(&format!(":fence:{}", second.rfind("```mech").unwrap()))
            );
            let mut rt = builder().build().unwrap();
            rt.load_compiled_program(artifact.clone(), Retained)
                .unwrap();
            for (output, expected) in outputs.iter().zip([4, 7, 3, 7]) {
                let snapshot = rt.output_value(output.output).unwrap().unwrap();
                assert_eq!(
                    snapshot.value().canonical_data_draft().unwrap(),
                    U32(expected)
                );
            }
        }
    }
}

#[test]
fn retained_fence_projection_preserves_unit_identity() {
    let source = "```mech\ndistance<m> := 3\n```\n\nanswer := 7u32";
    let product = builder()
        .build_compiler()
        .unwrap()
        .compile_source(source)
        .unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
    for artifact in [product.artifact(), &decoded] {
        let outputs = artifact.outputs();
        assert_eq!(outputs.len(), 2);
        assert_eq!(outputs[0].name, "result");
        assert_eq!(outputs[1].name, "document:fence:0");
        assert!(artifact.slot_unit_key(outputs[0].source).is_none());
        assert!(artifact.slot_unit_key(outputs[1].source).is_some());
    }
}

#[test]
fn retained_fences_check_ownership_only_on_the_selected_value() {
    let source = "<ticket!> ::= <u64>\nfinish(t<ticket!>) => <u32> := 7.\n\n\
                  ```mech\nowner := ticket(1u64)\n```\n\nanswer := finish(owner)";
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        rejects(opt, source, "export of an affine owner");
        for safe in [
            source.replace("```mech", "```mech:hidden"),
            source.replace("1u64)", "1u64)\nintermediate := 2u32"),
        ] {
            builder()
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt)
                .compile_source_artifact(&safe)
                .unwrap();
        }
    }
}

#[test]
fn retained_fences_never_duplicate_a_visible_document_result() {
    use mech_engine::{CanonicalSourceFrontend, SourceDocumentOutputKind};
    let catalog = mech_stdlib::source_catalog();
    for (info, shown) in [
        ("mech", true),
        ("mech:hidden", false),
        ("mech{output: false}", false),
    ] {
        let document = mech_runtime::SourceDocument::parse_resolved(
            "memory:root.mec",
            mech_syntax::document::Revision(0),
            format!("```{info}\ndistance<m> := 3\n```\n"),
            Default::default(),
        )
        .unwrap();
        let (graph, _) = CanonicalSourceFrontend
            .compile_document_projection_with_grants(
                "main",
                &document.document(),
                Some(catalog.clone()),
                &Default::default(),
                &Default::default(),
                &Default::default(),
                Optimizations::ALL,
                Some(&Default::default()),
                None,
                None,
                |_, _| Ok(None),
            )
            .unwrap();
        let bindings = graph.document_outputs();
        assert_eq!(bindings.len(), if shown { 2 } else { 1 });
        assert_eq!(bindings[0].kind, SourceDocumentOutputKind::Program);
        assert!(!bindings[0].visible);
        if shown {
            assert_eq!(bindings[1].kind, SourceDocumentOutputKind::Fence);
            assert!(bindings[1].visible);
        }
    }
}

#[test]
fn inline_comments_refuse_missing_answers_and_affine_aliases() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n\n"] {
            let source = format!("Shown {{ans}}.\n\n{prefix}answer := 4u32");
            rejects(opt, &source, "ans requires a preceding interactive value");
        }
        rejects(
            opt,
            "<ticket!> ::= <u64>\nfinish(t<ticket!>) => <u32> := 7.\nowner := ticket(1u64) -- {ans}\nanswer := finish(owner)",
            "presentation cannot capture ownership or authority",
        );
    }
}

#[test]
fn ordered_inline_snapshots_keep_each_version_before_a_later_definition() {
    use mech_core::ValueDataDraft::U32;
    use mech_runtime::{InMemorySourceResolver, ModuleBuildOptions, SourceRequest};

    for prefix in ["", "tag<m> := 1\n"] {
        for (first, second) in [
            (
                "~counter := 1u32",
                "Preview {counter + later}. Next {counter + 3u32}.\n\ncounter += 10u32\nlater := 2u32",
            ),
            (
                "ready := 0u32",
                "Preview {counter + later}. Next {counter + 3u32}.\n\n~counter := 1u32\ncounter += 10u32\nlater := 2u32",
            ),
        ] {
            let resolver = InMemorySourceResolver::new()
                .with_string("one.mec", format!("{prefix}{first}"))
                .with_string("two.mec", format!("{second}\nanswer := counter + later"));
            let product = builder()
                .source_resolver(resolver)
                .build_compiler()
                .unwrap()
                .compile_canonical_roots(
                    &[SourceRequest::new("one.mec"), SourceRequest::new("two.mec")],
                    ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
                )
                .unwrap();
            let decoded =
                mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
            for artifact in [product.artifact(), &decoded] {
                let outputs = artifact.outputs();
                assert_eq!(outputs.len(), 4);
                assert_eq!(outputs[1].name, "answer");
                assert!(outputs[2].name.contains(":inline:"));
                let mut rt = builder().build().unwrap();
                rt.load_compiled_program(artifact.clone(), Retained)
                    .unwrap();
                for (index, expected) in [(1, 13), (2, 3), (3, 4)] {
                    let snapshot = rt.output_value(outputs[index].output).unwrap().unwrap();
                    assert_eq!(
                        snapshot.value().canonical_data_draft().unwrap(),
                        U32(expected),
                        "{prefix}{first} | {second}"
                    );
                }
                rt.step_active_program().unwrap();
                let value = rt.output_value(outputs[2].output).unwrap().unwrap();
                assert_eq!(value.value().canonical_data_draft().unwrap(), U32(13));
            }
        }
    }
}

#[test]
fn inline_comments_observe_the_preceding_answer_without_replacing_it() {
    use mech_core::ValueDataDraft::U32;
    for prefix in ["", "tag<m> := 1\n"] {
        let source =
            format!("{prefix}answer := 7u32 -- First {{ans + 1u32}}, then {{ans + 2u32}}.");
        let product = builder()
            .build_compiler()
            .unwrap()
            .compile_source(&source)
            .unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
        for artifact in [product.artifact(), &decoded] {
            assert_eq!(artifact.outputs().len(), 3);
            let mut rt = builder().build().unwrap();
            rt.load_compiled_program(artifact.clone(), Retained)
                .unwrap();
            for (output, expected) in artifact.outputs().iter().zip([7, 8, 9]) {
                let snapshot = rt.output_value(output.output).unwrap().unwrap();
                assert_eq!(
                    snapshot.value().canonical_data_draft().unwrap(),
                    U32(expected)
                );
            }
        }
    }
}

#[test]
fn ordered_inline_and_comment_results_keep_their_slots_and_origins() {
    use mech_core::ValueDataDraft::U32;
    use mech_runtime::{InMemorySourceResolver, ModuleBuildOptions, SourceRequest};

    let body = "Preview {start + 2u32}.\n\n\
                start := 3u32 -- Note {start + 1u32}.\n\n\
                ```mech\nnext := start + 3u32\n```\n\n\
                Shown {next + 2u32}.\n";
    let second = "answer := next + 1u32 -- Note {answer + 3u32}.\n";
    for prefix in ["", "tag<m> := 1\n\n"] {
        let first = format!("{prefix}{body}");
        let resolver = InMemorySourceResolver::new()
            .with_string("one.mec", first.clone())
            .with_string("two.mec", second);
        let product = builder()
            .source_resolver(resolver)
            .build_compiler()
            .unwrap()
            .compile_canonical_roots(
                &[SourceRequest::new("one.mec"), SourceRequest::new("two.mec")],
                ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]),
            )
            .unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
        for artifact in [product.artifact(), &decoded] {
            let outputs = artifact.outputs();
            assert_eq!(outputs.len(), 7);
            assert_eq!(outputs[0].name, "root:0:result");
            assert_eq!(outputs[1].name, "answer");
            for (output, (role, offset)) in outputs[2..].iter().zip([
                ("inline", first.find("{start").unwrap()),
                ("inline", first.rfind("{start").unwrap()),
                ("fence", first.find("```mech").unwrap()),
                ("inline", first.find("{next").unwrap()),
                ("inline", second.find("{answer").unwrap()),
            ]) {
                assert!(
                    output.name.ends_with(&format!(":{role}:{offset}")),
                    "{}",
                    output.name
                );
            }
            let mut rt = builder().build().unwrap();
            rt.load_compiled_program(artifact.clone(), Retained)
                .unwrap();
            for (output, value) in outputs.iter().zip([8, 7, 5, 4, 6, 8, 10]) {
                let snapshot = rt.output_value(output.output).unwrap().unwrap();
                assert_eq!(snapshot.value().canonical_data_draft().unwrap(), U32(value));
            }
        }
    }
}

#[test]
fn inline_presentation_preserves_quantity_identity_and_checks_dimensions() {
    let source = "distance<m> := 3\n\nShown {distance + 2<m>}.\n";
    let product = builder()
        .build_compiler()
        .unwrap()
        .compile_source(source)
        .unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
    for artifact in [product.artifact(), &decoded] {
        let outputs = artifact.outputs();
        assert_eq!(outputs.len(), 2);
        assert_eq!(outputs[0].name, "result");
        assert!(outputs[1].name.starts_with("document:inline:"));
        let key = artifact.slot_unit_key(outputs[0].source).unwrap();
        assert_eq!(artifact.slot_unit_key(outputs[1].source), Some(key));
    }
    rejects(
        Optimizations::ALL,
        &source.replace("2<m>", "2<s>"),
        "arithmetic requires matching dimensions",
    );
}
