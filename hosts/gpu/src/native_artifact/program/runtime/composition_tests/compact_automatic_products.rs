use crate::native_artifact::{
    NativeCompilerConfiguration, emit_compact_closed_object_with_configuration_for_diagnostic,
};

#[test]
fn compact_automatic_products_share_arithmetic_and_plan_only_private_intermediates() {
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    let product = "a := A<[f64]>\nb := B<[f64]>\nc := C<[f64]>\nd := D<[f64]>\n";
    for (program, operations, slots) in [
        (format!("{product}a ** b\n"), 1, 0),
        (format!("{product}e := a ** b\nf := c ** d\ne ** f\n"), 3, 2),
        (
            format!("{product}e := a ** b\nf := e ** c\ng := f ** d\ng ** b\n"),
            4,
            2,
        ),
    ] {
        for image in super::artifacts(&program) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &image, &catalog, &config, false, None,
            )
            .unwrap();
            let route = &meta["automatic_matrix_storage"];
            assert_eq!(route["selected"], true);
            assert_eq!(route["plan"]["scratch_slots"], slots);
            let steps = route["plan"]["steps"].as_array().unwrap();
            assert_eq!(steps.len(), operations);
            let last = steps.last().unwrap();
            assert_eq!(last["storage"], "result");
            assert!(
                steps[..steps.len() - 1]
                    .iter()
                    .all(|s| s["storage"]["scratch_slot"].as_u64().is_some())
            );
            if operations == 4 {
                assert_eq!(steps[0]["storage"], steps[2]["storage"]);
                assert_ne!(steps[0]["storage"], steps[1]["storage"]);
            }
            assert_eq!(route["arithmetic"]["symbol"], "mech_compact_f64_products");
            assert_eq!(route["ordinary_entry"]["symbol"], meta["symbol"]);
            assert_eq!(route["direct_entry"]["symbol"], "mech_compact_f64_into_v1");
        }
    }
}

use crate::native_artifact::{compact_runtime as runtime, program::prepare::PreparedNativeProgram};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{FuncOrDataId, Module, default_libcall_names};
use std::{ffi::c_void, mem::MaybeUninit};

type Direct = unsafe extern "C" fn(*const u64, *mut f64, u64) -> runtime::NativeStatus;
type Owned = unsafe extern "C" fn(*mut c_void, *const u64, *mut u64) -> runtime::NativeStatus;

fn test_module() -> JITModule {
    let mut builder = JITBuilder::with_flags(
        &[
            ("opt_level", "speed"),
            ("preserve_frame_pointers", "true"),
            ("unwind_info", "true"),
        ],
        default_libcall_names(),
    )
    .unwrap();
    // The selected storage plan can call any of the paired, owned or
    // borrowed product entry points. Register the actual compact runtime
    // exports, including when the host executable hides its symbols.
    macro_rules! register {
        ($($name:ident),+ $(,)?) => {
            $(builder.symbol(stringify!($name), runtime::$name as *const u8);)+
        };
    }
    register!(
        mech_compact_allocate,
        mech_compact_allocate_f64_output_pair,
        mech_compact_allocate_inline_f64_output_pair,
        mech_compact_allocate_owned_inline_f64_output_pair,
        mech_compact_free,
        mech_compact_release_nullable,
        mech_compact_release_owner,
        mech_compact_requires_source_allocations,
        mech_compact_writable,
    );
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        builder.symbol(
            "mech_compact_allocate_backing",
            runtime::mech_compact_allocate_backing as *const u8,
        );
        builder.symbol(
            "mech_compact_allocate_reusable_backing",
            runtime::mech_compact_allocate_reusable_backing as *const u8,
        );
        builder.symbol(
            "mech_compact_writable_scalar_backing",
            runtime::mech_compact_writable_scalar_backing as *const u8,
        );
        builder.symbol(
            "mech_compact_allocate_owned_row_product_output",
            runtime::mech_compact_allocate_owned_row_product_output as *const u8,
        );
    }
    // These single-output helpers only exist for the Apple Silicon plan.
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    register!(
        mech_compact_allocate_checked_inline_f64_output,
        mech_compact_allocate_exact_borrowed_product_output,
        mech_compact_allocate_owned_dense_product_output,
        mech_compact_allocate_owned_inline_f64_output,
        mech_compact_allocate_owned_row_product_output,
        mech_compact_writable_inline_f64,
    );
    JITModule::new(builder)
}

fn packet(ports: [usize; 6], shapes: [[usize; 2]; 6]) -> ([u64; 36], [Vec<f64>; 6]) {
    let mut words = [0; 36];
    let cells = std::array::from_fn(|i| {
        let [rows, columns] = shapes[i];
        let cells = vec![i as f64 + 1.; rows * columns];
        let at = ports[i];
        words[at..at + 6].copy_from_slice(&[
            cells.as_ptr() as u64,
            cells.len() as u64,
            cells.len() as u64,
            rows as u64,
            columns as u64,
            0,
        ]);
        cells
    });
    (words, cells)
}

fn direct_refusals(call: Direct, ports: [usize; 6], sites: [u64; 4]) {
    let (words, mut cells) = packet(ports, [[1, 1]; 6]);
    let before = cells[5].clone();
    // SAFETY: the full initialized destination aliases the unused port Z.
    let status = unsafe { call(words.as_ptr(), cells[5].as_mut_ptr(), 1) };
    assert_eq!((status.status, status.origin), (runtime::INVALID, sites[3]));
    assert_eq!(cells[5], before);
    let mut ordinary = [0.];
    // SAFETY: all spans remain live and the new destination is disjoint.
    assert_eq!(
        unsafe { call(words.as_ptr(), ordinary.as_mut_ptr(), 1) }.status,
        0
    );
    assert_eq!(ordinary, [120.]);

    // Color sequence is [0, 1, 0]. In the first case color 0 is too large
    // immediately, in the second only its later growth crosses the limit.
    for (shapes, site, count) in [
        (
            [[1, 1], [1, 1025], [1025, 1], [1, 1], [1, 1], [1, 1]],
            sites[0],
            1,
        ),
        (
            [[400, 1], [1, 1], [1, 1], [1, 2], [2, 1], [1, 1]],
            sites[2],
            400,
        ),
    ] {
        let (words, _live_cells) = packet(ports, shapes);
        let mut result = vec![-37.; count];
        // SAFETY: the packet and all input and output spans are live and sized.
        let status = unsafe { call(words.as_ptr(), result.as_mut_ptr(), count as u64) };
        assert_eq!((status.status, status.origin), (0x19303, site));
        assert!(result.iter().all(|&value| value == -37.));
    }
}

fn owned_denials(call: Owned, ports: [usize; 6], sites: [u64; 4]) -> Vec<(u64, u64, u64)> {
    let (inputs, _live_cells) = packet(ports, [[1, 1], [1, 1], [1, 2], [2, 2], [2, 4], [1, 1]]);
    let mut observed = Vec::new();
    // Intermediates have 1, 2, and 2 cells. The result needs four.
    for available in 0..=2 {
        let mut bound = runtime::WorkspaceRequirements::default();
        for &count in &[1, 2][..available] {
            bound.require_f64_matrix(1, count).unwrap();
        }
        let mut words = [MaybeUninit::<u64>::uninit(); 3];
        let mut owners: [runtime::WorkspaceSlot; 2] = std::array::from_fn(|_| Default::default());
        let mut workspace = runtime::Workspace::new(bound, &mut words, &mut owners).unwrap();
        let mut heap = runtime::Heap::with_workspace(&mut workspace).unwrap();
        for _ in 0..2 {
            let mut result = [u64::MAX; 6];
            let requests = heap.counters.payload_requests;
            // SAFETY: exclusive live heap, full input packet and disjoint result descriptor.
            let status = unsafe {
                call(
                    (&mut heap as *mut runtime::Heap<'_>).cast(),
                    inputs.as_ptr(),
                    result.as_mut_ptr(),
                )
            };
            assert_eq!(
                (status.status, status.origin),
                (runtime::ALLOCATION, sites[available])
            );
            assert_eq!(result, [u64::MAX; 6]);
            let issued = heap.counters.payload_requests - requests;
            assert_eq!(issued, available as u64);
            observed.push((status.status, status.origin, issued));
            heap.discard_private();
            assert_eq!(heap.counters.live_payload_bytes, 0);
            heap.reset_workspace().unwrap();
        }
    }
    observed
}

#[test]
fn compact_automatic_products_reject_unused_aliases_and_preserve_first_failure() {
    let catalog = mech_stdlib::source_catalog();
    let source = "unused := Z<[f64]>\nu := A<[f64]> ** B<[f64]>\nv := u ** C<[f64]>\nw := v ** D<[f64]>\nw ** E<[f64]>\n";
    for artifact in super::artifacts(source) {
        let plan = mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog)
            .unwrap();
        let prepared = PreparedNativeProgram::prepare(&artifact, &catalog, plan).unwrap();
        let mut module = test_module();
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
        module.finalize_definitions().unwrap();
        let symbol = |name| {
            let Some(FuncOrDataId::Func(id)) = module.get_name(name) else {
                panic!("missing compact entry {name}");
            };
            module.get_finalized_function(id)
        };
        let route = &meta["automatic_matrix_storage"];
        let steps = route["plan"]["steps"].as_array().unwrap();
        assert_eq!(steps.len(), 4);
        assert_eq!(steps[0]["storage"], steps[2]["storage"]);
        let sites = std::array::from_fn(|i| steps[i]["site"].as_u64().unwrap());
        let mut ports = [usize::MAX; 6];
        for row in meta["inputs"].as_array().unwrap() {
            let name =
                mech_engine::decode_source_input_name(row["name"].as_str().unwrap()).unwrap();
            let i = ["A", "B", "C", "D", "E", "Z"]
                .iter()
                .position(|&n| n == name)
                .unwrap();
            ports[i] = row["input_offset"].as_u64().unwrap() as usize;
        }
        assert_eq!(meta["input_words"], 36);
        // SAFETY: each name is emitted by this module under its typed entry ABI.
        // The module and all backing storage remain live across the synchronous calls.
        let direct: Direct = unsafe {
            std::mem::transmute(symbol(route["direct_entry"]["symbol"].as_str().unwrap()))
        };
        let normal: Owned =
            unsafe { std::mem::transmute(symbol(meta["symbol"].as_str().unwrap())) };
        let fallback: Owned = unsafe {
            std::mem::transmute(symbol(
                route["dynamic_fallback"]["symbol"].as_str().unwrap(),
            ))
        };
        direct_refusals(direct, ports, sites);
        assert_eq!(
            owned_denials(normal, ports, sites),
            owned_denials(fallback, ports, sites)
        );
    }
}

fn check_nonfinite_product(normal: Owned, ordinary: Owned, direct: Direct, packet: &[u64], count: usize) {
    let refuse = |call: Owned| {
        let mut heap = runtime::Heap::new();
        let mut view = [u64::MAX; 6];
        // SAFETY: all inputs are initialized. Only this call can publish the view.
        let result = unsafe { call((&mut heap as *mut runtime::Heap).cast(), packet.as_ptr(), view.as_mut_ptr()) };
        assert_eq!(result.status, crate::native_artifact::abi::STATUS_ARITHMETIC);
        assert_eq!(view, [u64::MAX; 6]);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        (result.origin, heap.counters.payload_requests)
    };
    assert_eq!(refuse(normal), refuse(ordinary));
    let mut dst = vec![u64::MAX; count + 2];
    // SAFETY: the private destination includes two surrounding canaries.
    let status = unsafe { direct(packet.as_ptr(), dst.as_mut_ptr().add(1).cast(), count as u64) };
    assert_eq!(status.status, crate::native_artifact::program::codegen::numeric_minimal::UNSUPPORTED);
    assert!(dst.iter().all(|&v| v == u64::MAX));
}

fn run_epilogue_owned(call: Owned, inputs: &[u64]) -> (Vec<u64>, u64) {
    let mut heap = runtime::Heap::new();
    let mut view = [u64::MAX; 6];
    // SAFETY: full initialized packet, exclusive live heap and separate output view.
    let result = unsafe {
        call(
            (&mut heap as *mut runtime::Heap).cast(),
            inputs.as_ptr(),
            view.as_mut_ptr(),
        )
    };
    assert_eq!(result.status, 0);
    let cells = if view[1] == 0 {
        Vec::new()
    } else {
        // SAFETY: a successful compact call returns an initialized owned F64 span.
        unsafe { std::slice::from_raw_parts(view[0] as *const u64, view[1] as usize) }.to_vec()
    };
    let requests = heap.counters.payload_requests;
    if view[5] != 0 {
        // SAFETY: the result owner was just produced by this heap.
        assert_eq!(
            unsafe { runtime::mech_compact_release_owner(&mut heap, view[5] as *mut _) },
            0
        );
    }
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    (cells, requests)
}

#[test]
fn compact_product_epilogue_checks_shapes_and_matches_dynamic_bits() {
    use std::collections::BTreeMap;
    let source =
        "a := A<[f64]>\nb := B<[f64]>\nc := C<[f64]>\nscale<f64> * (a ** b) + weight<f64> * c\n";
    let catalog = mech_stdlib::source_catalog();
    for artifact in super::artifacts(source) {
        let plan = mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog)
            .unwrap();
        let prepared = PreparedNativeProgram::prepare(&artifact, &catalog, plan).unwrap();
        let mut module = test_module();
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
        let route = &meta["automatic_matrix_storage"];
        assert_eq!(route["selected"], true);
        assert_eq!(route["plan"]["scratch_slots"], 0);
        assert_eq!(route["plan"]["fixed_scratch_bytes"], 0);
        let steps = route["plan"]["steps"].as_array().unwrap();
        assert_eq!(steps.len(), 4);
        assert!(
            steps[..3]
                .iter()
                .all(|s| s["storage"] == "scalar or independent SIMD lanes")
        );
        assert_eq!(steps[3]["storage"], "result");
        let last = steps[3]["site"].as_u64().unwrap();
        module.finalize_definitions().unwrap();
        let symbol = |name| {
            let Some(FuncOrDataId::Func(id)) = module.get_name(name) else {
                panic!("missing {name}")
            };
            module.get_finalized_function(id)
        };
        // SAFETY: all three typed ABIs refer to the live module and their declared signatures.
        let direct: Direct = unsafe { std::mem::transmute(symbol("mech_compact_f64_into_v1")) };
        let normal: Owned =
            unsafe { std::mem::transmute(symbol(meta["symbol"].as_str().unwrap())) };
        let dynamic: Owned = unsafe {
            std::mem::transmute(symbol(
                route["dynamic_fallback"]["symbol"].as_str().unwrap(),
            ))
        };
        let ports: BTreeMap<_, _> = meta["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                (
                    mech_engine::decode_source_input_name(row["name"].as_str().unwrap()).unwrap(),
                    row["input_offset"].as_u64().unwrap() as usize,
                )
            })
            .collect();
        for (rows, k, columns) in [(1, 1, 1), (3, 2, 3), (4, 3, 4), (5, 0, 3), (0, 2, 1)] {
            for special in [false, true] {
                let words = [
                    0x8000000000000000,
                    0x7ff0000000000000,
                    0xfff0000000000000,
                    0x7ff8000000000042,
                    0x7ff80000000000b5,
                ];
                let make = |count: usize, offset: usize| {
                    (0..count)
                        .map(|i| {
                            if special {
                                words[(i + offset) % words.len()]
                            } else {
                                ((i as f64 - 2.5) * (offset as f64 + 0.25)).to_bits()
                            }
                        })
                        .collect::<Vec<_>>()
                };
                let a = make(rows * k, 0);
                let b = make(k * columns, 1);
                let c = make(rows * columns, 2);
                let mut packet = vec![0; meta["input_words"].as_u64().unwrap() as usize];
                for (name, m, n, cells) in [
                    ("A", rows, k, &a),
                    ("B", k, columns, &b),
                    ("C", rows, columns, &c),
                ] {
                    let at = ports[name];
                    packet[at..at + 6].copy_from_slice(&[
                        cells.as_ptr() as u64,
                        cells.len() as u64,
                        cells.len() as u64,
                        m as u64,
                        n as u64,
                        0,
                    ]);
                }
                packet[ports["scale"]] = if special {
                    (-0.0f64).to_bits()
                } else {
                    (-0.75f64).to_bits()
                };
                packet[ports["weight"]] = if special {
                    (-1.0f64).to_bits()
                } else {
                    1.5f64.to_bits()
                };
                if special && rows * columns != 0 {
                    check_nonfinite_product(normal, dynamic, direct, &packet, rows * columns);
                    continue;
                }
                let (original, old_requests) = run_epilogue_owned(dynamic, &packet);
                let (fused, new_requests) = run_epilogue_owned(normal, &packet);
                assert_eq!(fused, original);
                if !fused.is_empty() {
                    assert_eq!(new_requests, 1);
                    assert!(old_requests > new_requests);
                }
                let mut result = vec![u64::MAX; rows * columns + 2];
                let destination = result[1..].as_mut_ptr().cast::<f64>();
                if special {
                    // An empty output can leave a non-finite input unused.
                    // The owned entry replays it, the direct entry declines.
                    assert_eq!(rows * columns, 0);
                    assert_eq!(unsafe { direct(packet.as_ptr(), destination, 0) }.status, 0x19303);
                    assert_eq!(result, [u64::MAX; 2]);
                    continue;
                }
                // SAFETY: the destination has a distinct initialized span between two canaries.
                assert_eq!(
                    unsafe { direct(packet.as_ptr(), destination, (rows * columns) as u64) }.status,
                    0
                );
                assert_eq!(&result[1..result.len() - 1], &original);
                assert_eq!([result[0], *result.last().unwrap()], [u64::MAX; 2]);
                if rows == 3 && !special {
                    // Denying the only physical allocation must replay ordinary
                    // execution and report its earliest failing source site.
                    for call in [normal, dynamic] {
                        let mut words = [];
                        let mut slots = [];
                        let mut workspace =
                            runtime::Workspace::new(Default::default(), &mut words, &mut slots)
                                .unwrap();
                        let mut heap = runtime::Heap::with_workspace(&mut workspace).unwrap();
                        let mut out = [u64::MAX; 6];
                        for _ in 0..2 {
                            let denied = unsafe {
                                call(
                                    (&mut heap as *mut runtime::Heap).cast(),
                                    packet.as_ptr(),
                                    out.as_mut_ptr(),
                                )
                            };
                            assert_eq!(
                                (denied.status, denied.origin),
                                (runtime::ALLOCATION, steps[0]["site"].as_u64().unwrap())
                            );
                            assert_eq!(out, [u64::MAX; 6]);
                            heap.discard_private();
                            assert_eq!(heap.counters.live_payload_bytes, 0);
                            heap.reset_workspace().unwrap();
                        }
                    }
                    let (at, cap) = (ports["C"], (rows * columns) as u64);
                    // SAFETY: overlapping spans are live. The destination must be rejected before any store.
                    let mut aliased = c.clone();
                    packet[at] = aliased.as_ptr() as u64;
                    let status =
                        unsafe { direct(packet.as_ptr(), aliased.as_mut_ptr().cast(), cap) };
                    assert_eq!((status.status, status.origin), (runtime::INVALID, last));
                    assert_eq!(aliased, c);
                    packet[at] = c.as_ptr() as u64;
                    result.fill(u64::MAX);
                    let denied = unsafe { direct(packet.as_ptr(), destination, cap - 1) };
                    assert_eq!((denied.status, denied.origin), (runtime::INVALID, last));
                    // A valid singleton-row matrix needs source broadcasting in the dynamic path.
                    packet[at + 1] = columns as u64;
                    packet[at + 3] = 1;
                    let broadcast = unsafe { direct(packet.as_ptr(), destination, cap) };
                    assert_eq!((broadcast.status, broadcast.origin), (0x19303, last));
                    assert!(result.iter().all(|&v| v == u64::MAX));
                    assert_eq!(
                        run_epilogue_owned(normal, &packet),
                        run_epilogue_owned(dynamic, &packet)
                    );
                }
            }
        }
    }
}

#[test]
fn compact_product_epilogue_refuses_shared_intermediates_and_extra_products() {
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    for body in ["p + p", "p + (c ** d)"] {
        let source = format!(
            "a := A<[f64]>\nb := B<[f64]>\nc := C<[f64]>\nd := D<[f64]>\np := a ** b\n{body}\n"
        );
        for image in super::artifacts(&source) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &image, &catalog, &config, false, None,
            )
            .unwrap();
            assert_eq!(meta["automatic_matrix_storage"]["selected"], false);
        }
    }
}

fn check_epilogue_packet_edges(direct: Direct, normal: Owned, sites: [u64; 2]) {
    let matrices = [[1.0f64; 9]; 4];
    let guard = u64::MAX;
    // A 25-word input packet with room for a complete result on each side.
    let mut bank = [guard; 33];
    for (i, cells) in matrices.iter().enumerate() {
        let start = 4 + i * 6;
        bank[start..start + 6].copy_from_slice(&[cells.as_ptr() as u64, 4, 9, 2, 2, 0]);
    }
    bank[28] = 17.0_f64.to_bits();
    let prior = bank;
    // SAFETY: the four output cells are physically present in the same bank.
    // The first overlaps the packet's trailing unused scalar and must be rejected.
    let base = bank.as_mut_ptr();
    let status = unsafe { direct(base.add(4), base.add(28).cast(), 4) };
    assert_eq!((status.status, status.origin), (runtime::INVALID, sites[1]));
    assert_eq!(bank, prior);
    for start in [0, 29] {
        // SAFETY: the destination exactly precedes or follows the packet. Each
        // of the four external matrices is disjoint from the entire bank.
        let base = bank.as_mut_ptr();
        let status = unsafe { direct(base.add(4), base.add(start).cast(), 4) };
        assert_eq!(status.status, 0);
        assert_eq!(bank[start..start + 4], [4.0_f64.to_bits(); 4]);
        assert_eq!(bank[4..29], prior[4..29]);
    }

    // C is a valid 1x2 row broadcast at the first sum. D is an incompatible
    // 3x3 at the next sum. Both buffers physically hold all declared cells.
    let c = 4 + 2 * 6;
    bank[c + 1] = 2;
    bank[c + 3] = 1;
    let d = 4 + 3 * 6;
    bank[d + 1] = 9;
    bank[d + 3] = 3;
    bank[d + 4] = 3;
    let mut output = [guard; 6];
    let input = bank[4..29].as_ptr();
    // SAFETY: the initialized inputs and the disjoint output stay live during each call.
    let first = unsafe { direct(input, output.as_mut_ptr().cast(), 4) };
    assert_eq!((first.status, first.origin), (0x19303, sites[0]));
    assert_eq!(output, [guard; 6]);
    let mut heap = runtime::Heap::new();
    let status = unsafe {
        normal(
            (&mut heap as *mut runtime::Heap).cast(),
            input,
            output.as_mut_ptr(),
        )
    };
    assert_eq!((status.status, status.origin), (runtime::INVALID, sites[1]));
    assert_eq!(output, [guard; 6]);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}

#[test]
fn compact_product_epilogue_trailing_scalar_and_first_unsupported_operation() {
    let source = "p := A<[f64]> ** B<[f64]>\nq := p + C<[f64]>\nd := D<[f64]>\nunused := trailing<f64>\nq + d\n";
    let catalog = mech_stdlib::source_catalog();
    for artifact in super::artifacts(source) {
        let plan = mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog)
            .unwrap();
        let prepared = PreparedNativeProgram::prepare(&artifact, &catalog, plan).unwrap();
        let mut module = test_module();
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
        let ports = meta["inputs"].as_array().unwrap();
        let layout = ports
            .iter()
            .map(|row| {
                (
                    mech_engine::decode_source_input_name(row["name"].as_str().unwrap()).unwrap(),
                    row["input_offset"].as_u64().unwrap(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            layout,
            [("A", 0), ("B", 6), ("C", 12), ("D", 18), ("trailing", 24)]
                .map(|(n, v)| (n.to_owned(), v))
        );
        assert_eq!(meta["input_words"], 25);
        let route = &meta["automatic_matrix_storage"];
        assert_eq!(route["selected"], true);
        let steps = route["plan"]["steps"].as_array().unwrap();
        assert_eq!(steps.len(), 3);
        module.finalize_definitions().unwrap();
        let symbol = |name| {
            let Some(FuncOrDataId::Func(id)) = module.get_name(name) else {
                panic!("missing {name}");
            };
            module.get_finalized_function(id)
        };
        // SAFETY: the generated symbols implement their declared compact ABIs
        // and this module owns both through all synchronous calls.
        let direct: Direct = unsafe { std::mem::transmute(symbol("mech_compact_f64_into_v1")) };
        let normal: Owned = unsafe { std::mem::transmute(symbol("mech_compact_closed_v2")) };
        check_epilogue_packet_edges(
            direct,
            normal,
            [
                steps[1]["site"].as_u64().unwrap(),
                steps[2]["site"].as_u64().unwrap(),
            ],
        );
    }
}

#[test]
fn compact_product_chain_keeps_stage_results_live_through_the_next_product() {
    // The second stage must not overwrite its still-live left input during
    // the dot. Its scratch address follows the *product* shapes in the packet.
    let source = "a := A<[f64]>\nb := B<[f64]>\ns := scale<f64>\np := (a ** b) * s\nq := (p ** a) - a\n(q ** b) / s\n";
    let catalog = mech_stdlib::source_catalog();
    for artifact in super::artifacts(source) {
        let plan = mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog)
            .unwrap();
        let prepared = PreparedNativeProgram::prepare(&artifact, &catalog, plan).unwrap();
        let mut module = test_module();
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
        let route = &meta["automatic_matrix_storage"];
        assert_eq!(route["selected"], true);
        let steps = route["plan"]["steps"].as_array().unwrap();
        assert_eq!(steps.len(), 6);
        assert_eq!(steps[1]["storage"]["scratch_slot"], 0);
        assert_eq!(steps[3]["storage"]["scratch_slot"], 1);
        for i in [0, 2, 4] {
            assert_eq!(steps[i]["storage"], "scalar or independent SIMD lanes");
        }
        module.finalize_definitions().unwrap();
        let symbol = |name| {
            let Some(FuncOrDataId::Func(id)) = module.get_name(name) else {
                panic!("missing {name}")
            };
            module.get_finalized_function(id)
        };
        // SAFETY: the named entries were just emitted with the respective ABI.
        let normal: Owned =
            unsafe { std::mem::transmute(symbol(meta["symbol"].as_str().unwrap())) };
        let ordinary: Owned = unsafe {
            std::mem::transmute(symbol(
                route["dynamic_fallback"]["symbol"].as_str().unwrap(),
            ))
        };
        let direct: Direct = unsafe {
            std::mem::transmute(symbol(route["direct_entry"]["symbol"].as_str().unwrap()))
        };
        let offsets: std::collections::BTreeMap<_, _> = meta["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                (
                    mech_engine::decode_source_input_name(p["name"].as_str().unwrap()).unwrap(),
                    p["input_offset"].as_u64().unwrap() as usize,
                )
            })
            .collect();
        for (m, n, special) in [
            (3, 5, false),
            (4, 2, true),
            (2, 0, false),
            (0, 2, false),
            (33, 3, false),
        ] {
            let mut a: Vec<_> = (0..m * n)
                .map(|i| ((i as f64 - 7.0) / 9.0).to_bits())
                .collect();
            let b: Vec<_> = (0..m * n)
                .map(|i| ((i as f64 + 2.0) / 13.0).to_bits())
                .collect();
            if special {
                a[..3].copy_from_slice(&[
                    (-0.0_f64).to_bits(),
                    f64::INFINITY.to_bits(),
                    0x7ff8000000000081,
                ]);
            }
            let mut packet = vec![0; meta["input_words"].as_u64().unwrap() as usize];
            for (name, rows, cols, data) in [("A", m, n, &a), ("B", n, m, &b)] {
                let at = offsets[name];
                packet[at..at + 6].copy_from_slice(&[
                    data.as_ptr() as u64,
                    data.len() as u64,
                    data.len() as u64,
                    rows as u64,
                    cols as u64,
                    0,
                ]);
            }
            packet[offsets["scale"]] = (-0.75_f64).to_bits();
            if special {
                check_nonfinite_product(normal, ordinary, direct, &packet, m * m);
                continue;
            }
            let (expected, previous_requests) = run_epilogue_owned(ordinary, &packet);
            let (result, requests) = run_epilogue_owned(normal, &packet);
            assert_eq!(result, expected);
            let mut destination = vec![u64::MAX; m * m + 2];
            // SAFETY: all packet inputs and the disjoint destination cover their declared extents.
            let status = unsafe {
                direct(
                    packet.as_ptr(),
                    destination.as_mut_ptr().wrapping_add(1).cast(),
                    (m * m) as u64,
                )
            };
            if m == 33 {
                assert_eq!(
                    (status.status, status.origin),
                    (0x19303, steps[1]["site"].as_u64().unwrap())
                );
                assert!(destination.iter().all(|&x| x == u64::MAX));
                assert_eq!(requests, previous_requests);
            } else {
                assert_eq!(status.status, 0);
                assert_eq!(&destination[1..destination.len() - 1], &expected);
                assert_eq!(
                    [destination[0], *destination.last().unwrap()],
                    [u64::MAX; 2]
                );
                if m * n > 0 {
                    assert_eq!(requests, 1);
                    assert!(previous_requests > requests);
                }
            }
        }
    }
}

#[test]
fn finite_matrix_validates_before_publication_and_transfers_one_owner() {
    use crate::native_artifact::abi::STATUS_ARITHMETIC;
    let catalog = mech_stdlib::source_catalog();
    // Both inputs alias one borrowed span. Only the produced descriptor
    // belongs to this heap, including when the final check forwards it.
    for artifact in super::artifacts("left<[f64]> + right<[f64]>\n") {
        let plan = mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog)
            .unwrap();
        use mech_engine::native_artifact::{NativeCollectionPrimitive, NativeIterationAction};
        assert!(plan.blocks().iter().any(|block| matches!(block.action(),
            NativeIterationAction::LibraryCall { template, .. }
                if template.primitive() == NativeCollectionPrimitive::MatrixRequireFinite
        )));
        let prepared = PreparedNativeProgram::prepare(&artifact, &catalog, plan).unwrap();
        let mut module = test_module();
        let meta = crate::native_artifact::program::compact::define(
            &mut module,
            &prepared,
            false,
            crate::native_artifact::codegen::compilation_policy::PhaseBodySharing::Disabled,
            &crate::native_artifact::program::compact::profile_inputs::SelectedProfiles::new(),
            None,
        ).unwrap();
        module.finalize_definitions().unwrap();
        let Some(FuncOrDataId::Func(id)) = module.get_name(meta["symbol"].as_str().unwrap()) else {
            panic!("missing compact entry");
        };
        // SAFETY: the compiled entry has the checked heap ABI and the module
        // remains live until every successful result has been released.
        let call: Owned = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
        for cells in [
            &[][..], &[1.0], &[1.0, -0.0, 3.0], &[f64::INFINITY, 0.0, 1.0],
            &[0.0, f64::NEG_INFINITY, 1.0], &[1.0, 2.0, f64::NAN],
            &[1.0, 2.0, f64::MAX],
        ] {
            let n = cells.len() as u64;
            let data = cells.as_ptr() as u64;
            let input = [data, n, n, 1, n, 0, data, n, n, 1, n, 0];
            let original = cells.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            let mut result = [u64::MAX; 6];
            let mut heap = runtime::Heap::new();
            // SAFETY: initialized input descriptors and disjoint writable result.
            let status = unsafe {
                call((&mut heap as *mut runtime::Heap).cast(), input.as_ptr(), result.as_mut_ptr())
            };
            assert_eq!(original, cells.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
            if cells.iter().any(|x| !(x + x).is_finite()) {
                assert_eq!(status.status, STATUS_ARITHMETIC);
                assert_eq!(result, [u64::MAX; 6], "a failed check published the descriptor");
            } else {
                assert_eq!(status.status, 0);
                assert_eq!((result[1], result[3], result[4]), (n, 1, n));
                if n > 0 {
                    assert_ne!(result[0], data);
                    assert_ne!(result[5], 0);
                    assert_eq!(heap.counters.payload_requests, 1);
                    // SAFETY: the occupied span was published by a successful call.
                    let words = unsafe {
                        std::slice::from_raw_parts(result[0] as *const u64, n as usize)
                    };
                    assert_eq!(words, cells.iter().map(|x| (x + x).to_bits()).collect::<Vec<_>>());
                }
                if result[5] != 0 {
                    // SAFETY: this heap published the owner, consumed here once.
                    assert_eq!(unsafe {
                        runtime::mech_compact_release_owner(&mut heap, result[5] as *mut _)
                    }, 0);
                }
            }
            heap.discard_private();
            assert_eq!(heap.counters.live_payload_bytes, 0);
        }
    }
}

#[test]
fn numeric_limits_cover_the_retained_product_code_and_peak_live_stack() {
    use crate::native_artifact::{
        NativeCompileError, NativeCompileLimits, emit_compact_numeric_object_with_limits,
    };
    let catalog = mech_stdlib::source_catalog();
    let source = "a := A<[f64]>\nb := B<[f64]>\nc := C<[f64]>\nd := D<[f64]>\ne := a ** b\nf := c ** d\ne ** f\n";
    let mut prior = None;
    for image in super::artifacts(source) {
        let compile = |limits| {
            emit_compact_numeric_object_with_limits(&image, &catalog, std::iter::empty(), limits)
                .map(|(_, metadata)| metadata)
        };
        let baseline = compile(NativeCompileLimits::default()).unwrap();
        let route = &baseline["automatic_matrix_storage"];
        assert_eq!(route["selected"], true);
        let wrapper = &route["ordinary_entry"];
        let helper = &route["arithmetic"];
        let replay = &route["dynamic_fallback"];
        let frame = |node: &serde_json::Value| node["stack_bytes"].as_u64().unwrap();
        let entry = wrapper["symbol"].as_str().unwrap();
        let ordinary = baseline["entry_stack_bytes"][entry].as_u64().unwrap();
        assert!(frame(helper) > frame(wrapper));
        assert!(ordinary >= frame(wrapper) + frame(helper).max(frame(replay)));
        let stack = frame(&baseline);
        assert!(stack >= ordinary);
        let code = baseline["code_bytes"].as_u64().unwrap();
        let distinct = [wrapper, helper, replay]
            .map(|node| {
                (
                    node["symbol"].as_str().unwrap(),
                    node["code_bytes"].as_u64().unwrap(),
                )
            })
            .into_iter()
            .collect::<std::collections::BTreeMap<_, _>>();
        assert_eq!(distinct.len(), 3);
        assert!(code >= distinct.values().sum::<u64>());
        let blocks = baseline["source_blocks"].as_u64().unwrap();
        assert!(blocks > image.nodes().len() as u64);
        if let Some(previous) = prior.replace((stack, code, blocks)) {
            assert_eq!(previous, (stack, code, blocks));
        }
        for (dimension, required) in [
            ("stack_bytes", stack),
            ("code_bytes", code),
            ("Iteration blocks", blocks),
        ] {
            for cap in [required - 1, required, required + 1] {
                let mut limits = NativeCompileLimits::default();
                match dimension {
                    "stack_bytes" => limits.max_stack_bytes = cap,
                    "code_bytes" => limits.max_code_bytes = cap,
                    _ => limits.max_nodes = cap,
                }
                match compile(limits) {
                    Err(NativeCompileError::Limit {
                        dimension: name,
                        required: need,
                        limit,
                    }) => {
                        assert_eq!((name, need, limit), (dimension, required, required - 1));
                        assert_eq!(limit, cap);
                    }
                    Ok(actual) => {
                        assert!(cap >= required);
                        assert_eq!(actual["code_bytes"], code);
                        assert_eq!(actual["stack_bytes"], stack);
                        assert_eq!(actual["entry_stack_bytes"], baseline["entry_stack_bytes"]);
                    }
                    Err(error) => panic!("unexpected {dimension} refusal at {cap}: {error:?}"),
                }
            }
        }
    }
}

#[test]
fn planned_scalar_values_have_their_own_preflight_boundary() {
    use crate::native_artifact::{
        NativeCompileError, NativeCompileLimits, codegen::control::preflight_counts,
    };
    let limits = NativeCompileLimits {
        max_nodes: 5,
        ..NativeCompileLimits::default()
    };
    for count in [39, 40, 41] {
        let result = preflight_counts(5, 0, 0, count, limits);
        if count <= 40 {
            result.unwrap();
        } else {
            assert!(matches!(
                result,
                Err(NativeCompileError::Limit {
                    dimension: "Iteration scalar values",
                    required: 41,
                    limit: 40,
                })
            ));
        }
    }
}
