//! Exact IEEE results, shared broadcasts, actual selection and funded fallback.
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use mech_core::snapshot::F64Bits;

fn data(values: &[f64]) -> Data {
    Data::Matrix(
        values
            .iter()
            .map(|v| Data::F64(F64Bits::from_f64(*v)))
            .collect(),
    )
}
fn expression(operator: &str) -> String {
    match operator {
        "'" => "input<[f64]>'\n".into(),
        "sum-row" => "+> stats\nstats/sum/row(input<[f64]>)\n".into(),
        "sum-column" => "+> stats\nstats/sum/column(input<[f64]>)\n".into(),
        _ => format!("input<[f64]> {operator} peer<[f64]>\n"),
    }
}
fn completed(counts: &observe::Counts) -> u64 {
    counts
        .helpers
        .iter()
        .filter(|((_, op), _)| *op == GlobalHelper::NumericBinaryFinish.raw())
        .map(|(_, n)| n)
        .sum()
}
fn outputs(values: &[Option<Value>]) -> Vec<Data> {
    values
        .iter()
        .map(|v| v.as_ref().unwrap().canonical_data_draft().unwrap())
        .collect()
}

#[test]
fn numeric_binary_broadcasts_simd_tails_and_dynamic_shapes_match_ordinary_bits() {
    let shapes = [
        ([2, 3], [2, 3]),
        ([3, 3], [3, 3]),
        ([2, 3], [1, 3]),
        ([2, 3], [2, 1]),
        ([1, 3], [2, 1]),
        ([2, 1], [1, 3]),
        ([1, 1], [2, 3]),
        ([2, 3], [1, 1]),
        ([1, 1], [1, 1]),
        ([0, 3], [0, 3]),
        ([2, 0], [2, 0]),
    ];
    for operator in ["+", "-", "*", "/"] {
        for scalar in [0, 1, 2] {
            let left = if scalar == 1 { "f64" } else { "[f64]" };
            let right = if scalar == 2 { "f64" } else { "[f64]" };
            let source = format!("input<{left}> {operator} peer<{right}>\n");
            for artifact in artifacts(&source) {
                let mode = NativeProgramLimitMode::NoLimits;
                let catalog = mech_stdlib::source_catalog();
                let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
                let ordinary = JitProgramArtifact::compile_for_test(
                    &artifact,
                    &catalog,
                    OptimizationPass::NumericMatrixArithmetic,
                )
                .unwrap();
                assert_eq!(
                    native
                        .descriptor()
                        .metadata()
                        .plan
                        .blocks()
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| native
                            .descriptor()
                            .metadata()
                            .numeric_binary
                            .at(*i)
                            .is_some())
                        .count(),
                    1
                );
                for (ld, rd) in shapes {
                    let memory = mode.memory_budget();
                    let left = (0..ld[0] * ld[1])
                        .map(|i| if i % 3 == 0 { -0.0 } else { i as f64 + 0.25 })
                        .collect::<Vec<_>>();
                    let right = (0..rd[0] * rd[1])
                        .map(|i| if i % 2 == 0 { -2.0 } else { 0.0 })
                        .collect::<Vec<_>>();
                    let ldata = if scalar == 1 {
                        Data::F64(F64Bits::from_f64(-0.0))
                    } else {
                        data(&left)
                    };
                    let rdata = if scalar == 2 {
                        Data::F64(F64Bits::from_f64(2.0))
                    } else {
                        data(&right)
                    };
                    let args = numeric_maps::typed_arguments(
                        &artifact,
                        &memory,
                        &[
                            ("input", ldata, if scalar == 1 { &[] } else { &ld }),
                            ("peer", rdata, if scalar == 2 { &[] } else { &rd }),
                        ],
                    );
                    let before = contents(&args);
                    let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                    let mut actual = vec![None; artifact.outputs().len()];
                    let mut expected = actual.clone();
                    let (a, counts) =
                        observe::run(&native, &args, &mut actual, mode.execution(), &memory);
                    let (b, ordinary_counts) =
                        observe::run(&ordinary, &args, &mut expected, mode.execution(), &memory);
                    assert_eq!(
                        a.is_ok(),
                        b.is_ok(),
                        "{source} {ld:?} {rd:?}: {a:?} / {b:?}"
                    );
                    if let (Ok(a), Ok(b)) = (a, b) {
                        assert_eq!(
                            outputs(&actual),
                            outputs(&expected),
                            "{source} {ld:?} {rd:?}"
                        );
                        assert_eq!(
                            completed(&counts),
                            1,
                            "selected {source} {ld:?} {rd:?}: {:?}",
                            counts.helpers
                        );
                        assert_eq!(completed(&ordinary_counts), 0);
                        assert!(a.work >= b.work, "complete source cost must not be reduced");
                        assert!(a.comparison_work >= b.comparison_work);
                        let aliases = actual.clone();
                        let (retry, counts) = observe::run_restored(
                            &native,
                            &args,
                            &mut actual,
                            mode.execution(),
                            &memory,
                        );
                        assert!(retry.is_ok(), "restored: {retry:?}");
                        assert_eq!(completed(&counts), 1);
                        assert_eq!(outputs(&actual), outputs(&aliases));
                    }
                    assert_eq!(contents(&args), before);
                    drop((actual, expected));
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        baseline
                    );
                    drop(args);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        (0, 0)
                    );
                }
            }
        }
    }
}

#[test]
fn numeric_binary_input_nan_falls_back_and_generated_nan_keeps_exact_payload() {
    for operator in ["+", "-", "*", "/", "**"] {
        for artifact in artifacts(&expression(operator)) {
            let mode = NativeProgramLimitMode::NoLimits;
            let catalog = mech_stdlib::source_catalog();
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            let memory = mode.memory_budget();
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("input", data(&[-0.0, f64::from_bits(1), 3.0]), &[1, 3]),
                    (
                        "peer",
                        data(&[2.0, 1.0, -1.0]),
                        if operator == "**" { &[3, 1] } else { &[1, 3] },
                    ),
                ],
            );
            for jit in [&native, &ordinary] {
                super::checked_inputs::check_nonfinite_retry(&artifact, jit, &args, &memory);
            }
            let mut actual = vec![None; artifact.outputs().len()];
            let mut expected = actual.clone();
            let (a, counts) = observe::run(&native, &args, &mut actual, mode.execution(), &memory);
            let (b, _) = observe::run(&ordinary, &args, &mut expected, mode.execution(), &memory);
            let a = a.unwrap();
            let b = b.unwrap();
            assert_eq!(outputs(&actual), outputs(&expected), "{operator}");
            assert_eq!(completed(&counts), 1);
            assert!(counts.binary_product_cancellations.is_empty());
            // Exercise the exact comparison boundary on admitted words.
            if a.comparison_work > b.comparison_work {
                let mut tight = mode.execution();
                tight.library.max_comparison_work = Some(a.comparison_work - 1);
                let mut out = vec![None; artifact.outputs().len()];
                let (retry, counts) = observe::run(&native, &args, &mut out, tight, &memory);
                retry.unwrap();
                assert_eq!(completed(&counts), 0);
                assert_eq!(outputs(&out), outputs(&expected));
            }
            drop((actual, expected, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn numeric_binary_finite_caps_decline_without_losing_aliases_or_retry() {
    for operator in ["+", "**", "'", "sum-row", "sum-column"] {
        for artifact in artifacts(&expression(operator)) {
            let mode = NativeProgramLimitMode::NoLimits;
            let catalog = mech_stdlib::source_catalog();
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            let memory = mode.memory_budget();
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("input", data(&[1., 2., 3.]), &[1, 3]),
                    (
                        "peer",
                        data(&[4., 5., 6.]),
                        if operator == "**" { &[3, 1] } else { &[1, 3] },
                    ),
                ],
            );
            let mut prior = vec![None; artifact.outputs().len()];
            observe::run(&native, &args, &mut prior, mode.execution(), &memory)
                .0
                .unwrap();
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            for field in 0..12 {
                let mut policy = mode.execution();
                match field {
                    0 => policy.library.max_output_elements = Some(0),
                    1 => policy.library.max_output_bytes = Some(0),
                    2 => policy.library.max_temporary_bytes = Some(0),
                    3 => policy.library.max_cloned_bytes = Some(0),
                    4 => policy.library.max_retained_nodes = Some(0),
                    5 => policy.library.max_compute_work = Some(0),
                    6 => policy.library.max_comparison_work = Some(0),
                    7 => policy.library.max_scalar_instructions = None,
                    8 => policy.library.max_transfer_bytes = None,
                    9 => policy.library.max_storage_buffer_bytes = None,
                    10 => policy.library.max_storage_bindings = None,
                    11 => policy.execution.max_work = 1,
                    _ => unreachable!(),
                }
                let mut actual = prior.clone();
                let mut expected = prior.clone();
                let (a, counts) = observe::run(&native, &args, &mut actual, policy, &memory);
                let (b, _) = observe::run(&ordinary, &args, &mut expected, policy, &memory);
                assert_eq!(a.is_ok(), b.is_ok(), "field {field}: {a:?} / {b:?}");
                assert_eq!(completed(&counts), 0);
                assert_eq!(outputs(&actual), outputs(&expected));
                if a.is_err() {
                    for (a, p) in actual.iter().zip(&prior) {
                        assert!(
                            a.as_ref()
                                .unwrap()
                                .shares_frozen_storage(p.as_ref().unwrap())
                        );
                    }
                }
                drop((actual, expected));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
            }
            let mut output = prior.clone();
            let (result, counts) =
                observe::run(&native, &args, &mut output, mode.execution(), &memory);
            result.unwrap();
            assert_eq!(completed(&counts), 1);
            assert_eq!(outputs(&output), outputs(&prior));
            drop((output, prior, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn numeric_binary_physical_refusal_replays_original_and_releases_private_claims() {
    for operator in ["+", "**", "'", "sum-row", "sum-column"] {
        for artifact in artifacts(&expression(operator)) {
            let mode = NativeProgramLimitMode::NoLimits;
            let catalog = mech_stdlib::source_catalog();
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            let call = native
                .descriptor()
                .metadata()
                .calls
                .iter()
                .flatten()
                .find(|call| {
                    call.template().f64_matrix_binary_op().is_some()
                        || call.template().f64_matrix_product()
                        || call.template().f64_matrix_transpose()
                        || call.template().f64_matrix_sum_axis().is_some()
                })
                .unwrap();
            let (demand, _) = if operator == "**" {
                call.f64_matrix_product_source_bound(6, 1, 3)
            } else if operator == "'" {
                call.f64_matrix_transpose_source_bound(3)
            } else if operator.starts_with("sum-") {
                call.f64_matrix_sum_source_bound(3, if operator == "sum-row" { 3 } else { 1 })
            } else {
                call.f64_matrix_binary_source_bound(6, 3)
            }
            .unwrap();
            // Size this test account for the complete declared envelope. The
            // binary search still denies that peak and proves ordinary replay at
            // its actual minimum; benchmark policies remain unchanged.
            let memory = ManagedMemoryBudget::new(
                demand
                    .turn_peak_bytes
                    .checked_mul(2)
                    .unwrap()
                    .checked_add(32 * 1024 * 1024)
                    .unwrap(),
            );
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("input", data(&[1., 2., 3.]), &[1, 3]),
                    (
                        "peer",
                        data(&[4., 5., 6.]),
                        if operator == "**" { &[3, 1] } else { &[1, 3] },
                    ),
                ],
            );
            let mut prior = vec![None; artifact.outputs().len()];
            observe::run(&ordinary, &args, &mut prior, mode.execution(), &memory)
                .0
                .unwrap();
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let available = memory.limit_bytes() - baseline.0;
            let trial = |allowance| {
                let padding = memory.reserve_capacity(available - allowance).unwrap();
                let mut output = prior.clone();
                let result =
                    observe::run(&ordinary, &args, &mut output, mode.execution(), &memory).0;
                if result.is_err() {
                    for (a, p) in output.iter().zip(&prior) {
                        assert!(
                            a.as_ref()
                                .unwrap()
                                .shares_frozen_storage(p.as_ref().unwrap())
                        );
                    }
                }
                drop((padding, output));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
                result.is_ok()
            };
            let (mut low, mut high) = (0, available);
            assert!(!trial(low) && trial(high));
            while low < high {
                let mid = low + (high - low) / 2;
                if trial(mid) {
                    high = mid
                } else {
                    low = mid + 1
                }
            }
            let padding = memory.reserve_capacity(available - low).unwrap();
            let mut output = prior.clone();
            let (result, counts) =
                observe::run(&native, &args, &mut output, mode.execution(), &memory);
            result.unwrap();
            assert_eq!(completed(&counts), 0);
            assert!(
                counts
                    .helpers
                    .keys()
                    .any(|(_, op)| *op == GlobalHelper::NumericBinaryPrepare.raw())
            );
            assert_eq!(outputs(&output), outputs(&prior));
            drop((padding, output));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                baseline
            );
            let mut output = prior.clone();
            let (result, counts) =
                observe::run(&native, &args, &mut output, mode.execution(), &memory);
            result.unwrap();
            assert_eq!(completed(&counts), 1);
            drop((output, prior, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

mod loan_checks {
    use super::*;
    use crate::native_artifact::program::protocol::abi::{Frame, Helper, NumericBinaryFrame};
    use std::{cell::Cell, ffi::c_void};
    thread_local! {
        static ORIGINAL:Cell<Option<Helper>>=const{Cell::new(None)};
        static CASE:Cell<u8>=const{Cell::new(0)};
        static CHECKED:Cell<u64>=const{Cell::new(0)};
        static ACK:Cell<(u64,u64)>=const{Cell::new((u64::MAX,u64::MAX))};
    }
    unsafe extern "C" fn helper(
        context: *mut c_void,
        site: u64,
        op: u64,
        mut a: u64,
        mut b: u64,
        mut c: u64,
        out: *mut u64,
    ) -> u64 {
        let case = CASE.with(Cell::get);
        if op == GlobalHelper::NumericBinaryPrepare.raw() && case == 12 {
            a ^= 1;
        }
        if op == GlobalHelper::NumericBinaryFinish.raw() {
            CHECKED.with(|n| n.set(n.get() + 1));
            if case == 1 {
                a = 1;
            }
            if case == 2 {
                b += 1;
            }
            if (3..=8).contains(&case) || case == 13 || (16..=18).contains(&case) {
                // The current frame belongs to this synchronous invocation;
                // mutations happen after arithmetic, before checked publication.
                let frame = unsafe { &mut *(a as *mut NumericBinaryFrame) };
                match case {
                    3 => frame.output ^= 1,
                    4 => frame.left ^= 1,
                    5 => frame.columns += 1,
                    6 => frame.left_mode = 4,
                    7 => frame.right_scalar ^= 1,
                    8 => frame.count += 1,
                    13 => frame.inner += 1,
                    16 => frame.right_mode ^= 1,
                    17 => frame.left_scalar ^= 1,
                    18 => frame.right ^= 1,
                    _ => unreachable!(),
                }
            }
            if case == 14 {
                c = 2;
            }
            if case == 15 {
                c = 1;
            }
            if case == 19 {
                c = u64::MAX;
            }
            let invocation = unsafe { &mut *context.cast::<Invocation<'_, '_, '_>>() };
            if case == 9 {
                invocation.state.consumed = true;
            }
            if case == 10 {
                invocation.state.control.previous = None;
            }
            if case == 11 {
                let visits = invocation.state.control.visits;
                assert!(invocation.visit(site).is_err());
                assert!(
                    invocation
                        .helper(site, GlobalHelper::Move.raw(), [0; 3])
                        .is_err()
                );
                assert_eq!(invocation.state.control.visits, visits);
            }
        }
        let status = unsafe { ORIGINAL.with(Cell::get).unwrap()(context, site, op, a, b, c, out) };
        if op == GlobalHelper::NumericBinaryFinish.raw() {
            ACK.with(|v| {
                v.set((
                    status,
                    if status == 0 {
                        unsafe { *out }
                    } else {
                        u64::MAX
                    },
                ))
            });
        }
        status
    }
    #[test]
    fn numeric_binary_loans_reject_forged_frames_and_interleaving_then_retry() {
        for (operator, ld, rd) in [
            ("+", [1, 3], [1, 3]),
            ("+", [1, 3], [2, 1]),
            ("**", [1, 3], [3, 1]),
            ("**", [2, 0], [0, 3]),
            ("**", [0, 3], [3, 2]),
            ("'", [1, 3], [1, 3]),
            ("sum-row", [1, 3], [1, 3]),
            ("sum-column", [1, 3], [1, 3]),
        ] {
            for artifact in artifacts(&expression(operator)) {
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let jit =
                    JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
                let args = numeric_maps::typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        (
                            "input",
                            data(
                                &(0..ld[0] * ld[1])
                                    .map(|i| i as f64 + 1.0)
                                    .collect::<Vec<_>>(),
                            ),
                            &ld,
                        ),
                        (
                            "peer",
                            data(
                                &(0..rd[0] * rd[1])
                                    .map(|i| i as f64 + 4.0)
                                    .collect::<Vec<_>>(),
                            ),
                            &rd,
                        ),
                    ],
                );
                let mut prior = vec![None; artifact.outputs().len()];
                observe::run(&jit, &args, &mut prior, mode.execution(), &memory)
                    .0
                    .unwrap();
                let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                for case in 0..=19 {
                    CASE.with(|v| v.set(case));
                    CHECKED.with(|v| v.set(0));
                    ACK.with(|v| v.set((u64::MAX, u64::MAX)));
                    let mut output = prior.clone();
                    let entry = jit.test_checked_entry();
                    let result = execute(
                        jit.descriptor(),
                        |raw: *mut Frame| unsafe {
                            let old = (*raw).helper;
                            ORIGINAL.with(|v| v.set(Some(old)));
                            (*raw).helper = helper;
                            let status = entry(raw);
                            (*raw).helper = old;
                            ORIGINAL.with(|v| v.set(None));
                            status
                        },
                        &args,
                        &mut output,
                        mode.execution(),
                        &memory,
                    );
                    assert_eq!(
                        result.is_ok(),
                        case == 0 || case == 11,
                        "case{case}: {result:?}"
                    );
                    assert_eq!(CHECKED.with(Cell::get), u64::from(case != 12));
                    if case == 15 && operator == "**" && ld.iter().chain(rd.iter()).all(|&n| n > 0)
                    {
                        // Genuine positive product coverage may cancel, but
                        // this success continuation requires a publish ack1.
                        // A forged flag is therefore rejected by generated code.
                        assert_eq!(ACK.with(Cell::get), (0, 0));
                    } else if [14, 15, 19].contains(&case) {
                        // Other operations have no authority for cancellation;
                        // unknown flags never acknowledge a successful finish.
                        assert_ne!(ACK.with(Cell::get).0, 0);
                    }
                    if result.is_err() {
                        for (a, p) in output.iter().zip(&prior) {
                            assert!(
                                a.as_ref()
                                    .unwrap()
                                    .shares_frozen_storage(p.as_ref().unwrap())
                            );
                        }
                    } else {
                        assert_eq!(outputs(&output), outputs(&prior));
                    }
                    drop(output);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        baseline
                    );
                    let mut output = prior.clone();
                    observe::run(&jit, &args, &mut output, mode.execution(), &memory)
                        .0
                        .unwrap();
                    drop(output);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        baseline
                    );
                }
                drop((prior, args));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
            }
        }
    }
}

#[test]
fn numeric_product_rectangles_order_simd_tails_empty_inner_and_invalid_shapes() {
    let shapes = [
        ([2, 3], [3, 4]),
        ([3, 5], [5, 3]),
        ([1, 7], [7, 5]),
        ([5, 1], [1, 1]),
        ([1, 1], [1, 1]),
        ([2, 0], [0, 3]),
        ([0, 3], [3, 4]),
        ([2, 3], [3, 0]),
        ([0, 0], [0, 0]),
        ([2, 3], [4, 2]),
        ([2, 3], [1, 3]),
        ([2, 257], [257, 3]),
    ];
    for artifact in artifacts("input<[f64]> ** peer<[f64]>\n") {
        let mode = NativeProgramLimitMode::NoLimits;
        let catalog = mech_stdlib::source_catalog();
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let call = native
            .descriptor()
            .metadata()
            .calls
            .iter()
            .flatten()
            .find(|call| call.template().f64_matrix_product())
            .unwrap();
        assert!(
            call.f64_matrix_product_source_bound(u64::MAX, 1, 1)
                .is_none()
        );
        assert!(
            call.f64_matrix_product_source_bound(6, u64::MAX, 2)
                .is_none()
        );
        for (ld, rd) in shapes {
            let memory = mode.memory_budget();
            let left = (0..ld[0] * ld[1])
                .map(|i| [1.0e16, 1.0, -1.0e16, -0.0, 0.25][i % 5])
                .collect::<Vec<_>>();
            let right = (0..rd[0] * rd[1])
                .map(|i| [1.0, -1.0, 0.5, 0.0, -0.0][i % 5])
                .collect::<Vec<_>>();
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("input", data(&left), &ld.map(|n| n as u64)),
                    ("peer", data(&right), &rd.map(|n| n as u64)),
                ],
            );
            let before = contents(&args);
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let mut actual = vec![None; artifact.outputs().len()];
            let mut expected = actual.clone();
            let (a, counts) = observe::run(&native, &args, &mut actual, mode.execution(), &memory);
            let (b, ordinary_counts) =
                observe::run(&ordinary, &args, &mut expected, mode.execution(), &memory);
            assert_eq!(a.is_ok(), b.is_ok(), "{ld:?} ** {rd:?}: {a:?} / {b:?}");
            match (a, b) {
                (Ok(a), Ok(b)) => {
                    assert_eq!(outputs(&actual), outputs(&expected), "{ld:?} ** {rd:?}");
                    assert_eq!(completed(&counts), 1, "selected {ld:?} ** {rd:?}");
                    assert_eq!(completed(&ordinary_counts), 0);
                    assert!(a.work >= b.work, "original source prices");
                    assert!(a.comparison_work >= b.comparison_work);
                    let aliases = actual.clone();
                    let (retry, counts) = observe::run_restored(
                        &native,
                        &args,
                        &mut actual,
                        mode.execution(),
                        &memory,
                    );
                    retry.unwrap();
                    assert_eq!(completed(&counts), 1);
                    assert_eq!(outputs(&actual), outputs(&aliases));
                }
                (Err(a), Err(b)) => {
                    assert_eq!(format!("{a:?}"), format!("{b:?}"));
                    assert_eq!(completed(&counts), 0);
                    assert!(actual.iter().chain(&expected).all(Option::is_none));
                }
                _ => unreachable!(),
            }
            assert_eq!(contents(&args), before);
            drop((actual, expected));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                baseline
            );
            drop(args);
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn numeric_product_preserves_unfused_terms_signed_zero_and_generated_nan_bits() {
    for artifact in artifacts("input<[f64]> ** peer<[f64]>\n") {
        let mode = NativeProgramLimitMode::NoLimits;
        let catalog = mech_stdlib::source_catalog();
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        for (left, right) in [
            (
                vec![1.0000000000000002, -1.0000000000000004],
                vec![1.0000000000000002, 1., -0., 1., 1., -0.],
            ),
            (
                vec![f64::INFINITY, f64::NEG_INFINITY],
                vec![0., 1., -1., 1., 1., 1.],
            ),
            (vec![f64::MAX, -f64::MAX], vec![2., 0., -2., 2., -0., -2.]),
            (vec![-0.0, -0.0], vec![1., -1., 0., 1., -1., -0.]),
        ] {
            let memory = mode.memory_budget();
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("input", data(&left), &[1, 2]),
                    ("peer", data(&right), &[2, 3]),
                ],
            );
            if !left[0].is_finite() || left[0] == f64::MAX {
                let good = numeric_maps::typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        ("input", data(&[1., 2.]), &[1, 2]),
                        ("peer", data(&right), &[2, 3]),
                    ],
                );
                if left[0].is_finite() {
                    super::checked_inputs::arithmetic_and_retry(
                        &artifact,
                        &ordinary,
                        &native,
                        &good,
                        &args,
                        &memory,
                        |counts| {
                            assert_eq!(completed(counts), 1);
                            assert_eq!(counts.binary_product_cancellations.len(), 1);
                        },
                    );
                } else {
                    for jit in [&native, &ordinary] {
                        super::checked_inputs::reject_and_retry(
                            &artifact, jit, &good, &args, &memory,
                        );
                    }
                }
                drop((args, good));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
                continue;
            }
            let mut actual = vec![None; artifact.outputs().len()];
            let mut expected = actual.clone();
            let (a, counts) = observe::run(&native, &args, &mut actual, mode.execution(), &memory);
            let (b, _) = observe::run(&ordinary, &args, &mut expected, mode.execution(), &memory);
            a.unwrap();
            b.unwrap();
            assert_eq!(completed(&counts), 1);
            assert_eq!(outputs(&actual), outputs(&expected), "{left:?}, {right:?}");
            drop((actual, expected, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn numeric_binary_row_broadcast_matches_old_strided_original_decoded_and_restored() {
    let shapes = [
        ([3, 5], [1, 5]),
        ([1, 5], [3, 1]),
        ([3, 1], [1, 5]),
        ([3, 5], [3, 1]),
        ([1, 1], [3, 5]),
        ([3, 5], [1, 1]),
        ([0, 5], [1, 5]),
        ([3, 0], [3, 1]),
    ];
    let pattern = [
        0.0,
        -0.0,
        f64::from_bits(1),
        -f64::MIN_POSITIVE,
        2.5,
        -3.25,
        f64::MAX,
    ];
    let catalog = mech_stdlib::source_catalog();
    for operator in ["+", "-", "*", "/"] {
        for artifact in artifacts(&expression(operator)) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let old = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::RowBroadcasts,
            )
            .unwrap();
            for (ld, rd) in shapes {
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let left = (0..ld[0] * ld[1])
                    .map(|i| pattern[i as usize % pattern.len()])
                    .collect::<Vec<_>>();
                let right = (0..rd[0] * rd[1])
                    .map(|i| pattern[(i as usize + 2) % pattern.len()])
                    .collect::<Vec<_>>();
                let args = numeric_maps::typed_arguments(
                    &artifact,
                    &memory,
                    &[("input", data(&left), &ld), ("peer", data(&right), &rd)],
                );
                let before = contents(&args);
                let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                let mut actual = vec![None; artifact.outputs().len()];
                let mut expected = actual.clone();
                let (a, counts) =
                    observe::run(&native, &args, &mut actual, mode.execution(), &memory);
                let (b, old_counts) =
                    observe::run(&old, &args, &mut expected, mode.execution(), &memory);
                assert_eq!(
                    format!("{a:?}"),
                    format!("{b:?}"),
                    "{operator} {ld:?} {rd:?}"
                );
                // Decide whether a live destination cell is nonfinite from
                // the reference axes, before attempting to read any output.
                let extent = |a, b| if a == 1 { b } else { a };
                let invalid = (0..extent(ld[0], rd[0])).any(|r| {
                    (0..extent(ld[1], rd[1])).any(|c| {
                        let cell = |dims: [u64; 2]| ((r % dims[0]) * dims[1] + c % dims[1]) as usize;
                        let (x, y) = (left[cell(ld)], right[cell(rd)]);
                        !match operator {
                            "+" => x + y,
                            "-" => x - y,
                            "*" => x * y,
                            "/" => x / y,
                            _ => unreachable!(),
                        }.is_finite()
                    })
                });
                assert_eq!(completed(&counts), completed(&old_counts));
                if invalid {
                    assert!(a.is_err() && actual.iter().chain(&expected).all(Option::is_none));
                    let good = checked_inputs::finite_control(&artifact, &args, &memory);
                    checked_inputs::arithmetic_and_retry(
                        &artifact, &old, &native, &good, &args, &memory, |_| {},
                    );
                    drop((args, good));
                    assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
                    continue;
                }
                a.unwrap();
                assert_eq!(
                    outputs(&actual),
                    outputs(&expected),
                    "{operator} {ld:?} {rd:?}"
                );
                let aliases = actual.clone();
                let (retry, _) =
                    observe::run_restored(&native, &args, &mut actual, mode.execution(), &memory);
                retry.unwrap();
                assert_eq!(outputs(&actual), outputs(&aliases));
                assert_eq!(contents(&args), before);
                drop((actual, expected, aliases));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
                drop(args);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
            }
        }
    }
}
