//! General map and Boolean-grid regressions extracted from the driver suite.
#![cfg(feature = "fused-cli")]

use mech_core::ReactiveInstanceId;
use mech_engine::{
    __resident::{
        ActivationFacts, CapturedSignalInput, ReactiveInstance, ResidentValueBorrow, activate,
    },
    ProgramArtifact, ResidentValueRef, SlotRole,
};
use mech_gpu::fused_f64::{FusedProgram, MapKernel};
use mech_runtime::RuntimeBuilder;
use std::collections::BTreeMap;

fn compile(source: &str) -> (ProgramArtifact, ReactiveInstance, FusedProgram) {
    let catalog = mech_stdlib::source_catalog();
    let (artifact, _) = RuntimeBuilder::new()
        .function_catalog(catalog.clone())
        .build_compiler()
        .unwrap()
        .compile_source(source)
        .unwrap()
        .into_parts();
    let resident = activate(
        ReactiveInstanceId::new(601, 0),
        &artifact,
        &catalog,
        &ActivationFacts::default(),
    )
    .unwrap();
    let initial = artifact
        .slots()
        .iter()
        .filter(|slot| slot.role == SlotRole::State)
        .map(|slot| {
            let Some(ResidentValueBorrow::F64 { values, .. }) = resident.state_borrow(slot.slot)
            else {
                panic!("f64 state")
            };
            (slot.slot, values.to_vec())
        })
        .collect::<BTreeMap<_, _>>();
    let program = FusedProgram::lower(&artifact, &initial).unwrap();
    (artifact, resident, program)
}

fn inputs(program: &FusedProgram, named: &BTreeMap<&str, Vec<f64>>) -> Vec<f64> {
    program
        .inputs
        .iter()
        .flat_map(|input| named[input.name.as_str()].clone())
        .collect()
}

#[test]
fn odd_width_map_state_packing_preserves_complete_output() {
    let (_, _, mut program) = compile(
        "~x := [1.0 2.0 3.0; 4.0 5.0 6.0; 7.0 8.0 9.0]\n~step := 0.0\nx += delta<f64>\nstep += 1.0\ndone := step >= 4.0\nanswer := x\n<+ answer\n<+ done\n",
    );
    let scalar = MapKernel::compile(&program, "done", "answer", false).unwrap();
    program.pack_state_tails();
    let packed = MapKernel::compile(&program, "done", "answer", true).unwrap();
    for delta in [-0.125, 0.0, 0.25] {
        let named = BTreeMap::from([("delta", vec![delta])]);
        let flat = inputs(&program, &named);
        let expected = [1.0, 4.0, 7.0, 2.0, 5.0, 8.0, 3.0, 6.0, 9.0].map(|x| x + 4.0 * delta);
        for kernel in [&scalar, &packed] {
            let actual = kernel.evaluate(&flat).unwrap();
            assert_eq!(
                actual.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                expected.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn loop_fma_preserves_immutable_product_rounding() {
    let (_, _, mut program) = compile(
        "product := x<f64> * y<f64>\n~value := -1.0\nanswer := value\ndone := value != -1.0\nvalue += product\n<+ answer\n<+ done\n",
    );
    program.contract_loop_fma();
    for simd in [false, true] {
        let kernel = MapKernel::compile(&program, "done", "answer", simd).unwrap();
        let epsilon = 2.0_f64.powi(-27);
        let named = BTreeMap::from([("x", vec![1.0 + epsilon]), ("y", vec![1.0 - epsilon])]);
        assert_eq!(
            kernel.evaluate(&inputs(&program, &named)).unwrap(),
            vec![0.0]
        );
    }
}

#[test]
fn unrelated_map_resets_state_and_obeys_source_stop() {
    let (_, _, program) = compile(
        "~value := 0.0\nanswer := value\ndone := value >= limit<f64>\nvalue += increment<f64>\n<+ answer\n<+ done\n",
    );
    for simd in [false, true] {
        let kernel = MapKernel::compile(&program, "done", "answer", simd).unwrap();
        for (limit, increment, expected) in [
            (5.0, 0.5, 5.0),
            (0.0, 1.0, 0.0),
            (4.0, 1.0, 4.0),
            (5.0, 0.5, 5.0),
        ] {
            let named = BTreeMap::from([("limit", vec![limit]), ("increment", vec![increment])]);
            assert_eq!(
                kernel.evaluate(&inputs(&program, &named)).unwrap(),
                vec![expected]
            );
        }
        assert!(kernel.evaluate(&[]).is_err());
    }
}

#[test]
fn boolean_scalar_access_works_for_linear_and_two_dimensional_indices() {
    for index in ["flags[2]", "flags[2,1]"] {
        let source = format!(
            "flags := values<[f64]:2,2> > 0.0\nanswer := {index}\ndone := true\n<+ answer\n<+ done\n"
        );
        let (artifact, mut resident, program) = compile(&source);
        let kernel = MapKernel::compile(&program, "done", "answer", true).unwrap();
        let input = artifact.inputs().first().unwrap();
        let slot = resident
            .plan
            .inputs
            .iter()
            .find(|plan| plan.artifact_slot == input.slot)
            .unwrap()
            .slot;
        let output = artifact
            .outputs()
            .iter()
            .position(|out| out.name == "answer")
            .unwrap();
        for data in [vec![1.0, -1.0, 0.0, 2.0], vec![-1.0, 1.0, 2.0, 0.0]] {
            let actual = kernel.evaluate(&data).unwrap();
            let candidate = resident
                .prepare_turn(&[CapturedSignalInput {
                    slot,
                    value: ResidentValueRef::F64(&data),
                }])
                .unwrap();
            let Some(ResidentValueBorrow::Bool { values, .. }) = candidate.output_borrow(output)
            else {
                panic!("Bool")
            };
            assert_eq!(actual, vec![f64::from(values[0])]);
        }
    }
}

#[test]
fn comparisons_keep_ieee_nan_and_boundary_semantics() {
    let (_, _, program) =
        compile("answer := value<f64> <= 4.0\ndone := true\n<+ answer\n<+ done\n");
    for simd in [false, true] {
        let kernel = MapKernel::compile(&program, "done", "answer", simd).unwrap();
        for value in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            4.0,
            4.000000000000001,
            -0.0,
        ] {
            assert_eq!(
                kernel.evaluate(&[value]).unwrap(),
                vec![f64::from(value <= 4.0)]
            );
        }
    }
}

#[test]
fn map_rejects_numeric_and_vector_termination_outputs() {
    let (_, _, program) = compile("answer := value<f64>\ndone := 1.0\n<+ answer\n<+ done\n");
    assert!(MapKernel::compile(&program, "done", "answer", true).is_err());
    let (_, _, program) =
        compile("answer := values<[f64]:2,1>\ndone := answer > 0.0\n<+ answer\n<+ done\n");
    assert!(MapKernel::compile(&program, "done", "answer", true).is_err());
}

#[test]
fn boolean_masks_do_not_cache_an_uncomputed_sibling_lane() {
    let (_, _, program) = compile(
        "doubled := values<[f64]:2,1> * 2.0\nanswer := doubled > 0.0\ndone := answer[1,1]\n<+ answer\n<+ done\n",
    );
    for simd in [false, true] {
        let kernel = MapKernel::compile(&program, "done", "answer", simd).unwrap();
        for data in [vec![1.0, 2.0], vec![1.0, -2.0]] {
            assert_eq!(
                kernel.evaluate(&data).unwrap(),
                vec![1.0, f64::from(data[1] > 0.0)]
            );
        }
    }
}

#[test]
fn native_boolean_logic_keeps_canonical_values() {
    let (_, _, program) = compile(
        "flags := values<[f64]:2,1> <= 4.0\nanswer := (flags && true) || !flags\ndone := flags[1,1] == flags[1,1]\n<+ answer\n<+ done\n",
    );
    for simd in [false, true] {
        let kernel = MapKernel::compile(&program, "done", "answer", simd).unwrap();
        for data in [vec![f64::NAN, 4.0], vec![-0.0, f64::INFINITY]] {
            assert_eq!(kernel.evaluate(&data).unwrap(), vec![1.0, 1.0]);
        }
    }
}

#[test]
fn packed_maps_keep_bit_order_boundaries_and_input_validation() {
    for lanes in [1, 2, 7, 8, 9, 63, 64] {
        let (_, _, program) = compile(&format!(
            "answer := values<[f64]:{lanes},1> <= 4.0\ndone := true\n<+ answer\n<+ done\n"
        ));
        let data = (0..lanes)
            .map(|i| match i % 4 {
                0 => f64::NAN,
                1 => 4.0,
                2 => -0.0,
                _ => f64::INFINITY,
            })
            .collect::<Vec<_>>();
        for simd in [false, true] {
            let kernel = MapKernel::compile_bitmap(&program, "done", "answer", simd).unwrap();
            assert_eq!(
                kernel.evaluate(&data).unwrap(),
                data.iter()
                    .map(|&v| f64::from(v <= 4.0))
                    .collect::<Vec<_>>()
            );
            assert!(kernel.evaluate(&[]).is_err());
        }
    }
    for source in [
        "answer := value<f64>\ndone := true\n<+ answer\n<+ done\n",
        "answer := values<[f64]:65,1> <= 4.0\ndone := true\n<+ answer\n<+ done\n",
    ] {
        let (_, _, program) = compile(source);
        assert!(MapKernel::compile_bitmap(&program, "done", "answer", true).is_err());
    }
}

#[test]
fn grid_admission_requires_source_kernel_and_complete_source_orchestration() {
    let valid = "pixels(width<f64>, column<f64>, row<f64>) = (output<[bool]:1,2>) := output := [column + row < width, true].\nsize := io/argument-u64(1)\nimage := grid/map-until(size, size, pixels)\nio/write(image/pbm(image))\n";
    let compile_grid = |source: &str| {
        mech_engine::native_sequence::grid::compile(source, mech_stdlib::native_grid_catalog())
    };
    assert!(compile_grid(valid).is_ok());
    assert!(compile_grid(&format!("-- General grid comment\n{valid}")).is_ok());
    for invalid in [
        valid.replace("size :=", "~size :="),
        valid.replace("pixels)", "host/unavailable-kernel)"),
        valid.replace("<[bool]:1,2>", "<[f64]:1,2>"),
        valid.replace("io/argument-u64(1)", "io/argument-u64(0)"),
        valid.replace(
            "grid/map-until(size, size, pixels)",
            "image/pbm(grid/map-until(size, size, pixels))",
        ),
        valid.replace(
            "io/write(image/pbm(image))",
            "io/write(image/pbm(image/pbm(image)))",
        ),
        valid.replace("io/write(image/pbm(image))", ""),
        format!("{valid}io/write(image/pbm(image))\n"),
    ] {
        assert!(compile_grid(&invalid).is_err(), "{invalid}");
    }
}

#[test]
fn map_matches_resident_with_explicit_inputs() {
    let (artifact, mut resident, program) =
        compile(include_str!("fixtures/native/threshold-map.mec"));
    let kernel = MapKernel::compile(&program, "done", "answer", true).unwrap();
    let named = BTreeMap::from([("limit", vec![36.0]), ("delta", vec![0.125])]);
    let flat = inputs(&program, &named);
    let captured = artifact
        .inputs()
        .iter()
        .map(|input| {
            let name = mech_engine::decode_source_input_name(&input.name).unwrap();
            let slot = resident
                .plan
                .inputs
                .iter()
                .find(|plan| plan.artifact_slot == input.slot)
                .unwrap()
                .slot;
            CapturedSignalInput {
                slot,
                value: ResidentValueRef::F64(&named[name.as_str()]),
            }
        })
        .collect::<Vec<_>>();
    let output_index = |name: &str| {
        artifact
            .outputs()
            .iter()
            .position(|out| out.name == name)
            .unwrap()
    };
    let mut completed = false;
    for _ in 0..=4 {
        let candidate = resident.prepare_turn(&captured).unwrap();
        let Some(ResidentValueBorrow::Bool { values, .. }) =
            candidate.output_borrow(output_index("done"))
        else {
            panic!("Boolean stop");
        };
        if values[0] != 0 {
            let Some(ResidentValueBorrow::Bool { values, .. }) =
                candidate.output_borrow(output_index("answer"))
            else {
                panic!("Boolean output");
            };
            assert_eq!(
                kernel.evaluate(&flat).unwrap(),
                values.iter().map(|&b| f64::from(b)).collect::<Vec<_>>()
            );
            completed = true;
            break;
        }
        drop(candidate);
        resident.turn_without_summary(&captured).unwrap();
    }
    assert!(
        completed,
        "source stop must be observed after four state commits"
    );
}

#[test]
fn scheduling_regions_and_square_seeds_preserve_complete_map() {
    let source = include_str!("fixtures/native/threshold-map.mec");
    let (_, _, original) = compile(source);
    let baseline = MapKernel::compile_bitmap(&original, "done", "answer", true).unwrap();
    for (count, demand) in [
        (8, false),
        (16, false),
        (32, false),
        (64, false),
        (16, true),
    ] {
        for seeds in [false, true] {
            let (_, _, mut program) = compile(source);
            program.share_scaled_products();
            program.schedule_regions(count);
            if demand {
                program.schedule_dependencies();
            }
            if seeds {
                program.simplify_square_seeds();
            }
            let scalar = MapKernel::compile_bitmap(&program, "done", "answer", false).unwrap();
            let vector = MapKernel::compile_bitmap(&program, "done", "answer", true).unwrap();
            for delta in [-0.125, 0.0, 0.25] {
                for limit in [0.0, 20.0, 36.0, 100.0] {
                    let named = BTreeMap::from([("limit", vec![limit]), ("delta", vec![delta])]);
                    let input = inputs(&program, &named);
                    let expected = baseline.evaluate(&input).unwrap();
                    assert_eq!(scalar.evaluate(&input).unwrap(), expected);
                    assert_eq!(vector.evaluate(&input).unwrap(), expected);
                }
            }
        }
    }
}

#[test]
fn source_defined_scalar_and_vector_grids_use_the_canonical_compiler() {
    for (source, lanes) in [
        (include_str!("fixtures/native/scalar-grid.mec"), 1),
        (include_str!("fixtures/native/pair-grid.mec"), 2),
    ] {
        let grid =
            mech_engine::native_sequence::grid::compile(source, mech_stdlib::native_grid_catalog())
                .unwrap();
        assert_eq!(grid.lanes, lanes);
        let (_, _, program) = compile(&grid.kernel_source);
        for simd in [false, true] {
            let kernel = MapKernel::compile_bitmap(&program, "done", "inside", simd).unwrap();
            for width in [7, 17] {
                for row in [0, 3, width - 1] {
                    for column in (0..width).step_by(lanes) {
                        let named = BTreeMap::from([
                            ("width", vec![width as f64]),
                            ("row", vec![row as f64]),
                            (
                                "column",
                                (column..column + lanes).map(|n| n as f64).collect(),
                            ),
                        ]);
                        let actual = kernel.evaluate(&inputs(&program, &named)).unwrap();
                        assert_eq!(
                            actual,
                            (column..column + lanes)
                                .map(|n| f64::from(n + row < width))
                                .collect::<Vec<_>>()
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn folded_false_stop_is_rejected_before_any_native_loop_runs() {
    let (_, _, program) = compile(
        "answer := x<f64> < 1.0\ndone := 0.0 >= 1.0\n<+ answer\n<+ done\n",
    );
    for simd in [false, true] {
        assert!(MapKernel::compile(&program, "done", "answer", simd).is_err());
        assert!(program.aot_bitmap_map_object("done", "answer", simd)
            .unwrap_err().contains("always false"));
    }
}

#[test]
fn document_grid_uses_declared_positions_and_boolean_shapes() {
    use mech_gpu::fused_f64::map_runner::document_grid_ports;
    for [width, cols, row, stop, pixels] in [
        ["size", "points", "line", "ready", "flags"],
        ["z", "a", "m", "b", "c"],
    ] {
        let (_, _, program) = compile(&format!(
            "limit := {width}<f64> + 0.0\nvalues := {cols}<[f64]:2,1> + {row}<f64>\n~tick := 0.0\n{pixels} := values + tick < limit\n{stop} := tick >= 2.0\ntick += 1.0\n<+ {pixels}\n<+ {stop}\n"
        ));
        let names = document_grid_ports(&program).unwrap();
        assert_eq!(names, [stop, pixels, width, cols, row]);
        let values = inputs(&program, &BTreeMap::from([
            (width, vec![5.0]), (cols, vec![1.0, 2.0]), (row, vec![1.0]),
        ]));
        let kernel = MapKernel::compile_bitmap(&program, &names[0], &names[1], true).unwrap();
        assert_eq!(kernel.evaluate(&values).unwrap(), vec![1.0, 0.0]);
        assert!(program.aot_grid_object(&names[0], &names[1], true, 0, 1, 3).is_ok());
    }
}

#[test]
fn document_grid_rejects_ambiguous_or_mismatched_ports() {
    use mech_gpu::fused_f64::map_runner::document_grid_ports;
    let source = "limit := size<f64> + 0.0\nvalues := points<[f64]:2,1> + line<f64>\nflags := values < limit\nready := true\n<+ flags\n<+ ready\n";
    for invalid in [
        source.replace("flags := values < limit", "flags := values + limit"),
        source.replace("flags := values < limit", "flags := values[1] < limit"),
        source.replace("flags := values < limit", "flags := [values[1], values[2], limit] < limit"),
        source.replace("ready := true", "ready := values < limit"),
        source.replace("points<[f64]:2,1>", "points<[f64]:1,2>"),
        format!("{source}again := false\n<+ again\n"),
    ] {
        let (_, _, program) = compile(&invalid);
        assert!(document_grid_ports(&program).is_err(), "{invalid}");
    }
}

#[test]
fn stateless_grid_requires_a_proven_stop_before_emitting_a_loop() {
    use mech_gpu::fused_f64::map_runner::emit_source_program;
    let directory = std::env::temp_dir().join(format!("mech-grid-stop-{}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let source = directory.join("grid.mec");
    let c = directory.join("main.c");
    let object = directory.join("main.o");
    let body = "pixels(w<f64>, x<f64>, y<f64>) = (result<[bool]:1,2>) :=\n  ~ticks := 0.0\n  ticks += 1.0\n  result := [x + y < w, ticks >= w].\nn := io/argument-u64(1)\nimage := grid/map-until(n, n, pixels)\nio/write(image/pbm(image))\n";
    std::fs::write(&source, body).unwrap();
    let error = emit_source_program(&source, &c, &object, true, false).unwrap_err();
    assert!(error.contains("stateless grid"), "{error}");
    assert!(!object.exists());
    std::fs::write(&source, include_str!("fixtures/native/pair-grid.mec")).unwrap();
    emit_source_program(&source, &c, &object, true, false).unwrap();
    assert!(object.is_file());
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn paired_comparison_reductions_match_scalar_masks_and_loop_exit() {
    for lanes in [4, 5, 8] {
        let terms = (1..=lanes).map(|i| format!("p[{i}]")).collect::<Vec<_>>();
        let source = format!(
            "~ticks := 0.0\np := samples<[f64]:{lanes},1> <= 2.0\n\
             all := {}\nany := {}\nmixed := (p[1] && p[4]) || (p[2] && p[3])\n\
             done := all || !any || ticks >= 2.0\n\
             flags := [all, any, mixed, ticks > 1.0, p[2], p[1]]\n\
             ticks += 1.0\n<+ done\n<+ flags\n",
            terms.join(" && "), terms.join(" || "),
        );
        let (_, _, program) = compile(&source);
        let packed = MapKernel::compile_bitmap(&program, "done", "flags", true).unwrap();
        let scalar = MapKernel::compile_bitmap(&program, "done", "flags", false).unwrap();
        for mask in 0..1usize << lanes {
            let input = (0..lanes).map(|i| match (mask >> i & 1, i % 2) {
                (1, 0) => 2.0,
                (1, _) => -0.0,
                (0, 0) => f64::NAN,
                _ => f64::INFINITY,
            }).collect::<Vec<_>>();
            let actual = packed.evaluate(&input).unwrap();
            assert_eq!(actual, scalar.evaluate(&input).unwrap(), "mask {mask}");
            let all = mask == (1 << lanes) - 1;
            let any = mask != 0;
            assert_eq!(actual[0], f64::from(all));
            assert_eq!(actual[1], f64::from(any));
            assert_eq!(actual[3], f64::from(any && !all));
        }
    }
}

#[test]
fn bitmap_first_observation_uses_initial_state_and_dynamic_inputs() {
    // The first result is already known, but the decision to use it is not.
    // Include an odd state width, immediately terminating inputs and later exits.
    let (_, _, program) = compile(
        "~x := [2.0, -1.0, 0.0]\n~tick := 0.0\n\
         flags := x > 0.0\ndone := tick >= limit<f64> || tick >= 3.0\n\
         x += change<[f64]:1,3>\ntick += 1.0\n<+ flags\n<+ done\n",
    );
    let fast = MapKernel::compile_bitmap(&program, "done", "flags", true).unwrap();
    let scalar = MapKernel::compile_bitmap(&program, "done", "flags", false).unwrap();
    for limit in [-1.0, 0.0, 1.0, 2.0, 3.0, f64::NAN] {
        for delta in [[-1.0, 1.0, 2.0], [f64::NAN, f64::INFINITY, -0.0]] {
            let args = inputs(&program, &BTreeMap::from([
                ("limit", vec![limit]), ("change", delta.to_vec()),
            ]));
            let reference = scalar.evaluate(&args).unwrap();
            if limit <= 0.0 {
                assert_eq!(reference, [1.0, 0.0, 0.0]);
            }
            assert_eq!(fast.evaluate(&args).unwrap(), reference);
        }
    }
}

#[test]
fn bitmap_initial_output_depending_on_input_is_never_frozen() {
    let (_, _, program) = compile(
        "~turn := 0.0\nready := turn >= limit<f64>\n\
         flags := [turn > 0.0, value<f64> > turn]\nturn += 1.0\n<+ flags\n<+ ready\n",
    );
    let fast = MapKernel::compile_bitmap(&program, "ready", "flags", true).unwrap();
    for limit in [0.0, 1.0, 3.0] {
        for value in [-1.0, 0.0, 2.0, 7.0] {
            let args = inputs(&program, &BTreeMap::from([
                ("limit", vec![limit]), ("value", vec![value]),
            ]));
            assert_eq!(fast.evaluate(&args).unwrap(), [f64::from(limit > 0.0), f64::from(value > limit)]);
        }
    }
}
