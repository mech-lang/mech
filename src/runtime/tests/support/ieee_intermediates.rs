//! The source arithmetic policy travels with the compiled graph. Host input
//! and publication stay checked under both policies.
use super::super::sample_feed::{SampleFeed, one};
use super::*;
use mech_runtime::{InMemorySourceResolver, ModuleBuildOptions, SourceDocument, SourceRequest};

const INPUT: SampleFeed = SampleFeed {
    base: "sensor://logistic/input",
    fields: &["x"],
};
const SAMPLE: f64 = 1010.583223419007;
const LOGISTIC: &str = r#"+> math
logistic(value<f64>) => (activation<f64>) :=
  activation := 1.0 / (1.0 + math/exp(0.0 - value))."#;
const FEED: &str = "@feed := sensor://logistic/input{:read(x<f64>)}\nx := @feed/x";
const OVERFLOW: &str = "~x<f64> := -1010.583223419007\nlogistic(x)";

fn document(source: &str) -> SourceDocument {
    SourceDocument::parse_resolved(
        "memory:logistic.mec",
        mech_syntax::document::Revision(0),
        source,
        Default::default(),
    )
    .unwrap()
}

fn assert_sample(rt: &mech_runtime::MechRuntime, expected: f64) {
    let Data::F64(value) = output(rt) else {
        panic!("expected an f64 result");
    };
    // Bit equality distinguishes positive zero from negative zero.
    assert_eq!(value.bits(), expected.to_bits());
}

fn reject_twice(
    ex: &GraphNumericBackend,
    rt: &mut mech_runtime::MechRuntime,
    previous: f64,
    recovered: f64,
    checked_exp: bool,
) {
    let before = rt.program_execution_info();
    for attempt in 1..=2 {
        ex.reset_stats();
        let error = one(INPUT, rt, -SAMPLE).expect_err("cannot publish a nonfinite value");
        assert!(error.kind_message().contains("Arithmetic"), "{error:?}");
        if checked_exp {
            // Only the subtraction ran. A check deferred to the addition
            // or the quotient would let another primitive start.
            assert_eq!(ex.stats().calls, [0, 1, 0, 0]);
        }
        assert_sample(rt, previous);
        assert_eq!(rt.resident_staged_effect_count(), Some(0));
        let now = rt.program_execution_info();
        assert_eq!(now.resident_accepted_turns, before.resident_accepted_turns);
        assert_eq!(
            now.resident_rejected_turns,
            before.resident_rejected_turns + attempt
        );
    }
    one(INPUT, rt, 0.0).unwrap();
    assert_sample(rt, recovered);
    assert_eq!(
        rt.program_execution_info().resident_accepted_turns,
        before.resident_accepted_turns + 1
    );
}

#[test]
fn nonfinite_host_packets_never_enter_an_ieee_expression() {
    use mech_runtime::{RuntimeHostInput, RuntimeHostInputSource, RuntimeHostInputValue};
    cpu(|ex, opt| {
        // Bypass the sample driver's own validation. The runtime must reject
        // infinity even when the reciprocal would give a finite result.
        let source = format!("{FEED}\n1.0 / (x + 1.0)");
        for ieee in [false, true] {
            let doc = document(&source).with_ieee_intermediates(ieee);
            on_resolved_input(
                ex,
                opt,
                &source,
                Default::default(),
                builder,
                Some(INPUT),
                Some(&doc),
                |rt| {
                    one(INPUT, rt, 1.0).unwrap();
                    assert_sample(rt, 0.5);
                    for x in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
                        ex.reset_stats();
                        let packet = RuntimeHostInput::single(
                            RuntimeHostInputSource::new(INPUT.base, "x").unwrap(),
                            RuntimeHostInputValue::F64(x),
                        );
                        let accepted = rt.program_execution_info().resident_accepted_turns;
                        let result = rt
                            .ingress()
                            .submit(packet)
                            .and_then(|_| rt.drain_host_inputs(1));
                        assert!(result.is_err(), "accepted host input {x} with IEEE={ieee}");
                        assert_eq!(
                            rt.program_execution_info().resident_accepted_turns,
                            accepted
                        );
                        assert_sample(rt, 0.5);
                        assert_eq!(ex.stats().calls, [0; 4]);
                    }
                    one(INPUT, rt, 3.0).unwrap();
                    assert_sample(rt, 0.25);
                },
            );
        }
    });
}

#[test]
fn checked_logistic_aborts_at_exp_and_recovers() {
    cpu(checked_logistic);
}

pub fn checked_logistic(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = format!("{LOGISTIC}\n\n{FEED}\nlogistic(x)");
    on_host(
        ex,
        opt,
        &source,
        Default::default(),
        &[],
        Some(INPUT),
        |rt| {
            one(INPUT, rt, 0.0).unwrap();
            assert_sample(rt, 0.5);
            // Make recovery at zero distinguishable from the prior publication.
            one(INPUT, rt, SAMPLE).unwrap();
            assert_sample(rt, 1.0);
            reject_twice(ex, rt, 1.0, 0.5, true);
        },
    );
}

#[test]
fn ieee_logistic_publishes_positive_zero_but_rejects_nonfinite_output() {
    cpu(ieee_logistic);
}

pub fn ieee_logistic(ex: &GraphNumericBackend, opt: Optimizations) {
    for (expression, finite) in [
        ("logistic(x)", true),
        ("1.0 / (1.0 + math/exp(0.0 - x))", true),
        ("math/exp(0.0 - x)", false),
    ] {
        let source = format!("{LOGISTIC}\n\n{FEED}\n{expression}");
        let doc = document(&source).with_ieee_intermediates(true);
        on_resolved_input(
            ex,
            opt,
            &source,
            Default::default(),
            builder,
            Some(INPUT),
            Some(&doc),
            |rt| {
                one(INPUT, rt, SAMPLE).unwrap();
                if finite {
                    assert_sample(rt, 1.0);
                    one(INPUT, rt, -SAMPLE).unwrap();
                    assert_sample(rt, 0.0);
                    one(INPUT, rt, 0.0).unwrap();
                    assert_sample(rt, 0.5);
                } else {
                    assert_sample(rt, 0.0);
                    reject_twice(ex, rt, 0.0, 1.0, false);
                }
            },
        );
    }
}

#[test]
fn source_mode_is_local_to_compilation_and_fixed_in_bytecode() {
    cpu(|ex, opt| {
        let source = format!("{LOGISTIC}\n\n{OVERFLOW}");
        let checked = document(&source);
        let ieee = checked.clone().with_ieee_intermediates(true);
        assert_ne!(checked, ieee);
        let mut compiler = builder()
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt);
        let revision =
            |product: mech_engine::ProgramArtifactCompilationProduct| product.artifact().revision();
        let original = revision(compiler.compile_document_artifact(&checked).unwrap());
        let product = compiler.compile_document_artifact(&ieee).unwrap();
        let compiled = product.artifact().revision();
        assert_ne!(compiled, original);
        assert_eq!(
            revision(compiler.compile_document_artifact(&checked).unwrap()),
            original
        );
        let mut compiler = compiler.with_ieee_intermediates(true);
        assert_eq!(
            revision(compiler.compile_document_artifact(&checked).unwrap()),
            compiled
        );
        assert_eq!(
            revision(
                compiler
                    .with_ieee_intermediates(false)
                    .compile_document_artifact(&ieee)
                    .unwrap()
            ),
            original
        );
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        let file = "program.mecb";
        let resolver = InMemorySourceResolver::new()
            .try_with_source(
                file,
                mech_runtime::ResolvedSource::new(
                    file,
                    "memory://program.mecb",
                    mech_core::MechSourceCode::ByteCode(bytes),
                )
                .with_kind(mech_runtime::SourceKind::MechBytecode),
            )
            .unwrap();
        let mut rt = builder().source_resolver(resolver).build().unwrap();
        rt.set_graph_optimizations(opt);
        let options = ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]);
        ex.with(|| {
            for enabled in [false, true] {
                let error = rt
                    .load_root_program_with_ieee_intermediates(
                        SourceRequest::new(file),
                        options,
                        enabled,
                        Retained,
                    )
                    .err()
                    .expect("bytecode has no source policy override");
                assert!(
                    error.kind_message().contains("fixed in bytecode"),
                    "{error:?}"
                );
                assert!(rt.program_output_value().unwrap().is_none());
            }
            rt.load_root_program(SourceRequest::new(file), options, Retained)
                .unwrap();
            assert_sample(&rt, 0.0);
            let mut inline = builder().build().unwrap();
            inline.set_graph_optimizations(opt);
            let error = inline
                .load_source_program(&source, Retained)
                .err()
                .expect("checked default");
            assert!(error.kind_message().contains("Arithmetic"), "{error:?}");
            inline
                .load_source_program_with_ieee_intermediates(&source, true, Retained)
                .unwrap();
            assert_sample(&inline, 0.0);
        });
    });
}

#[test]
fn rooted_build_and_load_apply_the_program_mode_to_imported_calls() {
    use mech_runtime::SourceResolver;
    cpu(|ex, opt| {
        // A quantity declaration selects the checked type environment.
        for prefix in ["", "length<m> := 1\n"] {
            let resolver = InMemorySourceResolver::new()
                .with_string(
                    "main.mec",
                    format!("+> activation/{{logistic}}\n{prefix}{OVERFLOW}"),
                )
                .with_string("activation", format!("{LOGISTIC}\n<+ logistic"));
            let host = || builder().source_resolver(resolver.clone());
            let request = || SourceRequest::new("main.mec");
            let options = ModuleBuildOptions::new("test", "v0.4", "native", &[], &[]);
            let mut compiler = host()
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt)
                .with_ieee_intermediates(true);
            let product = compiler
                .compile_canonical_roots_retained(&[request()], options)
                .unwrap();
            let sources = product.sources();
            assert_eq!(sources.roots().len(), 1);
            assert_eq!(sources.dependencies().len(), 1);
            assert!(sources.roots()[0].document().ieee_intermediates());
            assert!(sources.dependencies()[0].document().ieee_intermediates());
            // A retained root can choose the same mode without an explicit
            // workspace override. The resolver's original copy stays checked.
            let root = resolver.resolve(&request()).unwrap().unwrap();
            assert!(!root.source_document().unwrap().ieee_intermediates());
            let inherited = host()
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt)
                .compile_canonical_resolved_root_with_options(
                    root.with_source_document(sources.roots()[0].document().clone())
                        .unwrap(),
                    options,
                )
                .unwrap();
            assert_eq!(inherited.bytecode(), product.product().bytecode());
            ex.with(|| {
                let mut rt = host().build().unwrap();
                rt.set_graph_optimizations(opt);
                let error = rt
                    .load_root_program(request(), options, Retained)
                    .err()
                    .expect("rooted default");
                assert!(error.kind_message().contains("Arithmetic"), "{error:?}");
                let loaded = rt
                    .load_root_program_with_ieee_intermediates(request(), options, true, Retained)
                    .unwrap();
                assert_eq!(
                    loaded.info.program_revision,
                    Some(product.product().artifact().revision())
                );
                assert_sample(&rt, 0.0);
            });
        }
    });
}

/// An executor without IEEE kernels must refuse the first binary operation.
/// Both detached products are activated without supplying an arithmetic mode.
pub fn unsupported_ieee_logistic(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = format!("{LOGISTIC}\n\n{OVERFLOW}");
    let product = builder()
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .with_ieee_intermediates(true)
        .compile_source(&source)
        .unwrap();
    for route in [Route::Source, Route::Artifact, Route::Bytecode] {
        let mut rt = builder().build().unwrap();
        rt.set_graph_optimizations(opt);
        ex.reset_stats();
        let _ = ex.take_error();
        let result = ex.with(|| match route {
            Route::Source => {
                rt.load_source_program_with_ieee_intermediates(&source, true, Retained)
            }
            Route::Artifact => rt.load_compiled_program(product.artifact().clone(), Retained),
            Route::Bytecode => rt.load_bytecode_program(product.bytecode(), Retained),
        });
        assert!(
            result.is_err(),
            "{route:?} accepted unsupported IEEE operations"
        );
        let reason = ex
            .take_error()
            .expect("missing unsupported executor diagnostic");
        assert!(
            reason.contains("does not support IEEE"),
            "{route:?}: {reason}"
        );
        let stats = ex.stats();
        assert_eq!(stats.dispatched_kernels, 0);
        assert_eq!(stats.dispatched_lanes, 0);
        assert_eq!(stats.host_lanes, 0);
        assert_eq!(stats.device_readbacks, 0);
        assert!(rt.program_output_value().unwrap().is_none());
    }
}

#[test]
fn unsupported_executor_never_substitutes_checked_arithmetic() {
    use mech_engine::draft16::{FloatOp, FloatOutput, FloatSlice, NumericBackend};
    struct CheckedOnly;
    impl NumericBackend for CheckedOnly {
        fn name(&self) -> &'static str {
            "checked-only"
        }
        fn execute(
            &self,
            _: FloatOp,
            _: FloatSlice<'_>,
            _: FloatSlice<'_>,
            _: bool,
        ) -> Result<Option<FloatOutput>, String> {
            panic!("unexpected checked dispatch")
        }
    }
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let ex = GraphNumericBackend::new(Some(Box::new(CheckedOnly)), opt.lanes, opt.lanes);
        unsupported_ieee_logistic(&ex, opt);
    }
}

fn on_document(
    ex: &GraphNumericBackend,
    opt: Optimizations,
    source: &str,
    ieee: bool,
    check: impl Fn(&mut mech_runtime::MechRuntime),
) {
    let doc = document(source).with_ieee_intermediates(ieee);
    on_resolved_input(
        ex,
        opt,
        source,
        Default::default(),
        builder,
        None,
        Some(&doc),
        check,
    );
}

fn rejects_tick(rt: &mut mech_runtime::MechRuntime, source: &str) {
    let before = output(rt);
    for _ in 0..2 {
        let error = rt
            .step_active_program()
            .err()
            .unwrap_or_else(|| panic!("published {source}"));
        assert!(
            error.kind_message().contains("Arithmetic"),
            "{source}: {error:?}"
        );
        assert_eq!(output(rt), before, "{source}");
    }
}

const RECIPROCALS: [(&str, &str, f64); 4] = [
    ("0.0", "1.0 / x", 0.0),
    ("-0.0", "1.0 / x", -0.0),
    ("1.0e308", "x * 2.0", 0.0),
    ("-1.0e308", "x * 2.0", -0.0),
];

#[test]
fn ieee_constant_intermediates_survive_folding_and_wire_encoding() {
    cpu(ieee_constants);
}

fn ieee_constants(ex: &GraphNumericBackend, opt: Optimizations) {
    for (value, inner, expected) in RECIPROCALS {
        let constant = format!("1.0 / ({})", inner.replace('x', value));
        on_document(ex, opt, &constant, true, |rt| assert_sample(rt, expected));
    }
}

#[test]
fn ieee_quantity_reciprocals_agree_for_literals_and_live_values() {
    cpu(ieee_quantities);
}

fn ieee_quantities(ex: &GraphNumericBackend, opt: Optimizations) {
    for (zero, expected) in [("0.0", 0.0), ("-0.0", -0.0)] {
        let base = format!("a<m_f64> := 1\n~z<f64> := 1.0\n~> tick {{ z = {zero} }}");
        let live = format!("{base}\na / (a / z)");
        on_document(ex, opt, &live, false, |rt| rejects_tick(rt, &live));
        on_document(ex, opt, &live, true, |rt| {
            assert_sample(rt, 1.0);
            rt.step_active_program().unwrap();
            assert_sample(rt, expected);
        });
        let published = format!("{base}\na / z");
        on_document(ex, opt, &published, true, |rt| rejects_tick(rt, &published));
        let literal = format!("a<m_f64> := 1\na / (a / {zero})");
        on_document(ex, opt, &literal, true, |rt| assert_sample(rt, expected));
    }
    for (source, expected) in [
        ("a<cm_f64> := 1.0\na / (a / -0.0)", -0.0),
        ("a<m_f64> := 1.0e308\na / (a * 2.0)", 0.0),
    ] {
        on_document(ex, opt, source, true, |rt| assert_sample(rt, expected));
    }
}

#[test]
fn ieee_arithmetic_preserves_the_sign_of_live_reciprocals() {
    cpu(ieee_reciprocals);
}

fn ieee_reciprocals(ex: &GraphNumericBackend, opt: Optimizations) {
    for (value, inner, expected) in RECIPROCALS {
        let live = format!("~x<f64> := 1.0\n~> tick {{ x = {value} }}\n1.0 / ({inner})");
        on_document(ex, opt, &live, true, |rt| {
            rt.step_active_program().unwrap();
            assert_sample(rt, expected);
        });
        on_document(ex, opt, &live, false, |rt| rejects_tick(rt, &live));
    }
}

#[test]
fn interpreter_preserves_ieee_arithmetic_and_publication_checks() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        ieee_arithmetic(&GraphNumericBackend::new(None, opt.lanes, opt.lanes), opt);
    }
}

pub fn ieee_arithmetic(ex: &GraphNumericBackend, opt: Optimizations) {
    ieee_reciprocals(ex, opt);
    ieee_quantities(ex, opt);
    ieee_matrix(ex, opt);
    ieee_boundaries(ex, opt);
    ieee_constants(ex, opt);
    ieee_hidden_layer(ex, opt);
}

#[test]
fn ieee_matrix_arithmetic_checks_every_published_lane() {
    cpu(ieee_matrix);
}

fn ieee_matrix(ex: &GraphNumericBackend, opt: Optimizations) {
    let matrix = "~x<[f64]:1,2> := [1.0 2.0]\n~> tick { x[2] = -0.0 }";
    let reciprocal = format!("{matrix}\n1.0 / (1.0 / x)");
    on_document(ex, opt, &reciprocal, true, |rt| {
        rt.step_active_program().unwrap();
        assert_eq!(
            output(rt),
            Data::Matrix([1.0, -0.0].map(|v| Data::F64(F64Bits::from_f64(v))).into())
        );
    });
    // A scalar body lifted over the same matrix uses one publication
    // boundary per yield, including when written as a pattern arm.
    for body in [":= 1.0 / (1.0 / n).", "\n  | n => 1.0 / (1.0 / n)."] {
        let lifted = format!("restore(n<f64>) => <f64> {body}\n{matrix}\nrestore(x)");
        on_document(ex, opt, &lifted, true, |rt| {
            assert_row(rt, &[1.0, 2.0]);
            rt.step_active_program().unwrap();
            assert_row(rt, &[1.0, -0.0]);
        });
        on_document(ex, opt, &lifted, false, |rt| rejects_tick(rt, &lifted));
        let nonfinite = lifted.replace("1.0 / (1.0 / n)", "1.0 / n");
        on_document(ex, opt, &nonfinite, true, |rt| rejects_tick(rt, &nonfinite));
    }
    let boundary = format!("{matrix}\n1.0 / x");
    for ieee in [false, true] {
        on_document(ex, opt, &boundary, ieee, |rt| rejects_tick(rt, &boundary));
    }
}

#[test]
fn ieee_nonfinite_results_and_checked_conversions_abort() {
    cpu(ieee_boundaries);
}

fn ieee_boundaries(ex: &GraphNumericBackend, opt: Optimizations) {
    for ieee in [false, true] {
        for (value, expression) in [
            ("1.0e308", "x * 2.0"),
            ("0.0", "1.0 / x"),
            ("0.0", "1.0 / (x / x)"),
            ("0.0", "narrow<f32> := 1.0 / x\n1.0 / narrow"),
            ("1.0e40", "narrow<f32> := x\n1.0 / narrow"),
        ] {
            let source = format!("~x<f64> := 1.0\n~> tick {{ x = {value} }}\n{expression}");
            on_document(ex, opt, &source, ieee, |rt| rejects_tick(rt, &source));
        }
    }
}

#[test]
fn ieee_shared_output_keeps_the_finite_guard_on_the_producer() {
    cpu(|ex, opt| {
        let source = "~x<f64> := 2.0\n~> tick { x = 0.0 }\ny := 1.0 / x\n1.0 / y";
        let doc = document(source).with_ieee_intermediates(true);
        let product = builder()
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_interactive_document(&doc)
            .unwrap();
        for route in [Route::Source, Route::Artifact, Route::Bytecode] {
            let mut rt = builder().build().unwrap();
            rt.set_graph_optimizations(opt);
            ex.with(|| {
                match route {
                    Route::Source => rt.load_interactive_document_program(&doc, Retained),
                    Route::Artifact => {
                        rt.load_compiled_program(product.artifact().clone(), Retained)
                    }
                    Route::Bytecode => rt.load_bytecode_program(product.bytecode(), Retained),
                }
                .unwrap();
                let y = rt.root_symbol_value("y").unwrap();
                assert_sample(&rt, 2.0);
                rejects_tick(&mut rt, source);
                assert_eq!(rt.root_symbol_value("y").unwrap(), y);
            });
        }
    });
}

#[test]
fn ieee_comprehension_in_a_hidden_layer_preserves_each_activation() {
    cpu(ieee_hidden_layer);
}

fn ieee_hidden_layer(ex: &GraphNumericBackend, opt: Optimizations) {
    // MachSuite Backprop's first layer, reduced to three neurons. Keep the
    // matrix product, bias, indexed call inside the comprehension and transpose.
    const HIDDEN: &str = r#"hidden(w1<[f64]:3,2>, example<[f64]:2,1>, b1<[f64]:3,1>) => (a1<[f64]:3,1>) :=
  z1 := (w1 ** example) + b1
  a1 := [logistic(z1[i]) | i <- 1u64..=3u64]'.

~example<[f64]:2,1> := [0.0; 0.0]
~> tick { example[1] = -1010.583223419007 }
w1<[f64]:3,2> := [1 0; 0 1; 0 0]
b1<[f64]:3,1> := [0; 0; 1010.583223419007]
hidden(w1, example, b1)"#;
    let source = format!("{LOGISTIC}\n\n{HIDDEN}");
    let column = |first| {
        Data::Matrix(
            [first, 0.5, 1.0]
                .map(|v| Data::F64(F64Bits::from_f64(v)))
                .into(),
        )
    };
    on_document(ex, opt, &source, false, |rt| {
        assert_eq!(output(rt), column(0.5));
        rejects_tick(rt, &source);
    });
    on_document(ex, opt, &source, true, |rt| {
        assert_eq!(output(rt), column(0.5));
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), column(0.0));
    });
}
