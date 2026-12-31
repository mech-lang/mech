//! Physical limits of the public standalone entry, including retained retries.
use super::*;
use crate::native_artifact::{NativeJitStrategy, launch::hosted_cli_factory};
use mech_engine::native_artifact::{NativeIterationAction, lower_native_program_artifact};
use mech_runtime::{ConfigValue, HostInstanceConfig, RuntimeBuilder};

const RECURSIVE: &str = include_str!("../../../../tests/fixtures/native/thin-recursive-scalar.mec");
const ADJACENT: &str = include_str!("../../../../tests/fixtures/native/thin-adjacent-bytes.mec");
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
const INVENTORY: &str = include_str!("../../../../tests/fixtures/native/thin-inventory.mec");

fn each_image(source: &str, mut check: impl FnMut(&ProgramArtifact, &FunctionCatalog)) {
    let catalog = mech_stdlib::source_catalog();
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(catalog.clone())
        .host_factory(hosted_cli_factory(u64::MAX - 1, Vec::new()).unwrap())
        .unwrap()
        .host_instance(HostInstanceConfig {
            name: "cli".into(),
            provider: "cli".into(),
            settings: ConfigValue::Map(Default::default()),
        })
        .build_compiler()
        .unwrap();
    let product = compiler.compile_canonical_source(source).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(product.bytecode()).unwrap();
    assert_eq!(decoded.revision(), product.artifact().revision());
    for (route, image) in [("source", product.artifact()), ("decoded", &decoded)] {
        eprintln!("thin route={route} revision={:?}", image.revision());
        check(image, &catalog);
    }
}

#[test]
fn thin_preflight_distinguishes_source_expansion_and_recursive_blocks() {
    each_image(RECURSIVE, |image, catalog| {
        let plan = lower_native_program_artifact(image, catalog).unwrap();
        let nodes = image.nodes().len() as u64;
        let blocks = plan.blocks().len() as u64;
        let body = plan
            .blocks()
            .iter()
            .find_map(|block| match block.action() {
                NativeIterationAction::RecursiveScalar { function, .. } => Some(function),
                _ => None,
            })
            .unwrap();
        assert!(nodes < blocks);
        for (dimension, required) in [
            ("nodes", nodes),
            ("Iteration blocks", blocks),
            (
                "native control and recursive blocks",
                blocks + body.blocks().len() as u64,
            ),
        ] {
            let limits = NativeCompileLimits {
                max_nodes: required - 1,
                ..Default::default()
            };
            assert_eq!(
                emit_thin_program_object_with_limits(image, catalog, limits).err(),
                Some(NativeCompileError::Limit {
                    dimension,
                    required,
                    limit: required - 1
                })
            );
        }
    });
}

#[test]
fn hosted_text_runs_nested_scalar_calls_and_independent_scan_retry() {
    for (source, cases) in [
        (
            RECURSIVE,
            [
                ("", Some("0")),
                ("abcdefghijklmnop", Some("20")),
                ("abc", Some("3")),
            ],
        ),
        (
            ADJACENT,
            [("bgry", Some("8")), ("!", None), ("b\ngry", Some("8"))],
        ),
    ] {
        each_image(source, |image, catalog| {
            for strategy in [NativeJitStrategy::Throughput, NativeJitStrategy::LowLatency] {
                let compile = || {
                    HostedTextJit::compile_if_supported(image, catalog, strategy)
                        .unwrap()
                        .unwrap()
                };
                #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
                let jit = {
                    let (jit, trace) = super::super::footprint::raw_frames::capture(compile);
                    let usage = trace.admission.unwrap();
                    assert_eq!(trace.emitted.len(), 2);
                    // Both small definitions share a code page. Read the real
                    // separation after placement, including alignment padding.
                    let [first, last] = trace.emitted.as_slice() else {
                        unreachable!()
                    };
                    let start = jit.emitted_address(&first.name);
                    let next = jit.emitted_address(&last.name);
                    let gap = next.checked_sub(start).unwrap() as u64;
                    assert!(gap >= first.len);
                    assert_eq!(next as u64 % last.align, 0);
                    let text = gap + last.len;
                    assert_eq!(usage.code_bytes, text);
                    let expected = if source == RECURSIVE {
                        let plan = lower_native_program_artifact(image, catalog).unwrap();
                        let (child, bound) = recursion(&plan);
                        let [function, entry] = trace.emitted.as_slice() else {
                            unreachable!()
                        };
                        assert_eq!(function.name, child);
                        entry.locals + 16 + bound * (function.locals + 16)
                    } else {
                        assert_eq!(trace.emitted[1].name, "mech_standalone_byte_retry");
                        trace
                            .emitted
                            .iter()
                            .map(|record| record.locals + 16)
                            .max()
                            .unwrap()
                    };
                    eprintln!("hosted strategy={strategy:?} stack={expected} text={text}");
                    assert_eq!(usage.stack_bytes, expected);
                    jit
                };
                #[cfg(not(all(target_arch = "aarch64", target_os = "macos")))]
                let jit = compile();
                for (input, expected) in cases {
                    assert_eq!(jit.evaluate(input).ok().as_deref(), expected);
                }
            }
        });
    }
}

#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
fn recursion(plan: &mech_engine::native_artifact::NativeProgramArtifactPlan) -> (String, u64) {
    plan.blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| match block.action() {
            NativeIterationAction::RecursiveScalar { function, .. } => Some((
                format!("mech_recursive_scalar_{site}"),
                function.recursion_limit() as u64 + 1,
            )),
            _ => None,
        })
        .unwrap()
}

#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
#[test]
fn thin_limits_measure_the_shipped_object_and_fitting_retries() {
    use super::super::footprint::raw_frames;
    for source in [RECURSIVE, ADJACENT, INVENTORY] {
        let mut prior = None;
        each_image(source, |image, catalog| {
            let plan = lower_native_program_artifact(image, catalog).unwrap();
            let compile = |limits| {
                let (result, trace) = raw_frames::capture(|| {
                    emit_thin_program_object_with_limits(image, catalog, limits)
                });
                result.map(|object| {
                    let records = raw_frames::read(&object.object, &trace);
                    let usage = trace.admission.unwrap();
                    let stack = if source == RECURSIVE {
                        let (child, bound) = recursion(&plan);
                        assert_eq!(records.roots.len(), 1);
                        let root = records.roots.first().unwrap();
                        assert_eq!(records.calls.len(), 2);
                        for caller in [root, &child] {
                            assert_eq!(records.calls[caller].len(), 1);
                            assert!(records.calls[caller].contains(&child));
                        }
                        let nested = bound * records.frames[&child];
                        assert!(nested > records.frames[root]);
                        records.frames[root] + nested
                    } else {
                        assert!(records.calls.is_empty());
                        assert_eq!(records.roots.len(), records.frames.len());
                        if let Some(entry) = object.byte_entry {
                            assert_eq!(entry, ThinByteEntry::CanMiss);
                            assert_eq!(records.roots.len(), 2);
                            assert!(records.roots.contains("mech_standalone_byte_retry"));
                        }
                        *records.frames.values().max().unwrap()
                    };
                    eprintln!(
                        "thin stack={stack} text={} emitted={} retained={}",
                        records.text,
                        trace.emitted.len(),
                        records.frames.len()
                    );
                    assert_eq!(usage.stack_bytes, stack);
                    assert_eq!(usage.code_bytes, records.text);
                    assert!(
                        stack <= limits.max_stack_bytes && records.text <= limits.max_code_bytes
                    );
                    (stack, records.text, object.byte_entry, trace.emitted.len())
                })
            };
            let limits = NativeCompileLimits::default();
            let baseline = compile(limits).unwrap();
            let (stack, text, entry, emitted) = baseline;
            if let Some(first) = prior.replace(baseline) {
                assert_eq!(baseline, first);
            }
            if source == ADJACENT && !cfg!(feature = "thin-general") {
                assert_eq!(entry, Some(ThinByteEntry::CanMiss));
            }
            if source == INVENTORY {
                assert!(stack >= u64::from(emit::word_index::BYTES));
            }
            for (dimension, required) in
                [("compiled entry stack bytes", stack), ("code bytes", text)]
            {
                // The nested activations exceed the wrapper's frame, so
                // half the peak admits the wrapper and excludes the child.
                let wrapper_only = (source == RECURSIVE
                    && dimension == "compiled entry stack bytes")
                    .then_some(stack / 2);
                for cap in [required - 1, required, required + 1]
                    .into_iter()
                    .chain(wrapper_only)
                {
                    let mut limits = limits;
                    if dimension == "code bytes" {
                        limits.max_code_bytes = cap;
                    } else {
                        limits.max_stack_bytes = cap;
                    }
                    match compile(limits) {
                        Ok(result) if cap >= required => assert_eq!(result, baseline),
                        Ok((smaller_stack, smaller_text, variant, attempts)) => {
                            assert!(attempts > emitted && variant.is_none());
                            assert_ne!(source, RECURSIVE);
                            let smaller = if dimension == "code bytes" {
                                smaller_text
                            } else {
                                smaller_stack
                            };
                            for bound in [smaller - 1, smaller, smaller + 1] {
                                let mut retry = limits;
                                if dimension == "code bytes" {
                                    retry.max_code_bytes = bound;
                                } else {
                                    retry.max_stack_bytes = bound;
                                }
                                match compile(retry) {
                                    Ok((s, t, _, _)) => {
                                        assert!(bound >= smaller);
                                        assert_eq!((s, t), (smaller_stack, smaller_text));
                                    }
                                    Err(error) => {
                                        assert!(bound < smaller);
                                        assert_eq!(
                                            error,
                                            NativeCompileError::Limit {
                                                dimension,
                                                required: smaller,
                                                limit: bound
                                            }
                                        );
                                    }
                                }
                            }
                        }
                        Err(NativeCompileError::Limit {
                            dimension: name,
                            required: need,
                            limit,
                        }) => {
                            assert_eq!((name, limit), (dimension, cap));
                            assert!(cap < required && cap < need);
                            assert_ne!(source, INVENTORY, "the unindexed plan fits");
                            if source == RECURSIVE {
                                assert_eq!(need, required);
                            }
                        }
                        Err(other) => panic!("unexpected refusal {other:?}"),
                    }
                }
            }
        });
    }
}
