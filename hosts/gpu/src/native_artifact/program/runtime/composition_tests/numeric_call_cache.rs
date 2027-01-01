//! Optional numeric metadata must fit alongside current payloads, not a policy
//! ceiling. Exercise genuinely selected maintained leaves and their old route.
use super::*;
use mech_core::snapshot::F64Bits;
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeLibraryWorkBudget, NativePreparedLibraryCallCache,
};

fn fixtures() -> Vec<(&'static str, Primitive)> {
    vec![
        ("input<[f64]>'\n", Primitive::MatrixTranspose),
        (
            "+> stats\nstats/sum/column(input<[f64]>)\n",
            Primitive::SumColumns,
        ),
        (
            "+> stats\nstats/sum/row(input<[f64]>)\n",
            Primitive::SumRows,
        ),
        ("+> math\nmath/sqrt(input<[f64]>)\n", Primitive::MatrixSqrt),
        ("input<[f64]> + peer<[f64]>\n", Primitive::MatrixAdd),
        ("input<[f64]> - peer<[f64]>\n", Primitive::MatrixSubtract),
        ("input<[f64]> * peer<[f64]>\n", Primitive::MatrixMultiply),
        ("input<[f64]> / peer<[f64]>\n", Primitive::MatrixDivide),
        ("input<[f64]> ** peer<[f64]>\n", Primitive::MatrixMatmul),
        (
            "+> math\nmath/pow(input<[f64]>,peer<f64>)\n",
            Primitive::F64Power,
        ),
        (
            "+> math\nmath/pow(input<f64>,peer<f64>)\n",
            Primitive::F64Power,
        ),
    ]
}
fn arguments(
    artifact: &ProgramArtifact,
    memory: &ManagedMemoryBudget,
    primitive: Primitive,
    shape: [u64; 2],
    offset: u64,
) -> Vec<Value> {
    artifact
        .inputs()
        .iter()
        .map(|input| {
            let name = mech_engine::decode_source_input_name(&input.name).unwrap();
            let schema = artifact.schemas().get(input.schema).unwrap();
            let dims = if name == "peer" {
                if primitive == Primitive::MatrixMatmul {
                    [shape[1], shape[0]]
                } else {
                    [1, shape[1]]
                }
            } else {
                shape
            };
            let (data, shape_values) =
                if matches!(schema.body(), mech_core::SchemaBody::Matrix { .. }) {
                    let shape = mech_core::shape_for_resolved_extents(schema, &dims).unwrap();
                    (
                        Data::Matrix(
                            (0..dims[0] * dims[1])
                                .map(|i| {
                                    Data::F64(F64Bits::from_f64(((i + offset) % 11 + 1) as f64))
                                })
                                .collect(),
                        ),
                        shape.parameter_values().into(),
                    )
                } else {
                    (
                        Data::F64(F64Bits::from_f64(if name == "peer" {
                            2.0
                        } else {
                            offset as f64 + 1.0
                        })),
                        Box::new([]) as Box<[u64]>,
                    )
                };
            let raw = mech_core::snapshot::ValueDraft {
                schema: input.schema,
                shape_values,
                data,
            }
            .finalize(&mech_core::snapshot::SnapshotValidationContext::new(
                artifact.schemas(),
            ))
            .unwrap();
            let mut reservation = memory
                .reserve_capacity(raw.memory_budget_admission_bytes(memory).unwrap())
                .unwrap();
            Some(raw.into_memory_budget(&mut reservation).unwrap())
        })
        .map(Option::unwrap)
        .collect()
}
fn draft(output: &Option<Value>) -> Data {
    output.as_ref().unwrap().canonical_data_draft().unwrap()
}

#[test]
fn scalar_power_words_match_cold_source_costs_and_ieee_results() {
    for artifact in artifacts("+> math\nmath/pow(input<f64>,peer<f64>)\n") {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let meta = jit.descriptor().metadata();
        let call = meta
            .calls
            .iter()
            .flatten()
            .find(|c| c.template().primitive() == Primitive::F64Power)
            .unwrap();
        assert!(call.supports_scalar_f64_power_words());
        let mech_core::ResolvedOperationContract::Declared(contract) = call.template().contract()
        else {
            unreachable!()
        };
        let limits = NativeProgramLimitMode::NoLimits.execution().library;
        let setup =
            mech_engine::native_artifact::NativePreparedLibraryCall::scalar_argument_setup_work(
                meta.scalar_bytes,
            )
            .unwrap();
        let ordinary = |words: [u64; 2], capacity: u64| -> Option<(u64, (u64, u64), u64, u64)> {
            let memory = ManagedMemoryBudget::new(capacity);
            let work = NativeLibraryWorkBudget::new(u64::MAX, u64::MAX, &memory).ok()?;
            let mut inputs = [None, None];
            for (i, word) in words.into_iter().enumerate() {
                work.charge(setup, 0).ok()?;
                let mut reservation = memory.reserve_capacity(meta.scalar_bytes).ok()?;
                let raw = ValueDraft {
                    schema: contract.inputs[i].schema,
                    shape_values: Box::new([]),
                    data: Data::F64(F64Bits::from_bits(word)),
                }
                .finalize(&SnapshotValidationContext::with_shared_schemas(
                    &meta.schemas,
                ))
                .ok()?;
                inputs[i] = Some(raw.into_memory_budget(&mut reservation).ok()?);
            }
            let mut out = None;
            call.invoke_current(&inputs, &mut out, limits, &work).ok()?;
            let value = out?;
            Some((
                bits(&value, NativeScalarKind::F64).ok()?,
                work.used(),
                value.memory_budget_retained_bytes(&memory)?,
                value.memory_budget_retained_nodes(&memory)?,
            ))
        };
        let direct = |words: [u64; 2], capacity: u64, limits| {
            let memory = ManagedMemoryBudget::new(capacity);
            let work = NativeLibraryWorkBudget::new(u64::MAX, u64::MAX, &memory).ok()?;
            let before = (memory.used_bytes(), memory.retained_nodes());
            let result =
                call.try_scalar_f64_power_words(words, meta.scalar_bytes, u64::MAX, limits, &work);
            let observed = result.as_ref().map(|v| {
                (
                    bits(v, NativeScalarKind::F64).unwrap(),
                    work.used(),
                    v.memory_budget_retained_bytes(&memory).unwrap(),
                    v.memory_budget_retained_nodes(&memory).unwrap(),
                )
            });
            drop(result);
            assert_eq!(before, (memory.used_bytes(), memory.retained_nodes()));
            if observed.is_none() {
                assert_eq!(work.used(), (0, 0));
            }
            observed
        };
        for pair in [
            [2.25, 0.375],
            [-2., 3.],
            [-1., 0.5],
            [-0., 3.],
            [-0., -3.],
            [f64::MAX, 2.],
            [f64::from_bits(1), 1.],
            [f64::INFINITY, -1.],
            [f64::from_bits(0x7ff8_0000_0000_0042), 1.],
        ] {
            let words = pair.map(f64::to_bits);
            let expected = ordinary(words, u64::MAX).unwrap();
            assert_eq!(direct(words, u64::MAX, limits), Some(expected));
            let mut tight = limits;
            tight.max_compute_work = Some(expected.1.0 - 2 * setup - 1);
            assert_eq!(direct(words, u64::MAX, tight), None);
        }
        let words = [2.0f64.to_bits(), 3.0f64.to_bits()];
        let mut low = 0;
        let mut high = 16 << 20;
        assert!(ordinary(words, high).is_some());
        while low < high {
            let middle = low + (high - low) / 2;
            if ordinary(words, middle).is_some() {
                high = middle
            } else {
                low = middle + 1
            }
        }
        assert!(
            direct(words, low - 1, limits).is_none(),
            "word execution must pay the ordinary source peak"
        );
        assert_eq!(direct(words, low, limits), ordinary(words, low));
    }
    for artifact in artifacts("+> math\nmath/pow(input<[f64]>,peer<f64>)\n") {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let call = jit
            .descriptor()
            .metadata()
            .calls
            .iter()
            .flatten()
            .find(|c| c.template().primitive() == Primitive::F64Power)
            .unwrap();
        assert!(!call.supports_scalar_f64_power_words());
    }
}

#[test]
fn numeric_call_cache_retains_real_bindings_with_full_ceiling_live_inputs_and_fresh_geometry() {
    for (source, primitive) in fixtures() {
        for artifact in artifacts(source) {
            let catalog = mech_stdlib::source_catalog();
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let call = jit
                .descriptor()
                .metadata()
                .calls
                .iter()
                .flatten()
                .find(|call| call.template().primitive() == primitive)
                .unwrap();
            let memory = ManagedMemoryBudget::new(32 * 1024 * 1024);
            let work = NativeLibraryWorkBudget::new(u64::MAX, u64::MAX, &memory).unwrap();
            let mut policy = NativeProgramLimitMode::NoLimits.execution().library;
            policy.max_temporary_bytes = Some(memory.limit_bytes());
            let mut cache = NativePreparedLibraryCallCache::default();
            let mut output = None;
            let mut ordinary = None;
            for (shape, offset) in [
                ([2, 3], 1),
                ([2, 3], 1),
                ([2, 3], 5),
                ([3, 2], 2),
                ([3, 2], 2),
                ([0, 3], 1),
                ([2, 3], 1),
            ] {
                let args = arguments(&artifact, &memory, primitive, shape, offset);
                let before = contents(&args);
                let values = args.iter().cloned().map(Some).collect::<Vec<_>>();
                let used = work.used();
                let a = call.invoke_current_cached(&mut cache, &values, &mut output, policy, &work);
                let delta = work.used().0 - used.0;
                let b = call.invoke_current(&values, &mut ordinary, policy, &work);
                assert_eq!(
                    a.is_ok(),
                    b.is_ok(),
                    "{primitive:?} {shape:?}: {a:?} / {b:?}"
                );
                if a.is_ok() {
                    assert_eq!(draft(&output), draft(&ordinary), "{primitive:?} {shape:?}");
                    let retained = cache.retained_metadata_demand(&work).unwrap();
                    assert!(
                        retained.turn_peak_bytes > 0,
                        "actual bound call cache {primitive:?}"
                    );
                    assert!(delta > 0, "fresh finite work on a cache hit");
                }
                assert_eq!(contents(&args), before);
            }
            let args = arguments(&artifact, &memory, primitive, [2, 3], 3);
            let values = args.iter().cloned().map(Some).collect::<Vec<_>>();
            call.invoke_current_cached(&mut cache, &values, &mut output, policy, &work)
                .unwrap();
            let prior = output.clone();
            let foreign = NativeLibraryWorkBudget::new(u64::MAX, u64::MAX, &memory).unwrap();
            assert!(
                call.invoke_current_cached(&mut cache, &values, &mut output, policy, &foreign)
                    .is_err()
            );
            assert!(
                output
                    .as_ref()
                    .unwrap()
                    .shares_frozen_storage(prior.as_ref().unwrap())
            );
            call.invoke_current_cached(&mut cache, &values, &mut output, policy, &work)
                .unwrap();
            drop((prior, values, args, cache, output, ordinary, work, foreign));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn numeric_call_cache_cold_and_warm_declines_do_not_starve_a_viable_call() {
    for artifact in artifacts("input<[f64]>'\n") {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let call = jit
            .descriptor()
            .metadata()
            .calls
            .iter()
            .flatten()
            .find(|call| call.template().primitive() == Primitive::MatrixTranspose)
            .unwrap();
        for dimension in ["bytes", "nodes"] {
            let memory =
                ManagedMemoryBudget::new(32 * 1024 * 1024).with_limits(32 * 1024 * 1024, 100_000);
            let work = NativeLibraryWorkBudget::new(u64::MAX, u64::MAX, &memory).unwrap();
            let mut policy = NativeProgramLimitMode::NoLimits.execution().library;
            policy.max_temporary_bytes = Some(memory.limit_bytes());
            let args = arguments(&artifact, &memory, Primitive::MatrixTranspose, [2, 3], 1);
            let values = args.iter().cloned().map(Some).collect::<Vec<_>>();
            let mut cache = NativePreparedLibraryCallCache::default();
            let mut published = None;
            call.invoke_current_cached(&mut cache, &values, &mut published, policy, &work)
                .unwrap();
            assert!(
                cache
                    .retained_metadata_demand(&work)
                    .unwrap()
                    .turn_peak_bytes
                    > 0
            );
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let available = if dimension == "bytes" {
                memory.limit_bytes() - memory.used_bytes()
            } else {
                memory.limit_nodes() - memory.retained_snapshot_nodes()
            };
            let trial = |allowance| {
                let bytes = (dimension == "bytes")
                    .then(|| memory.reserve_capacity(available - allowance).unwrap());
                let nodes = (dimension == "nodes")
                    .then(|| memory.reserve_nodes(available - allowance).unwrap());
                let mut out = published.clone();
                let pass = call
                    .invoke_current(&values, &mut out, policy, &work)
                    .is_ok();
                if pass {
                    assert_eq!(draft(&out), draft(&published));
                } else {
                    assert!(
                        out.as_ref()
                            .unwrap()
                            .shares_frozen_storage(published.as_ref().unwrap())
                    );
                }
                drop((out, bytes, nodes));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
                pass
            };
            let (mut low, mut high) = (0, available);
            assert!(trial(high));
            while low < high {
                let middle = low + (high - low) / 2;
                if trial(middle) {
                    high = middle;
                } else {
                    low = middle + 1;
                }
            }
            assert!(low > 0 && trial(low) && !trial(low - 1));
            let bytes =
                (dimension == "bytes").then(|| memory.reserve_capacity(available - low).unwrap());
            let nodes =
                (dimension == "nodes").then(|| memory.reserve_nodes(available - low).unwrap());
            let mut out = published.clone();
            call.invoke_current_cached(&mut cache, &values, &mut out, policy, &work)
                .unwrap();
            assert_eq!(draft(&out), draft(&published));
            drop(out);
            // A warm hit can need less additional capacity than an ordinary
            // rebind and legitimately keep its cache at this boundary.
            let mut cold_cache = NativePreparedLibraryCallCache::default();
            let mut fresh = published.clone();
            call.invoke_current_cached(&mut cold_cache, &values, &mut fresh, policy, &work)
                .unwrap();
            assert_eq!(draft(&fresh), draft(&published));
            drop((fresh, cold_cache));
            drop((bytes, nodes));
            call.invoke_current_cached(&mut cache, &values, &mut published, policy, &work)
                .unwrap();
            assert!(
                cache
                    .retained_metadata_demand(&work)
                    .unwrap()
                    .turn_peak_bytes
                    > 0
            );
            drop((values, args, published, cache, work));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn numeric_call_cache_keeps_finite_kernel_limits_atomic_outputs_and_retry() {
    for (source, primitive) in fixtures().into_iter().filter(|(_, p)| {
        matches!(
            p,
            Primitive::MatrixTranspose | Primitive::MatrixMatmul | Primitive::SumColumns
        )
    }) {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let call = jit
                .descriptor()
                .metadata()
                .calls
                .iter()
                .flatten()
                .find(|call| call.template().primitive() == primitive)
                .unwrap();
            let memory = ManagedMemoryBudget::new(32 * 1024 * 1024);
            let work = NativeLibraryWorkBudget::new(u64::MAX, u64::MAX, &memory).unwrap();
            let mut full = NativeProgramLimitMode::NoLimits.execution().library;
            full.max_temporary_bytes = Some(memory.limit_bytes());
            let args = arguments(&artifact, &memory, primitive, [2, 3], 1);
            let before = contents(&args);
            let values = args.iter().cloned().map(Some).collect::<Vec<_>>();
            let mut published = None;
            call.invoke_current(&values, &mut published, full, &work)
                .unwrap();
            let expected = draft(&published);
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            for dimension in 0..7 {
                for cap in [0, 1, 5, 16, 255, 4095, 65535] {
                    let mut policy = full;
                    match dimension {
                        0 => policy.max_output_elements = Some(cap),
                        1 => policy.max_output_bytes = Some(cap),
                        2 => policy.max_temporary_bytes = Some(cap),
                        3 => policy.max_cloned_bytes = Some(cap),
                        4 => policy.max_retained_nodes = Some(cap),
                        5 => policy.max_compute_work = Some(cap),
                        _ => policy.max_comparison_work = Some(cap),
                    }
                    let mut cache = NativePreparedLibraryCallCache::default();
                    let mut actual = published.clone();
                    let mut old = published.clone();
                    let a =
                        call.invoke_current_cached(&mut cache, &values, &mut actual, policy, &work);
                    let b = call.invoke_current(&values, &mut old, policy, &work);
                    if dimension < 5 {
                        assert_eq!(
                            a.is_ok(),
                            b.is_ok(),
                            "{primitive:?} dimension {dimension} cap {cap}: {a:?} / {b:?}"
                        );
                    }
                    if a.is_ok() {
                        assert_eq!(draft(&actual), expected);
                    } else {
                        assert!(
                            actual
                                .as_ref()
                                .unwrap()
                                .shares_frozen_storage(published.as_ref().unwrap())
                        );
                    }
                    if b.is_ok() {
                        assert_eq!(draft(&old), expected);
                    } else {
                        assert!(
                            old.as_ref()
                                .unwrap()
                                .shares_frozen_storage(published.as_ref().unwrap())
                        );
                    }
                    drop((cache, actual, old));
                    assert_eq!(contents(&args), before);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        baseline
                    );
                }
            }
            let mut cache = NativePreparedLibraryCallCache::default();
            call.invoke_current_cached(&mut cache, &values, &mut published, full, &work)
                .unwrap();
            assert_eq!(draft(&published), expected);
            drop((cache, published, values, args, work));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn numeric_call_cache_evicts_warm_metadata_for_a_grown_viable_payload() {
    for artifact in artifacts("input<[f64]>'\n") {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let call = jit
            .descriptor()
            .metadata()
            .calls
            .iter()
            .flatten()
            .find(|c| c.template().primitive() == Primitive::MatrixTranspose)
            .unwrap();
        let memory = ManagedMemoryBudget::new(128 * 1024 * 1024);
        let work = NativeLibraryWorkBudget::new(u64::MAX, u64::MAX, &memory).unwrap();
        let mut policy = NativeProgramLimitMode::NoLimits.execution().library;
        policy.max_temporary_bytes = Some(memory.limit_bytes());
        let small = arguments(&artifact, &memory, Primitive::MatrixTranspose, [2, 3], 1);
        let tiny = small.iter().cloned().map(Some).collect::<Vec<_>>();
        let grown = arguments(
            &artifact,
            &memory,
            Primitive::MatrixTranspose,
            [256, 256],
            3,
        );
        let large = grown.iter().cloned().map(Some).collect::<Vec<_>>();
        let mut cache = NativePreparedLibraryCallCache::default();
        let mut published = None;
        call.invoke_current_cached(&mut cache, &tiny, &mut published, policy, &work)
            .unwrap();
        assert!(
            cache
                .retained_metadata_demand(&work)
                .unwrap()
                .turn_peak_bytes
                > 0
        );
        drop(cache);
        let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
        let available = memory.limit_bytes() - memory.used_bytes();
        let trial = |allowance| {
            let padding = memory.reserve_capacity(available - allowance).unwrap();
            let mut out = published.clone();
            let pass = call.invoke_current(&large, &mut out, policy, &work).is_ok();
            drop((out, padding));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                baseline
            );
            pass
        };
        let (mut low, mut high) = (0, available);
        assert!(trial(high));
        while low < high {
            let middle = low + (high - low) / 2;
            if trial(middle) {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        assert!(low > 0 && trial(low) && !trial(low - 1));
        let mut cache = NativePreparedLibraryCallCache::default();
        call.invoke_current_cached(&mut cache, &tiny, &mut published, policy, &work)
            .unwrap();
        let optional = memory.used_bytes() - baseline.0;
        assert!(
            optional > 0 && low >= optional,
            "grown call must have room for the existing cache: {low} / {optional}"
        );
        let padding = memory.reserve_capacity(available - low).unwrap();
        let mut actual = published.clone();
        call.invoke_current_cached(&mut cache, &large, &mut actual, policy, &work)
            .unwrap();
        assert_eq!(
            cache
                .retained_metadata_demand(&work)
                .unwrap()
                .turn_peak_bytes,
            0,
            "warm optional state must retire before original grown invocation"
        );
        drop((actual, padding, cache));
        let mut expected = published.clone();
        call.invoke_current(&large, &mut expected, policy, &work)
            .unwrap();
        drop((expected, published, large, grown, tiny, small, work));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}
