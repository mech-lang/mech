//! Benchmark a hosted source program with a fresh Cranelift JIT.
//! The launch config supplies resource grants and execution limits. Compilation
//! uses the benchmark compiler allowance.
//! The hosted executable uses the same allocator as the native Mech compiler.
#[cfg(all(feature = "compiler", not(target_arch = "wasm32")))]
#[path = "../src/compiler_allocator.rs"]
mod compiler_allocator;

use mech_core::{MResult, ManagedMemoryBudget, MechError, MechSourceCode, TargetMemoryProfile};
use mech_gpu::native_artifact::launch::hosted_cli_factory;
use mech_gpu::native_artifact::{
    HostedTextJit, JitProgramArtifact, NativeJitStrategy, NativeProgramExecutionLimits,
    NativeProgramLimitMode,
};
use mech_runtime::{
    CanonicalNativeResourceCompletion, CanonicalNativeResourceLimits, ConfigProfileOptions,
    ConfigValue, FileSourceResolver, HostInstanceConfig, InMemorySourceResolver,
    ModuleBuildOptions, ResolvedSource, ResourceBudgetExceededError, RuntimeBuilder, RuntimeConfig,
    RuntimeLimits, SourceDocument, SourceKind, SourceRequest, SourceResolver,
    parse_config_document,
};
use mech_syntax::document::{ParseConfig, Revision};
use std::{env, fs, time::Instant};

fn execution_limits(config: &RuntimeLimits) -> Result<NativeProgramExecutionLimits, String> {
    let mut limits = NativeProgramLimitMode::NoLimits.execution();
    let defaults = TargetMemoryProfile::current_resident_cpu()
        .map_err(|error| format!("{error:?}"))?
        .limits;
    // The native executor charges cumulative native work against this ceiling.
    limits.execution.max_work = config.max_steps_per_turn.unwrap_or(u64::MAX);
    limits.library.max_output_elements =
        config.max_output_elements.or(defaults.max_output_elements);
    limits.library.max_output_bytes = config.max_output_bytes.or(defaults.max_output_bytes);
    limits.library.max_temporary_bytes =
        config.max_temporary_bytes.or(defaults.max_temporary_bytes);
    limits.library.max_cloned_bytes = config.max_cloned_bytes.or(defaults.max_cloned_bytes);
    limits.library.max_retained_nodes = config.max_retained_nodes.or(defaults.max_retained_nodes);
    limits.library.max_compute_work = config.max_compute_work.or(defaults.max_compute_work);
    limits.library.max_comparison_work =
        config.max_comparison_work.or(defaults.max_comparison_work);
    Ok(limits)
}

#[derive(Debug)]
struct HostedSources {
    root: InMemorySourceResolver,
    bundled: FileSourceResolver,
}

impl SourceResolver for HostedSources {
    fn resolve(&self, request: &SourceRequest) -> MResult<Option<ResolvedSource>> {
        // Use the ordinary bundled-module cache but keep this runner's
        // source resolver restricted to the root and bundled modules.
        if request.is_import()
            && mech_stdlib::SOURCE_MODULES
                .iter()
                .any(|(name, _)| *name == request.specifier)
        {
            self.bundled.resolve(request)
        } else {
            self.root.resolve(request)
        }
    }
}

fn execute() -> Result<(), String> {
    let mut args = env::args_os().skip(1).peekable();
    let timings = args.next_if(|arg| arg == "--timings").is_some();
    let generic = args.next_if(|arg| arg == "--generic").is_some();
    let strategy = if args.next_if(|arg| arg == "--throughput").is_some() {
        NativeJitStrategy::Throughput
    } else {
        NativeJitStrategy::LowLatency
    };
    let mut start = Instant::now();
    let mut phase = |name: &str| {
        if timings {
            let now = Instant::now();
            eprintln!("{name}\t{:.3} ms", (now - start).as_secs_f64() * 1000.0);
            start = Instant::now();
        }
    };
    let [source, config]: [_; 2] = args.collect::<Vec<_>>().try_into().map_err(
        |_| "usage: hosted_jit [--timings] [--generic] [--throughput] SOURCE.mec RUN.mcfg",
    )?;
    let source = fs::read_to_string(source).map_err(|e| e.to_string())?;
    let config = fs::read_to_string(config).map_err(|e| e.to_string())?;
    phase("Read source and launch config");
    // Source admission, configuration parsing, and catalog construction use
    // independent inputs. Check the configuration before reporting source errors.
    let prepare_config = || {
        let document = parse_config_document("run.mcfg", &config, ConfigProfileOptions::default())
            .map_err(|e| format!("{e:?}"))?;
        let settings = RuntimeConfig::default()
            .apply_patch(&document.runtime)
            .map_err(|e| format!("{e:?}"))?;
        let grants = document.run.unwrap_or_default().grants;
        Ok::<_, String>((settings, grants, document.compiler))
    };
    let mut resolver = InMemorySourceResolver::new();
    let (settings, grants, compiler_defaults, catalog) = std::thread::scope(|scope| {
        let preparing_config = std::thread::Builder::new().spawn_scoped(scope, prepare_config);
        let preparing_catalog =
            std::thread::Builder::new().spawn_scoped(scope, mech_stdlib::execution_source_catalog);
        // This command owns a standalone document. Admit its nominal kinds
        // under that document's identity before indexing the source.
        let source = ResolvedSource::new(
            "program.mec",
            "memory:program.mec",
            MechSourceCode::String(source),
        )
        .with_kind(SourceKind::Mech)
        .with_nominal_origin(SourceDocument::new_standalone_origin())
        .retain_source_document(Revision(0), ParseConfig::default())
        .and_then(ResolvedSource::admit_canonical_document)
        .and_then(|source| resolver.insert_source("program.mec", source));
        let (settings, grants, compiler_defaults) = match preparing_config {
            Ok(preparing) => preparing
                .join()
                .unwrap_or_else(|payload| std::panic::resume_unwind(payload)),
            Err(_) => prepare_config(),
        }?;
        source.map_err(|e| format!("{e:?}"))?;
        let catalog = match preparing_catalog {
            Ok(preparing) => preparing
                .join()
                .unwrap_or_else(|payload| std::panic::resume_unwind(payload)),
            Err(_) => mech_stdlib::execution_source_catalog(),
        };
        Ok::<_, String>((settings, grants, compiler_defaults, catalog))
    })?;
    phase("Admit source and prepare runtime configuration");
    let limits = CanonicalNativeResourceLimits {
        max_ports: usize::MAX,
        max_input_text_bytes: u64::MAX - 1,
        max_output_text_bytes: u64::MAX,
    };
    let builder = || -> MResult<RuntimeBuilder> {
        let mut builder = RuntimeBuilder::new()
            .config(settings.clone())
            .function_catalog(catalog.clone())
            .host_factory(hosted_cli_factory(limits.max_input_text_bytes, Vec::new())?)?
            .host_instance(HostInstanceConfig {
                name: "cli".into(),
                provider: "cli".into(),
                settings: ConfigValue::Map(Default::default()),
            });
        for grant in &grants {
            builder = builder.run_resource_grant(grant.clone());
        }
        Ok(builder)
    };
    let mut compiler = builder()
        .and_then(|builder| {
            builder
                .source_resolver(HostedSources {
                    root: resolver,
                    bundled: FileSourceResolver::empty()
                        .with_bundled_modules(mech_stdlib::SOURCE_MODULES),
                })
                .build_compiler()
        })
        .map_err(|e| format!("{e:?}"))?;
    if let Some(enabled) = compiler_defaults.ieee_intermediates {
        compiler = compiler.with_ieee_intermediates(enabled);
    }
    phase("Create compiler");
    // Use the same application-root selection as native builds. Only
    // explicitly exported values and declared effects leave the program.
    let compiled = compiler
        .compile_canonical_roots_artifact(
            &[SourceRequest::new("program.mec")],
            ModuleBuildOptions::new(env!("CARGO_PKG_VERSION"), "v0.3", "native", &[], &[]),
        )
        .map_err(|e| format!("{e:?}"))?;
    let artifact = compiled.artifact();
    phase("Compile Mech source");
    let mode = NativeProgramLimitMode::NoLimits;
    if !generic && HostedTextJit::supports_limits(&settings.limits) {
        if let Some(jit) = HostedTextJit::compile_if_supported(artifact, &catalog, strategy)
            .map_err(|e| e.to_string())?
        {
            phase("Lower and compile shared Cranelift text JIT");
            let mut runtime = builder()
                .and_then(RuntimeBuilder::build)
                .map_err(|e| format!("{e:?}"))?;
            phase("Create hosted runtime");
            jit.run(&mut runtime, artifact, limits)
                .map_err(|e| e.to_string())?;
            phase("Read stdin, execute and publish");
            return Ok(());
        }
    }
    let jit =
        JitProgramArtifact::compile_with_strategy(artifact, &catalog, mode.compilation(), strategy)
            .map_err(|e| e.to_string())?;
    let plan = jit.descriptor().plan();
    phase("Lower and compile Cranelift JIT");
    if !plan.inputs().is_empty() {
        return Err("hosted benchmark requires a source with no unbound inputs".into());
    }
    let mut outputs = vec![None; plan.transport_output_count()];
    let execution = execution_limits(&settings.limits)?;
    let memory = ManagedMemoryBudget::new(settings.limits.max_memory_bytes.unwrap_or(u64::MAX));
    let mut runtime = builder()
        .and_then(RuntimeBuilder::build)
        .map_err(|e| format!("{e:?}"))?;
    phase("Create hosted runtime");
    let timed_turn = settings
        .limits
        .max_turn_duration_ms
        .filter(|&limit| limit != u64::MAX)
        .map(|limit| (Instant::now(), limit));
    runtime
        .with_canonical_native_resources_phased_text(
            artifact,
            limits,
            |admission| {
                jit.prepare_hosted(admission, execution, &memory)
                    .and_then(|session| {
                        session.with_text_capture(limits.max_input_text_bytes, 64 * 1024)
                    })
                    .map_err(|error| MechError::new(error, None))
            },
            |session, chunk| {
                session
                    .capture_chunk(chunk)
                    .map_err(|error| MechError::new(error, None))
            },
            |session, turn| {
                session
                    .resume_hosted_into(turn, &[], &mut outputs)
                    .map_err(|error| MechError::new(error, None))?;
                if let Some((started, limit)) = timed_turn {
                    let elapsed = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
                    if elapsed > limit {
                        return Err(MechError::new(
                            ResourceBudgetExceededError {
                                resource: "turn_duration_ms",
                                used: 0,
                                requested: elapsed,
                                max: Some(limit),
                            },
                            None,
                        ));
                    }
                }
                let effects = outputs[plan.outputs().len()..]
                    .iter_mut()
                    .map(|value| value.take().expect("checked native result"))
                    .collect();
                Ok(CanonicalNativeResourceCompletion {
                    result: (),
                    effects,
                })
            },
        )
        .map_err(|e| e.to_string())?;
    phase("Read stdin, execute and publish");
    Ok(())
}
fn main() -> std::process::ExitCode {
    match execute() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_core::{
        FunctionCatalog, ReactiveInstanceId, ResidentKernelError, ValueData, ValueDataDraft,
        ValueDraft, snapshot::SnapshotValidationContext,
    };
    use mech_engine::{
        ProgramArtifact,
        resident::{
            ActivationFacts, CapturedValueInput, ReactiveInstance, ResidentActivationOptions,
            ResidentExecutionError, ResidentExternalAdmission, activate_with_options,
        },
    };

    const STRATEGIES: [NativeJitStrategy; 2] =
        [NativeJitStrategy::LowLatency, NativeJitStrategy::Throughput];

    struct TextChecks<'a> {
        artifact: &'a ProgramArtifact,
        resident: ReactiveInstance,
        jits: [HostedTextJit; 2],
    }

    impl<'a> TextChecks<'a> {
        fn new(artifact: &'a ProgramArtifact, catalog: &FunctionCatalog) -> Self {
            let resident = activate_with_options(
                ReactiveInstanceId::new(1, 0),
                artifact,
                catalog,
                &ActivationFacts::default(),
                ResidentActivationOptions {
                    external: ResidentExternalAdmission::StructuralOnly,
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(resident.plan.inputs.len(), 1);
            let jits = STRATEGIES.map(|strategy| {
                HostedTextJit::compile_if_supported(artifact, catalog, strategy)
                    .unwrap()
                    .expect("expected a hosted text entry")
            });
            Self {
                artifact,
                resident,
                jits,
            }
        }

        fn check(&mut self, text: &str, expected: Option<&str>) {
            // Inspect the independent resident plan's prepared turn without
            // publishing its CLI effects or sharing the native lowering.
            let input = &self.resident.plan.inputs[0];
            let value = ValueDraft {
                schema: input.schema,
                shape_values: Box::new([]),
                data: ValueDataDraft::String(text.to_owned()),
            }
            .finalize(&SnapshotValidationContext::new(self.artifact.schemas()))
            .unwrap();
            let captured = CapturedValueInput {
                slot: input.slot,
                value: &value,
            };
            let actual = match self.resident.prepare_initial_turn_values(&[captured]) {
                Ok(turn) => {
                    let string = |value: mech_core::Value| match value.data() {
                        ValueData::String(text) => text.to_string(),
                        other => panic!("expected text, got {other:?}"),
                    };
                    let result = if self.artifact.requirements().is_empty() {
                        string(turn.copied_output(0).unwrap())
                    } else {
                        turn.effect_intents()
                            .map(|intent| {
                                string(turn.materialize_effect_payload(intent.ordinal).unwrap())
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                    };
                    turn.abort();
                    Some(result)
                }
                Err(ResidentExecutionError::Kernel {
                    error: ResidentKernelError::Arithmetic,
                    ..
                }) => None,
                Err(error) => panic!("resident input {text:?} failed: {error:?}"),
            };
            assert_eq!(actual.as_deref(), expected, "resident input {text:?}");
            for (strategy, jit) in STRATEGIES.into_iter().zip(&self.jits) {
                let result = jit.evaluate(text);
                assert_eq!(
                    result.as_deref().ok(),
                    expected,
                    "{strategy:?} input {text:?}: {result:?}"
                );
            }
        }
    }

    #[test]
    fn hosted_text_entry_rejects_a_non_string_output() {
        let catalog = mech_stdlib::execution_source_catalog();
        let compiled = RuntimeBuilder::new()
            .function_catalog(catalog.clone())
            .build_compiler()
            .unwrap()
            .compile_source_artifact("source := input<string>\nsource_length\n")
            .unwrap();
        for strategy in STRATEGIES {
            assert!(
                HostedTextJit::compile_if_supported(compiled.artifact(), &catalog, strategy)
                    .unwrap()
                    .is_none()
            );
        }
    }

    #[test]
    fn shared_text_control_checks_reversed_graphemes() {
        let catalog = mech_stdlib::execution_source_catalog();
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(catalog.clone())
            .build_compiler()
            .unwrap();
        let compiled = compiler
            .compile_source_artifact(concat!(
                "+> text/*\n",
                "  source := input<string>\n",
                "  count := source_length\n",
                "  result := (count > 1)?\n",
                "    | true => source[count<i64>..-1i64..=1i64]\n",
                "    | * => source.\n",
                "  result\n",
            ))
            .unwrap();
        let artifact = compiled.artifact();
        let mut checks = TextChecks::new(artifact, &catalog);
        for (input, expected) in [
            ("", ""),
            ("a", "a"),
            ("abcd", "dcba"),
            ("a🧑‍🚀é", "é🧑‍🚀a"),
            ("a\r\nb", "b\r\na"),
        ] {
            checks.check(input, Some(expected));
        }
    }

    #[test]
    fn shared_text_control_reuses_only_a_dominating_grapheme_count() {
        let catalog = mech_stdlib::execution_source_catalog();
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(catalog.clone())
            .build_compiler()
            .unwrap();
        for (root_query, conditional) in [
            ("source_length", false),
            (
                r#"(source == "x")? | true => source_length | * => 0u64."#,
                true,
            ),
        ] {
            let program = format!(
                "source := input<string>\n\
                 checked := {root_query}\n\
                 count := [1 | i <- 1..=4u64, source_length >= i]_length\n\
                 sum := checked + count\n\
                 result := sum<string>\n\
                 result\n"
            );
            let compiled = compiler.compile_source_artifact(&program).unwrap();
            let artifact = compiled.artifact();
            let mut checks = TextChecks::new(artifact, &catalog);
            for (text, graphemes) in [
                ("", 0u64),
                ("x", 1),
                ("abc", 3),
                ("a\r\nb", 3),
                ("a🧑‍🚀é", 3),
                ("abcdef", 6),
            ] {
                let checked = if conditional && text != "x" {
                    0
                } else {
                    graphemes
                };
                let expected = (checked + graphemes.min(4)).to_string();
                checks.check(text, Some(&expected));
            }
        }
    }

    #[test]
    fn shared_text_control_checks_signed_arithmetic() {
        let catalog = mech_stdlib::execution_source_catalog();
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(catalog.clone())
            .build_compiler()
            .unwrap();
        let compiled = compiler
            .compile_source_artifact(
                r#"+> text/*
source := input<string>
fields := split(source)
left<i64?> := fields[1]
right<i64?> := fields[2]
a := left? | value<i64> => value | _ => 0i64.
b := right? | value<i64> => value | _ => 0i64.
total := a * b + a / b - a % b
result := total<string>
result
"#,
            )
            .unwrap();
        let artifact = compiled.artifact();
        let mut checks = TextChecks::new(artifact, &catalog);
        checks.check("-7 3", Some("-22"));
        for input in ["7 0", "-9223372036854775808 -1", "9223372036854775807 2"] {
            checks.check(input, None);
        }
    }

    #[test]
    fn shared_text_control_joins_lines_with_string_span_separators() {
        let catalog = mech_stdlib::execution_source_catalog();
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(catalog.clone())
            .build_compiler()
            .unwrap();
        for (separator, expected) in [("", "éxy"), (";", "éx;y")] {
            let program = format!(
                "+> text/*\nsource := input<string>\njoined := join(lines(source), {separator:?})\njoined\n"
            );
            let compiled = compiler.compile_source_artifact(&program).unwrap();
            let artifact = compiled.artifact();
            TextChecks::new(artifact, &catalog).check("éx\r\ny\n", Some(expected));
        }
    }

    #[test]
    fn shared_text_control_indexes_byte_backed_word_rows() {
        let catalog = mech_stdlib::execution_source_catalog();
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(catalog.clone())
            .build_compiler()
            .unwrap();
        let compiled = compiler
            .compile_source_artifact(concat!(
                "+> text/*\n",
                "source := input<string>\n",
                "palette := {\"r\": 0u64, \"o\": 1u64, \"v\": 5u64}\n",
                "colors := [palette{color} | color <- source]\n",
                "sum := colors[1] + colors[-1]\n",
                "answer := sum<string>\n",
                "answer\n",
            ))
            .unwrap();
        let artifact = compiled.artifact();
        let mut checks = TextChecks::new(artifact, &catalog);
        for (program, expected) in [("orv", "6"), ("ror", "0"), ("v", "10")] {
            checks.check(program, Some(expected));
        }
    }

    #[test]
    fn shared_text_host_checks_ordinary_outputs_before_publishing_stdout() {
        let catalog = mech_stdlib::execution_source_catalog();
        let mut resolver = InMemorySourceResolver::new();
        resolver
            .insert_canonical_string(
                "program.mec",
                concat!(
                    "+> text/*\n",
                    "+> @input := cli/stdin\n",
                    "+> @output := cli/stdout\n",
                    "  source := @input/text\n",
                    "  count := byte-length(source)\n",
                    "  remaining := count - 1u64\n",
                    "  @output/line <- source\n",
                    "  @output/line <- count<string>\n",
                    "  remaining\n",
                ),
            )
            .unwrap();
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(catalog.clone())
            .host_factory(hosted_cli_factory(u64::MAX - 1, Vec::new()).unwrap())
            .unwrap()
            .host_instance(HostInstanceConfig {
                name: "cli".into(),
                provider: "cli".into(),
                settings: ConfigValue::Map(Default::default()),
            })
            .source_resolver(resolver)
            .build_compiler()
            .unwrap();
        let compiled = compiler
            .compile_canonical_roots_artifact(
                &[SourceRequest::new("program.mec")],
                ModuleBuildOptions::new(env!("CARGO_PKG_VERSION"), "v0.3", "native", &[], &[]),
            )
            .unwrap();
        let artifact = compiled.artifact();
        assert_eq!(artifact.outputs().len(), 1);
        assert_eq!(artifact.requirements().len(), 2);

        let mut checks = TextChecks::new(artifact, &catalog);
        checks.check("abc", Some("abc\n3"));
        checks.check("", None);
    }

    #[test]
    fn hosted_word_reduction_measures_joined_graphemes() {
        let catalog = mech_stdlib::execution_source_catalog();
        let mut resolver = InMemorySourceResolver::new();
        resolver
            .insert_canonical_string(
                "program.mec",
                concat!(
                    "+> text/*\n",
                    "+> @input := cli/stdin\n",
                    "+> @output := cli/stdout\n",
                    "  order := \"oygbvr\"\n",
                    "  cycle := order_length\n",
                    "  program := join(lines(@input/text), \"\")\n",
                    "  used<{string}> := [color | color <- program]\n",
                    "  present := [i | i <- 1..=cycle, (i == cycle) ∨ (order[i] ∈ used)]\n",
                    "  distance := cycle * program_length - (cycle - present[1])\n",
                    "  @output/line <- distance<string>\n",
                ),
            )
            .unwrap();
        let compiled = RuntimeBuilder::new()
            .function_catalog(catalog.clone())
            .host_factory(hosted_cli_factory(u64::MAX - 1, Vec::new()).unwrap())
            .unwrap()
            .host_instance(HostInstanceConfig {
                name: "cli".into(),
                provider: "cli".into(),
                settings: ConfigValue::Map(Default::default()),
            })
            .source_resolver(resolver)
            .build_compiler()
            .unwrap()
            .compile_canonical_roots_artifact(
                &[SourceRequest::new("program.mec")],
                ModuleBuildOptions::new(env!("CARGO_PKG_VERSION"), "v0.3", "native", &[], &[]),
            )
            .unwrap();
        let artifact = compiled.artifact();
        let mut checks = TextChecks::new(artifact, &catalog);
        for (input, expected) in [
            ("", "0"),
            ("vrvbvg\n", "33"),
            ("vr\r\nvb\nvg", "33"),
            ("o\n\u{301}y", "8"),
            ("🧑‍🚀\r\ny", "8"),
        ] {
            checks.check(input, Some(expected));
        }
    }

    #[test]
    fn shared_text_host_parses_unsigned_rows_in_both_modes() {
        let catalog = mech_stdlib::execution_source_catalog();
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(catalog.clone())
            .build_compiler()
            .unwrap();
        let compiled = compiler
            .compile_source_artifact(concat!(
                "+> text/*\n",
                "  source := input<string>\n",
                "  parsed := [x | x<u64> <- lines(source)]\n",
                "  count := parsed_length\n",
                "  result := (count == 2)? | true => \"two\" | * => \"other\".\n",
                "  result\n",
            ))
            .unwrap();
        let artifact = compiled.artifact();
        TextChecks::new(artifact, &catalog).check("7\nbad\n18", Some("two"));
    }

    #[test]
    fn shared_text_control_checks_dynamic_unsigned_division() {
        let catalog = mech_stdlib::execution_source_catalog();
        let mut compiler = RuntimeBuilder::new()
            .function_catalog(catalog.clone())
            .build_compiler()
            .unwrap();
        let compiled = compiler
            .compile_source_artifact(concat!(
                "source := input<string>\n",
                "divisor := source_length\n",
                "quotient := 63u64 / divisor\n",
                "remainder := 63u64 % divisor\n",
                "total := 100u64 * quotient + remainder\n",
                "result := total<string>\n",
                "result\n",
            ))
            .unwrap();
        let artifact = compiled.artifact();
        let mut checks = TextChecks::new(artifact, &catalog);
        for (input, expected) in [("a", "6300"), ("abcde", "1203"), ("aé", "3101")] {
            checks.check(input, Some(expected));
        }
        checks.check("", None);
    }

    #[test]
    fn native_fallback_uses_the_run_configuration() {
        let config = RuntimeLimits {
            max_steps_per_turn: Some(20_000),
            max_output_elements: Some(11),
            max_output_bytes: Some(12),
            max_temporary_bytes: Some(13),
            max_cloned_bytes: Some(14),
            max_retained_nodes: Some(15),
            max_compute_work: Some(1),
            max_comparison_work: Some(16),
            ..RuntimeLimits::default()
        };
        let limits = execution_limits(&config).unwrap();
        assert_eq!(limits.execution.max_work, 20_000);
        assert_eq!(limits.library.max_output_elements, Some(11));
        assert_eq!(limits.library.max_output_bytes, Some(12));
        assert_eq!(limits.library.max_temporary_bytes, Some(13));
        assert_eq!(limits.library.max_cloned_bytes, Some(14));
        assert_eq!(limits.library.max_retained_nodes, Some(15));
        assert_eq!(limits.library.max_compute_work, Some(1));
        assert_eq!(limits.library.max_comparison_work, Some(16));

        let defaults = execution_limits(&RuntimeLimits::default()).unwrap();
        let resident = TargetMemoryProfile::current_resident_cpu().unwrap().limits;
        assert_eq!(defaults.library.max_compute_work, resident.max_compute_work);

        let unlimited = execution_limits(&RuntimeLimits::trusted()).unwrap();
        assert_eq!(unlimited.execution.max_work, u64::MAX);
        assert_eq!(unlimited.library.max_compute_work, Some(u64::MAX));
    }
}
