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
        let mut builder = JITBuilder::with_flags(
            &[
                ("opt_level", "speed"),
                ("preserve_frame_pointers", "true"),
                ("unwind_info", "true"),
            ],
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
        let mut module = JITModule::new(builder);
        let meta =
            crate::native_artifact::program::compact::define(&mut module, &prepared, false, false)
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
