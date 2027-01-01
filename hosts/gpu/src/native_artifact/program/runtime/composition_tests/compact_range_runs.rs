//! Compare the same generated program with the private range path enabled
//! and with the caller workspace forcing source-order allocation and replay.
use crate::native_artifact::abi::STATUS_ARITHMETIC;
use crate::native_artifact::{compact_runtime as runtime, program::prepare::PreparedNativeProgram};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{FuncOrDataId, Module, default_libcall_names};
use std::{ffi::c_void, mem::MaybeUninit};

type Entry = unsafe extern "C" fn(*mut c_void, *const u64, *mut u64) -> runtime::NativeStatus;

fn run(entry: Entry, heap: &mut runtime::Heap<'_>, input: &[u64]) -> (u64, u64, Vec<u64>) {
    let mut view = [u64::MAX; 6];
    // SAFETY: the test checks the packet shape before use. The borrowed
    // input and JIT module remain live, and the result is disjoint.
    let status = unsafe {
        entry(
            (heap as *mut runtime::Heap<'_>).cast(),
            input.as_ptr(),
            view.as_mut_ptr(),
        )
    };
    let mut result = vec![];
    if status.status == 0 {
        assert!(view[1] <= view[2]);
        if view[1] > 0 {
            // SAFETY: successful execution published this initialized row.
            result = unsafe { std::slice::from_raw_parts(view[0] as *const u64, view[1] as usize) }
                .to_vec();
        }
        if view[5] != 0 {
            // SAFETY: release this heap's just-published output exactly once.
            assert_eq!(
                unsafe { runtime::mech_compact_release_owner(heap, view[5] as *mut _) },
                0
            );
        }
    }
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    (status.status, status.origin, result)
}

fn check(source: &str, large: bool, cases: &[(u64, u64, u64, bool)]) {
    verify(source, large, 0, None, Tail::None, cases);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tail {
    None,
    Pointwise,
    LastUse,
    Shared,
}

fn verify(
    source: &str,
    large: bool,
    rank: u32,
    periodic: Option<u8>,
    tail: Tail,
    cases: &[(u64, u64, u64, bool)],
) {
    verify_sharing(source, Some(large), rank, periodic, tail, (0, 0), cases);
}

fn verify_sharing(
    source: &str,
    large: Option<bool>,
    rank: u32,
    periodic: Option<u8>,
    tail: Tail,
    reuse: (u64, u64),
    cases: &[(u64, u64, u64, bool)],
) {
    compile_maps(source, |entry, meta| {
        let routes = meta["range_run_maps"]
            .as_array()
            .expect("expected a native range map");
        assert_eq!(routes.len(), 1);
        if let Some(large) = large {
            assert_eq!(routes[0]["steps"].as_u64().unwrap() > 64, large);
        }
        assert!(routes[0]["code_bytes"].as_u64().unwrap() > 0);
        assert!(
            routes[0]["stack_bytes"].as_u64().unwrap()
                >= routes[0]["rolling_scratch_bytes"].as_u64().unwrap()
        );
        assert_eq!(routes[0]["shared_expressions"], reuse.0);
        assert_eq!(routes[0]["saved_vector_ops"], reuse.1);
        assert_eq!(
            routes[0]["rolling_scratch_bytes"],
            if reuse.0 == 0 { 0 } else { 65536 }
        );
        assert_eq!(
            routes[0]["periodic_dimensions"],
            serde_json::json!(periodic)
        );
        assert_eq!(
            routes[0]["pointwise"],
            matches!(tail, Tail::Pointwise | Tail::LastUse)
        );
        assert_eq!(routes[0]["reuse"], tail == Tail::LastUse);
        assert_eq!(meta["input_words"], 9);
        assert_eq!(meta["output_words"], 6);
        for &(lo, hi, width, ok) in cases {
            for sample in 0..4 {
                let n = if rank == 0 { 128 } else { width.pow(rank) };
                let mut a: Vec<_> = (0..n)
                    .map(|i| (((i * 37 % 67) as f64 - 43.) / 10.).to_bits())
                    .collect();
                a[1] = (-0.0_f64).to_bits();
                if sample == 1 {
                    a[3] = 0x7ff8_0000_0000_abcd;
                } else if sample == 2 {
                    a[0] = 0x7ff8_0000_0000_dcba;
                    a[2] = 0x7ff0_0000_0000_1234;
                    a[3] = f64::INFINITY.to_bits();
                    a[n as usize - 1] = 0xfff8_0000_0000_abcd;
                }
                if sample == 3 {
                    a[0] = f64::MAX.to_bits();
                    a[1] = f64::MAX.to_bits();
                    a[2] = (-f64::MAX).to_bits();
                }
                let original = a.clone();
                let mut input = [0u64; 9];
                for port in meta["inputs"].as_array().unwrap() {
                    let name =
                        mech_engine::decode_source_input_name(port["name"].as_str().unwrap())
                            .unwrap();
                    let offset = port["input_offset"].as_u64().unwrap() as usize;
                    match name.as_str() {
                        "data" => input[offset..offset + 6].copy_from_slice(&[
                            a.as_ptr() as u64,
                            n,
                            n,
                            1,
                            n,
                            0,
                        ]),
                        "lo" => input[offset] = lo,
                        "hi" => input[offset] = hi,
                        "width" => input[offset] = width,
                        _ => panic!("unexpected input {name}"),
                    }
                }
                let mut storage = vec![MaybeUninit::<u64>::uninit(); 4096.max(8 * n as usize)];
                let mut owners: [runtime::WorkspaceSlot; 32] =
                    std::array::from_fn(|_| Default::default());
                let bound =
                    runtime::WorkspaceRequirements::from_limits(storage.len() * 8, 32, 8).unwrap();
                let mut workspace =
                    runtime::Workspace::new(bound, &mut storage, &mut owners).unwrap();
                let reference = run(
                    entry,
                    &mut runtime::Heap::with_workspace(&mut workspace).unwrap(),
                    &input,
                );
                // Only an active checked operation can turn a valid range
                // into an arithmetic error. Unchecked copies still preserve
                // the exact payload, even for a signaling NaN.
                if ok && sample != 0 && reference.0 != 0 {
                    assert_eq!(reference.0, STATUS_ARITHMETIC);
                    assert!(reference.2.is_empty());
                } else {
                    assert_eq!(reference.0 == 0, ok, "range {lo}..{hi} width {width}");
                }
                let mut heap = runtime::Heap::new();
                let actual = run(entry, &mut heap, &input);
                assert_eq!(
                    (actual.0, actual.1, actual.2.len()),
                    (reference.0, reference.1, reference.2.len()),
                    "range {lo}..{hi} width {width}"
                );
                for (cell, (x, y)) in actual.2.iter().zip(&reference.2).enumerate() {
                    assert_eq!(
                        x, y,
                        "range {lo}..{hi} width {width} sample {sample} cell {cell}"
                    );
                }
                assert_eq!(a, original);
                let borrowed = tail == Tail::LastUse && width >= 4 && width % 2 == 0;
                if ok && hi > lo && sample == 0 {
                    assert_eq!(actual.2.len() as u64, hi - lo);
                    assert_eq!(
                        heap.counters.payload_requests,
                        if tail == Tail::Shared || (tail == Tail::LastUse && !borrowed) {
                            2
                        } else {
                            1
                        },
                        "unexpected source replay"
                    );
                }
            }
        }
    });
}

pub(super) fn compile_maps(source: &str, mut check: impl FnMut(Entry, &serde_json::Value)) {
    let catalog = mech_stdlib::source_catalog();
    for artifact in super::artifacts(source) {
        let plan = mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog)
            .unwrap();
        let prepared = PreparedNativeProgram::prepare(&artifact, &catalog, plan).unwrap();
        let mut builder = JITBuilder::with_flags(
            &[("opt_level", "speed"), ("preserve_frame_pointers", "true")],
            default_libcall_names(),
        )
        .unwrap();
        builder.symbol(
            "mech_compact_allocate",
            runtime::mech_compact_allocate as *const u8,
        );
        builder.symbol("mech_compact_free", runtime::mech_compact_free as *const u8);
        builder.symbol(
            "mech_compact_writable",
            runtime::mech_compact_writable as *const u8,
        );
        builder.symbol(
            "mech_compact_requires_source_allocations",
            runtime::mech_compact_requires_source_allocations as *const u8,
        );
        let mut module = JITModule::new(builder);
        let meta =
            crate::native_artifact::program::compact::define(
                &mut module,
                &prepared,
                false,
                crate::native_artifact::codegen::compilation_policy::PhaseBodySharing::Disabled,
                &crate::native_artifact::program::compact::profile_inputs::SelectedProfiles::new(),
                None,
            )
                .unwrap();
        let Some(FuncOrDataId::Func(id)) = module.get_name(meta["symbol"].as_str().unwrap()) else {
            panic!("missing compact entry")
        };
        module.finalize_definitions().unwrap();
        // SAFETY: verified heap ABI, with the module live for all calls.
        let entry: Entry = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
        check(entry, &meta);
    }
}

#[test]
fn compact_range_runs_preserve_wraps_shifted_windows_and_tail_bits() {
    let mut source = String::from(
        "pair(g<[f64]:1,_>, w<u64>, i<u64>) => (out<f64>) :=\n  x := i % w\n  row := i - x\n  y := row + w\n  l := (x < 1u64? | true => x + w | false => x)\n  r := (x + 1u64 >= w? | true => x + 2u64 - w | false => x + 2u64)\n  s := (g[row + l] + g[row + r]) + (g[y + l] + g[y + r])\n  out := s",
    );
    for _ in 0..55 {
        source.push_str(" + 0.125");
    }
    source.push_str(".\na := data<[f64]:1,_>\n[pair(a, width<u64>, i) | i <- lo<u64>..hi<u64>]\n");
    check(
        &source,
        true,
        &[
            (0, 43, 7, true),
            (3, 64, 16, true),
            (0, 15, 1, true),
            (1, 2, 4, true),
            (1, 12, 0, false),
            (2, 126, 8, false),
        ],
    );
}

#[test]
fn compact_range_runs_split_even_odd_and_preserve_source_failures() {
    let code = "a := data<[f64]:1,_>\nw := width<u64>\n[((i % 2u64 == 1u64)? | true => a[i / 2u64 + 1u64] | false => a[(i / 2u64) % w + 1u64] * 0.5) | i <- lo<u64>..hi<u64>]\n";
    check(
        code,
        false,
        &[
            (0, 21, 5, true),
            (1, 18, 3, true),
            (1, 2, 0, true),
            (1, 3, 0, false),
            (5, 23, 17, true),
            (0, 2, 1, true),
        ],
    );
}

#[test]
fn compact_range_runs_clip_strided_reads_overflow_and_predicate_transitions() {
    let code = "a := data<[f64]:1,_>\nw := width<u64>\n[((w <= i % 13u64)? | true => a[2u64 * i + 1u64] | false => a[(i + w) % 17u64 + 1u64]) | i <- lo<u64>..hi<u64>]\n";
    let mut cases = vec![
        (4, 16, u64::MAX - 9, false),
        (0, 8, u64::MAX - 7, true),
        (63, 65, 0, false),
        (7, 7, 1, false),
    ];
    for w in 0..=14 {
        cases.push((0, 64, w, true));
        cases.push((3, 34, w, true));
    }
    check(code, false, &cases);
}

const DIFFUSE: &str = r#"diffuse(g<[f64]:1,_>, w<u64>, i<u64>) => (out<f64>) :=
  x := i % w
  row := i - x
  area := w * w
  up := (row < w? | true => row + area - w | false => row - w)
  down := (row + w >= area? | true => row + w - area | false => row + w)
  west := (x < 1u64? | true => x + w | false => x)
  east := (x + 1u64 >= w? | true => x + 2u64 - w | false => x + 2u64)
  out := (g[row + west] + g[row + east]) - 0.25 * (g[up + x + 1u64] + g[down + x + 1u64]).
a := data<[f64]:1,_>
a - [diffuse(a, width<u64>, i) | i <- lo<u64>..hi<u64>]
"#;

#[test]
fn compact_range_runs_square_periodic_flux_and_pointwise_subtract() {
    verify(
        DIFFUSE,
        false,
        2,
        Some(2),
        Tail::Pointwise,
        &[
            (0, 4, 2, true),
            (0, 16, 4, true),
            (0, 36, 6, true),
            (0, 49, 7, true),
            (0, 64, 8, true),
            (0, 35, 6, false),
            (0, 37, 6, false),
        ],
    );
}

#[test]
fn compact_range_runs_decline_incorrect_wrap_even_if_interior_matches() {
    let code = DIFFUSE.replace("x + w |", "x + w - 1u64 |");
    verify(&code, false, 2, None, Tail::Pointwise, &[(0, 36, 6, true)]);
}

#[test]
fn compact_range_runs_cube_directed_transport_and_pointwise_add() {
    let code = r#"shifted(g<[f64]:1,_>, w<u64>, i<u64>) => (out<f64>) :=
  x := i % w
  plane := w * w
  y := i % plane - x
  z := i - y - x
  below := (z < plane? | true => z + plane * w - plane | false => z - plane)
  east := (x + 1u64 >= w? | true => x + 2u64 - w | false => x + 2u64)
  out := (g[below + y + x + 1u64] + g[z + y + east]) * 0.5 - g[i + 1u64].
a := data<[f64]:1,_>
[shifted(a, width<u64>, i) | i <- lo<u64>..hi<u64>] + a
"#;
    verify(
        code,
        false,
        3,
        Some(3),
        Tail::Pointwise,
        &[
            (0, 64, 4, true),
            (0, 125, 5, true),
            (0, 216, 6, true),
            (0, 512, 8, true),
        ],
    );
}

#[test]
fn compact_range_runs_reuse_only_an_exclusive_final_pointwise_input() {
    let code = DIFFUSE.replace("a - [diffuse", "b := 0.25 * a\nb - [diffuse");
    verify(
        &code,
        false,
        2,
        Some(2),
        Tail::LastUse,
        &[
            (0, 16, 4, true),
            (0, 36, 6, true),
            (0, 64, 8, true),
            (0, 49, 7, true),
            (0, 33, 6, false),
        ],
    );
}

#[test]
fn compact_range_runs_decline_a_shared_temporary() {
    let mut code = DIFFUSE.replace("a - [diffuse", "b := [diffuse");
    code.push_str("b + b\n");
    verify(&code, false, 2, Some(2), Tail::Shared, &[(0, 36, 6, true)]);
}

#[test]
fn compact_range_runs_failed_constant_read_preserves_borrowed_storage() {
    let code = DIFFUSE
        .replace("a - [diffuse", "b := 0.25 * a\nb - [diffuse")
        .replace("0.25 * (g[up", "g[17u64] * (g[up");
    verify(
        &code,
        false,
        2,
        Some(2),
        Tail::LastUse,
        &[(0, 16, 4, false), (0, 36, 6, true)],
    );
}

const NEIGHBORS: &str = r#"mix(g<[f64]:1,_>, w<u64>, i<u64>) => (out<f64>) :=
  x := i % w
  plane := w * w
  y := i % plane - x
  z := i - y - x
  below := (z < plane? | true => z + plane * w - plane | false => z - plane)
  above := (z + plane >= plane * w? | true => z + plane - plane * w | false => z + plane)
  north := (y < w? | true => y + plane - w | false => y - w)
  west := (x < 1u64? | true => x + w | false => x)
  east := (x + 1u64 >= w? | true => x + 2u64 - w | false => x + 2u64)
  col := x + 1u64
  low := (g[below + y + west] - g[below + y + east]) + (g[below + y + col] * g[below + north + col])
  high := (g[above + y + west] - g[above + y + east]) + (g[above + y + col] * g[above + north + col])
  mid := (g[z + y + west] - g[z + y + east]) + (g[z + y + col] * g[z + north + col])
  out := (low + mid) - high.
a := data<[f64]:1,_>
[mix(a, width<u64>, i) | i <- lo<u64>..hi<u64>]
"#;

#[test]
fn compact_range_runs_share_ordered_subtrees_in_periodic_planes() {
    verify_sharing(
        NEIGHBORS,
        None,
        3,
        Some(3),
        Tail::None,
        (1, 6),
        &[
            (0, 64, 4, true),
            (0, 125, 5, true),
            (0, 216, 6, true),
            (0, 512, 8, true),
            (0, 66u64.pow(3), 66, true),
            (2, 55, 4, true),
            (0, 65, 4, false),
        ],
    );
}

#[test]
fn compact_range_runs_repair_exceptional_pairs_after_reuse() {
    let code = NEIGHBORS.replace("[mix(a,", "b := 0.5 * a\nb - [mix(a,");
    verify_sharing(
        &code,
        None,
        3,
        Some(3),
        Tail::LastUse,
        (1, 6),
        &[
            (0, 64, 4, true),
            (0, 216, 6, true),
            (0, 512, 8, true),
            (0, 1000, 10, true),
        ],
    );
}

#[test]
fn compact_range_runs_never_reassociate_or_swap_partial_operands() {
    let high = "(g[above + y + west] - g[above + y + east]) + (g[above + y + col] * g[above + north + col])";
    for changed in [
        "(g[above + y + east] - g[above + y + west]) + (g[above + y + col] * g[above + north + col])",
        "g[above + y + west] - (g[above + y + east] - (g[above + y + col] * g[above + north + col]))",
        "(g[above + y + west] - g[above + y + east]) + (g[above + north + col] * g[above + y + col])",
    ] {
        let code = NEIGHBORS.replace(high, changed);
        verify_sharing(
            &code,
            None,
            3,
            Some(3),
            Tail::None,
            (0, 0),
            &[(0, 216, 6, true)],
        );
    }
}

#[test]
fn compact_range_runs_keep_independent_plane_expressions_and_short_bands() {
    let code=NEIGHBORS.replace("  out := (low + mid) - high.",r#"  lo2 := (g[below + north + west] + g[below + north + east]) + (g[below + y + col] - g[below + north + col])
  hi2 := (g[above + north + west] + g[above + north + east]) + (g[above + y + col] - g[above + north + col])
  out := ((low + mid) - high) + (lo2 - hi2)."#);
    verify_sharing(
        &code,
        None,
        3,
        Some(3),
        Tail::None,
        (2, 9),
        &[(0, 4u64.pow(3), 4, true), (0, 48u64.pow(3), 48, true)],
    );
}

fn input(meta: &serde_json::Value, data: &[u64], width: u64) -> Vec<u64> {
    let mut input = vec![0; meta["input_words"].as_u64().unwrap() as usize];
    for port in meta["inputs"].as_array().unwrap() {
        let name = mech_engine::decode_source_input_name(port["name"].as_str().unwrap()).unwrap();
        let off = port["input_offset"].as_u64().unwrap() as usize;
        let n = data.len() as u64;
        match name.as_str() {
            "data" => input[off..off + 6].copy_from_slice(&[data.as_ptr() as u64, n, n, 1, n, 0]),
            "width" => input[off] = width,
            _ => panic!("unknown input {name}"),
        }
    }
    input
}

// Check a one-matrix result against the same entry with source allocations
// required, including the failure origin and exact output bits.
pub(super) fn compare_matrix_entry(entry: Entry, input: &[u64], expected_status: u64) -> Vec<u64> {
    let reference = workspace_run(32768, |heap| run(entry, heap, input));
    let actual = run(entry, &mut runtime::Heap::new(), input);
    assert_eq!(reference.0, expected_status, "source origin {}", reference.1);
    assert_eq!(actual, reference);
    actual.2
}

fn workspace_run<T>(words: usize, f: impl FnOnce(&mut runtime::Heap<'_>) -> T) -> T {
    let mut storage = vec![MaybeUninit::<u64>::uninit(); words];
    let mut owners: [runtime::WorkspaceSlot; 128] = std::array::from_fn(|_| Default::default());
    let bound = runtime::WorkspaceRequirements::from_limits(words * 8, 128, 8).unwrap();
    let mut workspace = runtime::Workspace::new(bound, &mut storage, &mut owners).unwrap();
    f(&mut runtime::Heap::with_workspace(&mut workspace).unwrap())
}

#[test]
fn compact_range_runs_repeat_external_blocks_only_after_exact_comparison() {
    let source = r#"shift(g<[f64]:1,_>, d<[f64]:1,_>, w<u64>, i<u64>) => (out<f64>) :=
  x := i % w
  plane := w * w
  y := i % plane - x
  z := i - y - x
  below := (z < plane? | true => z + plane * w - plane | false => z - plane)
  east := (x + 1u64 >= w? | true => x + 2u64 - w | false => x + 2u64)
  out := d[i + 1u64] - (g[below + y + x + 1u64] + g[z + y + east]) * 0.5.
a := data<[f64]:1,_>
w := width<u64>
n := w * w * w
b := 0.25 * a
c := [shift(b, a, w, i) | i <- 0u64..n]
[shift(c, a, w, i) | i <- 0u64..n]
"#;
    compile_maps(source, |entry, meta| {
        assert_eq!(meta["output_words"], 6);
        let routes = meta["range_run_maps"].as_array().unwrap();
        assert_eq!(routes.len(), 2);
        assert!(routes.iter().all(|r| r["repeated_input"].is_number()));
        for w in [4u64, 32, 42, 48, 41] {
            const BLOCK: usize = 16384;
            let n = w.pow(3) as usize;
            let mut data = (0..n)
                .map(|i| ((i % BLOCK % 103) as f64 / 11.).to_bits())
                .collect::<Vec<_>>();
            if n >= 3 * BLOCK {
                data[3 * BLOCK - 1] = (-139.25f64).to_bits();
                data[3 * BLOCK] = (-0.0f64).to_bits();
                data[n - 1] = 7.75f64.to_bits();
            }
            for exceptional in [false, true] {
                if exceptional {
                    data[n / 2] = 0x7ff8_0000_0000_1234;
                }
                let saved = data.clone();
                let packet = input(meta, &data, w);
                let reference = workspace_run(n * 12, |heap| run(entry, heap, &packet));
                let actual = run(entry, &mut runtime::Heap::new(), &packet);
                assert_eq!(data, saved);
                if exceptional {
                    assert_eq!(reference.0, STATUS_ARITHMETIC);
                    assert_eq!(actual, reference);
                    continue;
                }
                assert_eq!(reference.0, 0);
                assert_eq!(actual.0, 0);
                assert_eq!(actual.2.len(), n);
                assert_eq!(reference.2.len(), n);
                for (i, (a, b)) in actual.2.iter().zip(&reference.2).enumerate() {
                    assert_eq!(a, b, "width {w}, cell {i}");
                }
                assert_eq!(data, saved);
            }
        }
    });
}

fn scalar_result(
    entry: Entry,
    heap: &mut runtime::Heap<'_>,
    packet: &[u64],
) -> (u64, u64, u64, u64) {
    let mut out = 0;
    // SAFETY: tests admit one scalar result and a complete live input packet.
    let status = unsafe {
        entry(
            (heap as *mut runtime::Heap<'_>).cast(),
            packet.as_ptr(),
            &mut out,
        )
    };
    let allocations = heap.counters.payload_requests;
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    (status.status, status.origin, out, allocations)
}

#[test]
fn compact_range_runs_internal_rows_keep_aliases_across_prepend_and_split() {
    let source = r#"+> sequence
prepend(x<[f64]:1,_>, y<[f64]:1,_>) => <[f64]:1,_> := [x, y].
#Build(a<[f64]:1,_>, n<u64>) => <[f64]:1,_>
  | :Next(row<[f64]:1,_>, left<u64>)
  | :Done(result<[f64]:1,_>).
#Build(a, n) -> :Next(a, n)
  :Next(row, left)
    | left > 0u64 -> {
        head := [a[left], a[left + 1u64]]
      } -> :Next(prepend(head, row), left - 1u64)
    | * -> :Done(row)
  :Done(result) => result.
xs := data<[f64]:1,_>
k := width<u64>
s := #Build(xs, k)
first := [s[i] | i <- 1u64..=k]
last := [s[i] | i <- (k + 1u64)..=sequence/length(s)]
v := #Build(last, 2u64)
((first[1u64] + s[k]) - last[1u64]) + v[5u64] + first[k] + s[1u64]
"#;
    compile_maps(source, |entry, meta| {
        assert_eq!(meta["output_words"], 1);
        let rows = &meta["internal_row_views"];
        assert!(!rows["prepend_sites"].as_array().unwrap().is_empty());
        assert_eq!(rows["slice_headers"].as_array().unwrap().len(), 2);
        let values = (0..80)
            .map(|i| ((i * 23 % 71) as f64 - 34.).to_bits())
            .collect::<Vec<_>>();
        let saved = values.clone();
        for k in [1, 2, 7, 16, 32, 80] {
            let packet = input(meta, &values, k);
            let expected = workspace_run(65536, |heap| scalar_result(entry, heap, &packet));
            let actual = scalar_result(entry, &mut runtime::Heap::new(), &packet);
            assert_eq!(
                (actual.0, actual.1, actual.2),
                (expected.0, expected.1, expected.2),
                "k={k}"
            );
            if k == 80 {
                assert_ne!(actual.0, 0);
            } else {
                assert_eq!(actual.0, 0);
                if k >= 7 {
                    assert!(actual.3 < expected.3, "{actual:?} vs {expected:?}");
                }
            }
            assert_eq!(values, saved);
        }
    });
}

fn neighboring_passes() -> String {
    let (cell, _) = NEIGHBORS.split_once("a := data").unwrap();
    format!(
        "{cell}{}",
        r#"a := data<[f64]:1,_>
w := width<u64>
u := 0.125 * a
r := [mix(u, w, i) | i <- 0u64..(w * w * w)]
v := u - [mix(r, w, i) | i <- 0u64..(w * w * w)]
t := [mix(v, w, i) | i <- 0u64..(w * w * w)]
[v, t]
"#
    )
}

#[test]
fn compact_range_runs_tile_periodic_neighbors_with_two_outputs() {
    compile_maps(&neighboring_passes(), |entry, meta| {
        let routes = meta["range_run_maps"].as_array().unwrap();
        assert_eq!(
            routes.iter().filter(|m| m["windowed"] == true).count(),
            3,
            "{routes:?}"
        );
        for w in [6u64, 64, 65, 66, 128] {
            let n = w.pow(3) as usize;
            let mut data = (0..n)
                .map(|i| (((i * 119 + i / 197) % 331) as f64 / 13. - 11.).to_bits())
                .collect::<Vec<_>>();
            for exceptional in [false, true] {
                if exceptional {
                    data[0] = 0x7ff8_0000_0000_1234;
                    data[n - 1] = 0xfff8_0000_0000_0001;
                    data[n / 2] = 0x7ff0_0000_0000_0002;
                    data[(w * 8) as usize] = f64::INFINITY.to_bits();
                    data[n - 2] = (-0.0f64).to_bits();
                }
                let original = data.clone();
                let packet = input(meta, &data, w);
                let reference = workspace_run(n * 14, |heap| run(entry, heap, &packet));
                let actual = run(entry, &mut runtime::Heap::new(), &packet);
                assert_eq!(data, original);
                if exceptional {
                    assert_eq!(reference.0, STATUS_ARITHMETIC);
                    assert_eq!(actual, reference);
                    continue;
                }
                assert_eq!(reference.0, 0);
                assert_eq!(actual.0, 0);
                assert_eq!(actual.2.len(), 2 * n);
                assert_eq!(reference.2.len(), 2 * n);
                for (i, (a, b)) in actual.2.iter().zip(&reference.2).enumerate() {
                    assert_eq!(a, b, "width {w}, cell {i}, exceptional {exceptional}");
                }
                assert_eq!(data, original);
            }
        }
    });
}

#[test]
fn compact_range_runs_pair_two_phases_with_ordered_arithmetic() {
    let source = r#"update(grid<[f64]:1,_>, span<u64>, stride<u64>, i<u64>) => (out<f64>) :=
  j := (i / (2u64 * stride)) * stride + i % stride
  back := (j % span < stride? | true => j + span - stride | false => j - stride)
  out := ((i / stride) % 2u64 == 1u64? | true => grid[j + 1u64] - 0.25 | false => (grid[back + 1u64] - grid[j + 1u64]) * 0.125).
a := data<[f64]:1,_>
d := width<u64>
span := d * 4u64
[update(a, span, d, i) | i <- lo<u64>..hi<u64>]
"#;
    let tests = &[
        (0, 256, 2, true),
        (0, 256, 4, true),
        (0, 256, 8, true),
        (0, 256, 1, true),
        (0, 256, 32, true),
        (1, 255, 8, true),
        (0, 257, 8, false),
        (0, 256, 0, false),
    ];
    check(source, false, tests);
    let unit = source.replace("span, d, i)", "span, 1u64, i)");
    check(&unit, false, &tests[..7]);
    for code in [source.to_owned(), unit] {
        compile_maps(&code, |_, meta| {
            assert_eq!(meta["range_run_maps"][0]["paired_expansion"], true);
        });
        let incorrect = code.replace("j + span - stride", "j + span - 2u64");
        compile_maps(&incorrect, |_, meta| {
            assert_ne!(meta["range_run_maps"][0]["paired_expansion"], true);
        });
    }
}

#[test]
fn compact_range_runs_keep_unfinished_or_shared_periodic_maps_separate() {
    for source in [
        neighboring_passes().replace("[v, t]", "[r, t]"),
        neighboring_passes().replace("[v, t]", "[u, t]"),
        neighboring_passes().replace(
            "t := [mix(v, w, i) | i <- 0u64",
            "t := [mix(v, w, i) | i <- 1u64",
        ),
        neighboring_passes().replace(
            "out := (low + mid) - high.",
            "out := (low + mid) - high + g[1u64].",
        ),
        neighboring_passes().replace("w * w * w", "w * w + w"),
    ] {
        compile_maps(&source, |_, meta| {
            let maps = meta["range_run_maps"].as_array().unwrap();
            assert!(maps.iter().all(|r| r["windowed"] != true), "{maps:?}");
        });
    }
}

#[test]
fn compact_range_runs_share_overlapping_stride_two_reads() {
    let code = r#"blend(g<[f64]:1,_>, w<u64>, i<u64>) => (out<f64>) :=
  left := (i % 64u64) * 2u64 + 1u64
  out := g[left + 1u64] - (g[left] * g[left + w]).
a := data<[f64]:1,_>
[blend(a, width<u64>, i) | i <- lo<u64>..hi<u64>]
"#;
    let mut cases = vec![
        (0, 63, 2, true),
        (0, 64, 2, false),
        (4, 64, 1, true),
        (2, 63, 3, true),
        (0, 60, 7, true),
        (0, 64, u64::MAX, false),
        (64, 127, 2, true),
    ];
    // Short runs, all three tail lengths, repeated addresses, and
    // nonadjacent reads of the same matrix with an identical stride.
    for n in 1..=17 {
        for delta in [0, 1, 2, 3, 9] {
            cases.push((0, n, delta, true));
            cases.push((7, 7 + n, delta, true));
        }
    }
    check(code, false, &cases);
    let aligned = code.replace("2u64 + 1u64", "2u64 + 2u64");
    // Word 128 is exactly the last lane of a complete group.
    check(&aligned, false, &[(3, 63, 2, true), (3, 64, 2, false)]);
    compile_maps(code, |_, meta| {
        assert_eq!(
            meta["range_run_maps"][0]["overlapping_reads"],
            cfg!(all(target_arch = "aarch64", target_endian = "little"))
        );
    });
}

#[test]
fn compact_range_runs_reconstruct_center_pairs_across_a_periodic_seam() {
    // Either direction can occur first in a source expression. The
    // left-only case still carries a pair into the next iteration.
    for cell in [
        "g[row + west] - g[i + 1u64]",
        "g[i + 1u64] - g[row + east]",
        "g[row + east] * (g[i + 1u64] - g[row + west])",
    ] {
        let source = DIFFUSE.replace("(g[row + west] + g[row + east])", &format!("({cell})"));
        verify(
            &source,
            false,
            2,
            Some(2),
            Tail::Pointwise,
            &[
                (0, 16, 4, true),
                (0, 36, 6, true),
                (0, 64, 8, true),
                (0, 100, 10, true),
            ],
        );
    }
}

const TWO_EXPANSIONS: &str = r#"update(grid<[f64]:1,_>, span<u64>, stride<u64>, i<u64>) => (out<f64>) :=
  j := (i / (2u64 * stride)) * stride + i % stride
  back := (j % span < stride? | true => j + span - stride | false => j - stride)
  out := ((i / stride) % 2u64 == 1u64? | true => grid[j + 1u64] - 0.25 | false => (grid[back + 1u64] - grid[j + 1u64]) * 0.125).
expand(grid<[f64]:1,_>, extent<u64>, step<u64>) => (out<[f64]:1,_>) :=
  period := extent * step
  out := [update(grid, period, step, i) | i <- 0u64..(sequence/length(grid) * 2u64)].
a := data<[f64]:1,_>
n := width<u64>
m := expanded<u64>
h := depth<u64>
p := peer<[f64]:1,_>
r := expand(a, m / 2u64, n)
v := p - expand(r, h, n * m)
v
"#;

#[test]
fn compact_range_runs_fuse_adjacent_expansions_on_rectangular_inputs() {
    compile_maps(TWO_EXPANSIONS, |entry, meta| {
        let routes = meta["range_run_maps"].as_array().unwrap();
        let chain = &routes[0]["expansion_chain"];
        assert_eq!(
            chain,
            &serde_json::json!([routes[0]["header"], routes[1]["header"]]),
            "{routes:?}"
        );
        assert_eq!(meta["output_words"], 6);
        for (w, rows, depth, extra) in [
            (2u64, 2u64, 1u64, 0),
            (6, 10, 3, 0),
            (8, 4, 7, 0),
            (3, 8, 4, 0),
            (6, 7, 4, 0),
            (4, 4, 2, 1),
        ] {
            let n = (w * (rows / 2) * depth) as usize + extra;
            let mut data = (0..n)
                .map(|i| (((i * 17 + 1) % 67) as f64 / 7. - 4.).to_bits())
                .collect::<Vec<_>>();
            data[0] = (-0.0f64).to_bits();
            for exceptional in [false, true] {
                if exceptional {
                    data[0] = 0x7ff8_0000_0000_1234;
                    data[n / 2] = 0x7ff0_0000_0000_0002;
                    data[n - 1] = 0xfff8_0000_0000_0001;
                }
                let original = data.clone();
                let peer = (0..4 * n)
                    .map(|i| ((i % 19) as f64 / 3.25 - 2.).to_bits())
                    .collect::<Vec<_>>();
                let mut packet = vec![0; meta["input_words"].as_u64().unwrap() as usize];
                for port in meta["inputs"].as_array().unwrap() {
                    let name =
                        mech_engine::decode_source_input_name(port["name"].as_str().unwrap())
                            .unwrap();
                    let off = port["input_offset"].as_u64().unwrap() as usize;
                    let n = data.len() as u64;
                    match name.as_str() {
                        "data" => packet[off..off + 6].copy_from_slice(&[
                            data.as_ptr() as u64,
                            n,
                            n,
                            1,
                            n,
                            0,
                        ]),
                        "peer" => packet[off..off + 6].copy_from_slice(&[
                            peer.as_ptr() as u64,
                            4 * n,
                            4 * n,
                            1,
                            4 * n,
                            0,
                        ]),
                        "width" => packet[off] = w,
                        "expanded" => packet[off] = rows,
                        "depth" => packet[off] = depth,
                        _ => panic!("unknown input {name}"),
                    }
                }
                let reference = workspace_run(4096 + n * 32, |heap| run(entry, heap, &packet));
                let mut heap = runtime::Heap::new();
                let actual = run(entry, &mut heap, &packet);
                if rows % 2 == 0 && extra == 0 {
                    assert_eq!(reference.0, if exceptional { STATUS_ARITHMETIC } else { 0 });
                    assert_eq!(reference.2.len(), if exceptional { 0 } else { 4 * n });
                }
                assert_eq!(
                    actual, reference,
                    "{w} x {rows} x {depth}, exceptional {exceptional}"
                );
                assert_eq!(data, original);
                // A single allocation proves that the intermediate was
                // omitted. An exceptional word or a failed shape guard
                // needs the ordinary maps for these successful cases.
                if actual.0 == 0 {
                    let fused = w % 2 == 0 && rows % 2 == 0 && extra == 0 && !exceptional;
                    assert_eq!(heap.counters.payload_requests == 1, fused);
                }
            }
        }
    });
}

#[test]
fn compact_range_runs_keep_shared_expansion_and_wrong_wrap_separate() {
    for code in [
        TWO_EXPANSIONS.replace("\nv\n", "\n[v, r]\n"),
        TWO_EXPANSIONS.replace("j + span - stride", "j + span - 2u64"),
    ] {
        compile_maps(&code, |_, meta| {
            assert!(
                meta["range_run_maps"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|r| r.get("expansion_chain").is_none())
            );
        });
    }
}

#[test]
fn compact_range_runs_cannot_hide_checked_overflow_in_a_divisor() {
    let source = "g := data<[f64]:1,_>\nw := width<u64>\n[1.0 / (g[i % w + 1u64] * g[i % w + 1u64]) | i <- 0u64..w]\n";
    compile_maps(source, |entry, meta| {
        // The private run mask covers the pushed value only. Unlike the
        // affine kernel, it cannot observe the checked denominator.
        assert!(meta["range_run_maps"].as_array().is_none_or(Vec::is_empty));
        for last in [2.0_f64, f64::MAX] {
            let data = [1.0_f64.to_bits(), 2.0_f64.to_bits(), last.to_bits()];
            let packet = input(meta, &data, 3);
            let reference = workspace_run(4096, |heap| run(entry, heap, &packet));
            let actual = run(entry, &mut runtime::Heap::new(), &packet);
            assert_eq!(actual, reference);
            if last == f64::MAX {
                assert_eq!(actual.0, STATUS_ARITHMETIC);
                assert!(actual.2.is_empty());
            } else {
                assert_eq!(actual.0, 0);
                assert_eq!(actual.2, [1.0_f64.to_bits(), 0.25_f64.to_bits(), 0.25_f64.to_bits()]);
            }
        }
    });
}

#[test]
fn compact_range_runs_check_all_windows_before_reusing_the_first_input() {
    compile_maps(&neighboring_passes(), |entry, meta| {
        let routes = meta["range_run_maps"].as_array().unwrap();
        assert_eq!(routes.iter().filter(|m| m["windowed"] == true).count(), 3);
        let w = 66u64;
        let n = w.pow(3) as usize;
        // For uniform input each mix squares its value. The first two
        // maps are finite. Only the third square can overflow here.
        for power in [80, 140] {
            let word = 2.0_f64.powi(power).to_bits();
            let data = vec![word; n];
            let packet = input(meta, &data, w);
            let reference = workspace_run(n * 14, |heap| run(entry, heap, &packet));
            let actual = run(entry, &mut runtime::Heap::new(), &packet);
            assert_eq!((actual.0, actual.1), (reference.0, reference.1));
            assert_eq!(actual.2, reference.2);
            assert!(data.iter().all(|&v| v == word));
            assert_eq!(actual.0, if power == 140 { STATUS_ARITHMETIC } else { 0 });
        }
    });
}
