//! Explicit measurement operations are ordinary Platform modules. The
//! client has no rights to inspect a nominal point or logarithmic level.
use super::*;
use std::f64::consts::{FRAC_PI_2, PI};

const MODULES: &[(&str, &str)] = &[
    (
        "temperature",
        include_str!("../../../../examples/draft16/temperature.mec"),
    ),
    (
        "angles",
        include_str!("../../../../examples/draft16/angles.mec"),
    ),
    (
        "phases",
        include_str!("../../../../examples/draft16/phases.mec"),
    ),
    (
        "levels",
        include_str!("../../../../examples/draft16/levels.mec"),
    ),
    (
        "transforms",
        include_str!("../../../../examples/draft16/transforms.mec"),
    ),
];

fn check(ex: &GraphNumericBackend, opt: Optimizations, src: &str, expected: Data) {
    on_modules(ex, opt, src, Default::default(), MODULES, |rt| {
        assert_eq!(output(rt), expected, "{src}");
    });
}

fn rational(numerator: i64, denominator: u64) -> Data {
    Data::Rational64 {
        numerator,
        denominator,
    }
}

#[test]
fn temperature_points_and_differences_have_distinct_contracts() {
    cpu(temperatures)
}

pub fn temperatures(ex: &GraphNumericBackend, opt: Optimizations) {
    for (expr, n, d) in [
        ("celsius-reading(in-celsius(fahrenheit(32r64)))", 0, 1),
        ("y<K_r64> := 180<degree-F_r64>
y", 100, 1),
        (
            "difference(in-celsius(fahrenheit(212r64)), in-celsius(fahrenheit(32r64)))",
            100,
            1,
        ),
        ("fahrenheit-reading(in-fahrenheit(celsius(-40r64)))", -40, 1),
        (
            "difference(in-celsius(fahrenheit(212r64)), celsius(0r64))",
            100,
            1,
        ),
        (
            "celsius-reading(shift(celsius(0r64), 1<degree-F_r64>))",
            5,
            9,
        ),
        (
            "celsius-reading(shift(celsius(1r64), -1<degree-C_r64>))",
            0,
            1,
        ),
        ("y<K_r64> := 1<degree-C_r64> + 1<degree-F_r64>\ny", 14, 9),
    ] {
        check(
            ex,
            opt,
            &format!("+> temperature/*\n{expr}"),
            rational(n, d),
        )
    }
    for (expr, why) in [
        ("celsius(1r64) + celsius(2r64)", "nominal arithmetic"),
        ("celsius(1r64) * 2", "nominal arithmetic"),
        (
            "difference(celsius(0r64), fahrenheit(32r64))",
            "expected temperature/celsius, found temperature/fahrenheit",
        ),
        (
            "raw<r64> := celsius(2r64)",
            "cannot unwrap temperature/celsius",
        ),
    ] {
        reject_module(opt, &format!("+> temperature/*\n{expr}"), MODULES, why);
    }
}

#[test]
fn frames_and_rates_use_live_external_parameters() {
    cpu(frames_and_rates)
}

pub fn frames_and_rates(ex: &GraphNumericBackend, opt: Optimizations) {
    for (src, first, next) in [
        (
            "~origin<m> := 3\n~> tick { origin += 2<m> }\ny := world-meters(in-world(local(2<m>), origin))\ny",
            bits(5.),
            bits(7.),
        ),
        (
            "~origin<m> := 3\n~> tick { origin += 2<m> }\ny := local-meters(in-local(world(5<m>), origin))\ny",
            bits(2.),
            bits(0.),
        ),
        (
            "~rate<(eur / usd)_r64> := 3/4\n~> tick { rate = 1/2<eur / usd> }\ny := exchange(3<usd_r64>, rate)\ny",
            rational(9, 4),
            rational(3, 2),
        ),
    ] {
        let src = format!("+> transforms/*\n{src}");
        on_modules(ex, opt, &src, Default::default(), MODULES, |rt| {
            assert_eq!(output(rt), first, "{src}");
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), next, "{src}")
        });
    }
    for (expr, why) in [
        (
            "world-meters(local(2<m>))",
            "expected transforms/world, found transforms/local",
        ),
        ("price<eur_r64> := 2<usd>", "incompatible dimensions"),
    ] {
        reject_module(opt, &format!("+> transforms/*\n{expr}"), MODULES, why);
    }
}

#[test]
fn angle_conversion_phase_and_roots_are_explicit() {
    cpu(angles)
}

pub fn angles(ex: &GraphNumericBackend, opt: Optimizations) {
    check(
        ex,
        opt,
        "+> angles/*\nwrap-degrees(18446744073709551615u64)",
        Data::U64(15),
    );
    check(
        ex,
        opt,
        "+> angles/*\nin-radians(degree(90.0))",
        bits(FRAC_PI_2),
    );
    for (z, value) in [
        ("1i", FRAC_PI_2),
        ("-1i", -FRAC_PI_2),
        ("-1<c64>", PI),
        ("1<c64>", 0.),
    ] {
        check(ex, opt, &format!("+> phases/*\nphase({z})"), bits(value));
    }
    for (z, order, re, im) in [
        ("0i", 3, 0f64, 0f64),
        ("3 + 4i", 2, 2., 1.),
        ("-4<c64>", 2, 0., 2.),
        ("-4<c64>", 1, -4., 0.),
        ("8<c64>", 3, 2., 0.),
        ("1e300<c64>", 2, 1e150, 0.),
        ("1e-300<c64>", 2, 1e-150, 0.),
    ] {
        let src = format!("+> phases/*\nprincipal-root({z}, {order}u32)");
        on_modules(ex, opt, &src, Default::default(), MODULES, |rt| {
            let Data::Complex64(v) = output(rt) else {
                panic!("{src}")
            };
            for (got, want) in [(v.real().to_f64(), re), (v.imaginary().to_f64(), im)] {
                let limit = if want == 0.0 {
                    if re == 0. && im == 0. { 0. } else { 2e-15 }
                } else {
                    want.abs() * 4e-15
                };
                assert!((got - want).abs() <= limit, "{src}: {got} vs {want}");
            }
        });
    }
    for (src, why) in [
        (
            "+> angles/*\nx<rad> := degree(90.0)",
            "cannot unwrap angles/degree",
        ),
        ("x<m> := 2\nx ^ 0.5", "fractional result"),
    ] {
        reject_module(opt, src, MODULES, why);
    }
}

#[test]
fn logarithmic_levels_require_a_named_reference_and_positive_ratio() {
    cpu(levels)
}

pub fn levels(ex: &GraphNumericBackend, opt: Optimizations) {
    for (expr, value) in [
        ("power-reading(power-level(1<mW>))", 0.0),
        ("power-reading(power-level(1<W>))", 30.0),
        ("amplitude-reading(amplitude-level(10<V>))", 20.0),
        (
            "power-reading(combine-power(power-level(1<mW>),power-level(9<mW>)))",
            10.0,
        ),
    ] {
        let src = format!("+> levels/*\n{expr}");
        on_modules(ex, opt, &src, Default::default(), MODULES, |rt| {
            let Data::F64(v) = output(rt) else {
                panic!("{src}")
            };
            assert!((v.to_f64() - value).abs() < 1e-12, "{src}: {v:?}");
        });
    }
    for (expr, why) in [
        (
            "power-level(1<mW>) + power-level(1<mW>)",
            "nominal arithmetic",
        ),
        ("x<dBm> := 1<W>", "private constructor"),
        (
            "power(amplitude-level(1<V>))",
            "expected levels/dBm, found levels/dBV",
        ),
    ] {
        reject_module(opt, &format!("+> levels/*\n{expr}"), MODULES, why)
    }
}

#[test]
fn client_preconditions_run_before_the_protected_operation() {
    cpu(preconditions)
}
pub fn preconditions(ex: &GraphNumericBackend, opt: Optimizations) {
    for (label, module, expr) in [
        ("nonzero", "phases", "phase(0i)"),
        ("positive-order", "phases", "principal-root(0i, 0u32)"),
        ("positive-power", "levels", "power-level(0<W>)"),
        ("positive-rms", "levels", "amplitude-level(-1<V>)"),
        (
            "positive-quote",
            "transforms",
            "exchange(2<usd_r64>, 0<eur / usd>)",
        ),
    ] {
        // The defining module can evaluate the call against its own body.
        let (_, source) = MODULES.iter().find(|(name, _)| *name == module).unwrap();
        reject_module(
            opt,
            &format!("{source}\n{expr}"),
            MODULES,
            &format!("invariant {label} failed"),
        );
        // A separately compiled caller sees only the signature. The
        // invariant travels with the body and must run before publication.
        let client = format!("+> {module}/*\n{expr}");
        let artifact = module_builder(MODULES)
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&client)
            .unwrap();
        let wire = mech_engine::encode_program_artifact_bytecode_v1(artifact.artifact()).unwrap();
        for route in [Route::Source, Route::Artifact, Route::Bytecode] {
            let mut rt = if matches!(route, Route::Source) {
                module_builder(MODULES)
            } else {
                builder()
            }
            .build()
            .unwrap();
            rt.set_graph_optimizations(opt);
            ex.with(|| {
                let err = match route {
                    Route::Source => rt.load_source_program(&client, Retained),
                    Route::Artifact => {
                        rt.load_compiled_program(artifact.artifact().clone(), Retained)
                    }
                    Route::Bytecode => rt.load_bytecode_program(&wire, Retained),
                }
                .err()
                .unwrap_or_else(|| panic!("{route:?}: published {expr}"));
                let why = format!("{err:?}");
                assert!(why.contains("LexicalIntegrity"), "{route:?} {expr} {why}");
                assert!(rt.program_output_value().unwrap().is_none());
            });
        }
    }
}

#[test]
fn failed_measurements_keep_the_previous_sample_for_retry() {
    cpu(live)
}
pub fn live(ex: &GraphNumericBackend, opt: Optimizations) {
    for (module, expression, retry, first, second) in [
        ("phases", "phase(x * 1i)", "-v", FRAC_PI_2, -FRAC_PI_2),
        (
            "levels",
            "amplitude-reading(amplitude-level(x * 1<V>))",
            "v * 10.0",
            0.,
            20.,
        ),
    ] {
        let src = format!(
            r#"+> {module}/*
zero(v<f64>) => <f64> := 0.0.
resume(v<f64>) => <f64> := {retry}.
<+ zero
<+ resume
~step<f64 => f64> := zero
~x<f64> := 1
~> tick {{ x = step(x) }}
out := {expression}
out"#
        );
        on_modules(ex, opt, &src, Default::default(), MODULES, |rt| {
            assert_eq!(output(rt), bits(first));
            for _ in 0..2 {
                let e = rt.step_active_program().unwrap_err();
                assert!(
                    format!("{e:?}").contains("LexicalIntegrity"),
                    "{src}: {e:?}"
                );
                assert_eq!(output(rt), bits(first));
                assert_eq!(
                    rt.root_symbol_value("x")
                        .unwrap()
                        .value()
                        .canonical_data_draft()
                        .unwrap(),
                    bits(1.)
                );
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            rt.select_callback("step", "main", "resume").unwrap();
            ex.reset_stats();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), bits(second));
        })
    }
}
