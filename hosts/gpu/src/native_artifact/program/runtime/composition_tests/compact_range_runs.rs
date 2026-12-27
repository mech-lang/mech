//! Compare the same generated program with the private range path enabled
//! and with the caller workspace forcing source-order allocation and replay.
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
    let catalog = mech_stdlib::source_catalog();
    for artifact in super::artifacts(source) {
        let plan = mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog)
            .unwrap();
        let prepared = PreparedNativeProgram::prepare(&artifact, &catalog, plan).unwrap();
        let mut builder =
            JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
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
            crate::native_artifact::program::compact::define(&mut module, &prepared, false, false)
                .unwrap();
        let routes = meta["range_run_maps"]
            .as_array()
            .expect("expected a native range map");
        assert_eq!(routes.len(), 1);
        assert_eq!(routes[0]["steps"].as_u64().unwrap() > 64, large);
        assert_eq!(meta["input_words"], 9);
        assert_eq!(meta["output_words"], 6);
        let Some(FuncOrDataId::Func(id)) = module.get_name(meta["symbol"].as_str().unwrap()) else {
            panic!("missing compact entry")
        };
        module.finalize_definitions().unwrap();
        // SAFETY: verified heap ABI, with the module live for all calls.
        let entry: Entry = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
        for &(lo, hi, width, ok) in cases {
            for nonfinite in [false, true] {
                let mut a: Vec<_> = (0..128)
                    .map(|i| (((i * 37 % 67) as f64 - 43.) / 10.).to_bits())
                    .collect();
                if nonfinite {
                    a[3] = 0x7ff8_0000_0000_abcd;
                }
                let mut input = [0u64; 9];
                for port in meta["inputs"].as_array().unwrap() {
                    let name =
                        mech_engine::decode_source_input_name(port["name"].as_str().unwrap())
                            .unwrap();
                    let offset = port["input_offset"].as_u64().unwrap() as usize;
                    match name.as_str() {
                        "data" => input[offset..offset + 6].copy_from_slice(&[
                            a.as_ptr() as u64,
                            128,
                            128,
                            1,
                            128,
                            0,
                        ]),
                        "lo" => input[offset] = lo,
                        "hi" => input[offset] = hi,
                        "width" => input[offset] = width,
                        _ => panic!("unexpected input {name}"),
                    }
                }
                let mut storage = [MaybeUninit::<u64>::uninit(); 1024];
                let mut owners: [runtime::WorkspaceSlot; 32] =
                    std::array::from_fn(|_| Default::default());
                let bound = runtime::WorkspaceRequirements::from_limits(8192, 32, 8).unwrap();
                let mut workspace =
                    runtime::Workspace::new(bound, &mut storage, &mut owners).unwrap();
                let reference = run(
                    entry,
                    &mut runtime::Heap::with_workspace(&mut workspace).unwrap(),
                    &input,
                );
                assert_eq!(reference.0 == 0, ok, "range {lo}..{hi} width {width}");
                let mut heap = runtime::Heap::new();
                let actual = run(entry, &mut heap, &input);
                assert_eq!(actual, reference, "range {lo}..{hi} width {width}");
                if ok && !nonfinite && hi > lo {
                    assert_eq!(actual.2.len() as u64, hi - lo);
                    assert_eq!(
                        heap.counters.payload_requests, 1,
                        "unexpected source replay"
                    );
                }
            }
        }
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
