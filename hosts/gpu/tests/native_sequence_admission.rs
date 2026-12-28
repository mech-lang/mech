//! Collection admission and numeric lowering on small, source-visible programs.
#![cfg(feature = "sequence-cli")]

use mech_gpu::sequence::{Context, JitProgram, compile};
#[test]
fn checked_collection_admission_rejects_unsupported_and_invalid_shapes() {
    for source in [
        "io/write(1)\n",
        "io/write(format/frequencies(map/histogram(sequence/packed-windows(bytes/encode(\"AB\", \"AB\", \"exact\"), 1, 1))))\n",
        "io/write(format/lookup(1, \"AB\"))\n",
        "f(x<f64>, x<f64>) = (y<f64>) := y := x.\nio/write(number/format(f(1.0, 2.0), 0))\n",
        "f(x<f64>) = (y<f64>) := y := f(x).\nio/write(number/format(f(1.0), 0))\n",
        "f(x<f64>) = (y<f64>) := y := x.\nio/write(number/format(f(1), 0))\n",
        "~x := 1\nio/write(\"mutable\")\n",
        "x := 1\nx = 2\nio/write(\"assignment\")\n",
        "x := unknown/function(1)\n",
        "x := bytes/encode(3, \"AB\", \"exact\")\n",
        "x := sequence/packed-windows(bytes/encode(\"AB\", \"AB\", \"exact\"), 1, 65)\n",
        "x := sequence/packed-windows(bytes/encode(\"AB\", \"AB\", \"exact\"), 2, 33)\n",
        "x := sequence/packed-windows(bytes/encode(\"AB\", \"AB\", \"exact\"), 0, 2)\n",
        "io/write(undefined)\n",
        "x := 1\nx := 2\nio/write(\"duplicate\")\n",
        "x := [1 2]\nio/write(\"unsupported matrix\")\n",
    ] {
        assert!(compile(source, 256).is_err(), "{source}");
    }
    assert!(compile("io/write(\"ok\")\n", 0).is_err());
    assert!(compile("io/write(\"ok\")\n", 8193).is_err());
}
#[test]
fn generic_source_and_full_width_key_emit_valid_objects() {
    let source = "b := bytes/encode(\"ABBA\", \"AB\", \"exact\")\nh := map/histogram(sequence/packed-windows(b, 1, 64))\nio/write(number/format(stats/sum(map/values(h)), 0))\n";
    let program = compile(source, 256).unwrap();
    assert!(!program.object(256).unwrap().is_empty());
    assert!(program.object(0).is_err());
    assert!(program.object(8193).is_err());
}

#[test]
fn public_jit_rejects_invalid_histogram_storage_lengths() {
    let source = "b := bytes/encode(\"ABBA\", \"AB\", \"exact\")\nh := map/histogram(sequence/packed-windows(b, 1, 1))\nio/write(number/format(stats/sum(map/values(h)), 0))\n";
    let program = compile(source, 256).unwrap();
    for batch in [0, 8193, usize::MAX] {
        for simd in [false, true] {
            assert_eq!(
                JitProgram::compile(&program, batch, simd).err().as_deref(),
                Some("batch must be 1..8192"),
                "batch={batch}, simd={simd}"
            );
        }
    }
    for batch in [1, 8192] {
        let jit = JitProgram::compile(&program, batch, false).unwrap();
        let mut context = Context::new(&program.constants, None, false);
        jit.run(&mut context).unwrap();
        assert_eq!(context.output, b"4");
    }
}

#[test]
fn compact_and_named_record_graphs_emit_identical_scheduled_objects() {
    let compact = compile(include_str!("fixtures/native/record-compact.mec"), 256)
        .unwrap()
        .scheduled()
        .unwrap();
    let expanded = compile(include_str!("fixtures/native/record-bindings.mec"), 256)
        .unwrap()
        .scheduled()
        .unwrap();
    assert_eq!(compact.constants, expanded.constants);
    for fuse in [false, true] {
        let a = if fuse {
            compact.clone().fuse_record_encoding()
        } else {
            compact.clone()
        };
        let b = if fuse {
            expanded.clone().fuse_record_encoding()
        } else {
            expanded.clone()
        };
        if fuse {
            assert!(a.clone().scheduled().is_err());
        }
        for pack8 in [false, true] {
            assert_eq!(
                a.object_with_packing(256, pack8, pack8).unwrap(),
                b.object_with_packing(256, pack8, pack8).unwrap()
            );
        }
    }
}

#[test]
fn source_functions_lower_scalar_and_vector_arithmetic_natively() {
    let source = "reciprocal(x<f64>) = (y<f64>) := y := 1.0 / x.\nio/write(number/format(reciprocal(number/to-f64(sequence/length(sequence/fill(3, 1.0)))), 2))\nscale(x<f64>) = (y<f64>) := y := (x + 2.0) * 3.0 / 2.0 - 1.0.\nio/write(number/format(scale(4.0), 2))\nb := bytes/encode(\"ABBA\", \"AB\", \"exact\")\nh := map/histogram(sequence/packed-windows(b, 1, 1))\nio/write(text/join(number/format(number/to-f64(map/values(h)) * 2.0, 0), \",\"))\n";
    let program = compile(source, 256).unwrap();
    for op in 20..=23 {
        assert!(program.nodes.iter().any(|n| n.op == op));
    }
    assert!(!program.object(256).unwrap().is_empty());
}

#[test]
fn higher_order_arrays_require_closed_pure_typed_functions() {
    for source in [
        "f(i<f64>) = (x<f64>) := x := i.\nx := matrix/apply(sequence/fill(3, 1.0), 3, f, \"multiply\")\n",
        "f(i<f64>, j<f64>) = (x<u64>) := x := 1.\nx := matrix/apply(sequence/fill(3, 1.0), 3, f, \"multiply\")\n",
        "f(i<u64>, j<f64>) = (x<f64>) := x := j.\nx := matrix/apply(sequence/fill(3, 1.0), 3, f, \"multiply\")\n",
        "global := 1.0\nf(i<f64>, j<f64>) = (x<f64>) := x := i + global.\nx := matrix/apply(sequence/fill(3, 1.0), 3, f, \"multiply\")\n",
        "f(v<[f64]:_>) = (x<[f64]:_>) := a := io/read() x := v.\nx := sequence/iterate(sequence/fill(3, 1.0), 2, f)\n",
        "f(v<[f64]:_>) = (x<[f64]:_>) := x := sequence/iterate(v, 1, f).\nx := sequence/iterate(sequence/fill(3, 1.0), 2, f)\n",
        "f(x<f64>) = (y<f64>) := y := x.\nx := sequence/iterate(sequence/fill(3, 1.0), 2, f)\n",
        "x := matrix/apply(sequence/fill(3, 1.0), 3, missing, \"multiply\")\n",
    ] {
        assert!(compile(source, 256).is_err(), "{source}");
    }
    let source = "coefficient(i<f64>, j<f64>) = (x<f64>) := x := (i + 1.0) / (j + 2.0).\nstep(v<[f64]:_>) = (out<[f64]:_>) := out := matrix/apply(v, 7, coefficient, \"divide\").\nx := sequence/iterate(sequence/fill(3, 1.0), 2, step)\nio/write(text/join(number/format(x, 9), \",\"))\n";
    let graph = compile(source, 256).unwrap().scheduled().unwrap();
    for simd in [false, true] {
        assert!(
            !graph
                .object_with_array_simd(256, true, false, simd)
                .unwrap()
                .is_empty()
        );
    }
    let unsupported_mode = source.replace("\"divide\"", "\"unrecognized\"");
    assert!(
        compile(&unsupported_mode, 256)
            .unwrap()
            .object(256)
            .is_err()
    );
    let integer = "coefficient(i<u64>, j<u64>) = (x<f64>) := x := number/to-f64((i + 1) * (j + 2) / 3).\nx := matrix/apply(sequence/fill(3, 1.0), 7, coefficient, \"multiply\")\n";
    let graph = compile(integer, 256).unwrap();
    for simd in [false, true] {
        assert!(
            !graph
                .object_with_array_simd(256, true, false, simd)
                .unwrap()
                .is_empty()
        );
    }
}

#[test]
fn binary_divisors_use_exact_reciprocals_at_normal_and_subnormal_boundaries() {
    use mech_gpu::sequence::Constant;
    for exponent in [-1023, -1022, -100, -1, 0, 1, 100, 1023] {
        let divisor = 2.0f64.powi(exponent);
        let source = format!("io/write(number/format(1.0 / {divisor:e}, 9))\n");
        let graph = compile(&source, 256).unwrap();
        let arithmetic = graph.nodes.iter().find(|n| n.op == 20).unwrap();
        assert_eq!(
            graph.constants[arithmetic.args[1]],
            Constant::Float((1.0 / divisor).to_bits())
        );
        for bits in [
            0,
            1,
            2,
            0x000f_ffff_ffff_ffff,
            0x0010_0000_0000_0000,
            0x3ff0_0000_0000_0000,
            0x7fef_ffff_ffff_ffff,
            0x7ff0_0000_0000_0000,
        ] {
            for sign in [0, 1u64 << 63] {
                let value = f64::from_bits(bits | sign);
                assert_eq!(
                    (value / divisor).to_bits(),
                    (value * (1.0 / divisor)).to_bits()
                );
            }
        }
    }
    for divisor in [0.0, 3.0, 1e-300, f64::from_bits(1)] {
        let source = format!("io/write(number/format(1.0 / {divisor:e}, 9))\n");
        assert!(
            compile(&source, 256)
                .unwrap()
                .nodes
                .iter()
                .any(|n| n.op == 21)
        );
    }
}

#[test]
fn keyed_record_fusion_preserves_selection_and_respects_the_host_boundary() {
    use mech_gpu::sequence::{NativeHostIo, NativeResourceRequirement as Request};
    struct NoResources;
    impl NativeHostIo for NoResources {
        fn requirements(&self) -> &[Request] {
            &[]
        }
        fn read(&mut self, _: &Request) -> Result<Vec<u8>, String> {
            panic!("unexpected read")
        }
        fn send(&mut self, _: &Request, _: &[u8]) -> Result<(), String> {
            panic!("unexpected send")
        }
    }
    let source = r#"b := io/read() |> text/record-by-key(_, "@", "selected", ";") |> bytes/encode(_, "AB", "exact")
h := map/histogram(sequence/packed-windows(b, 1, 1))
io/write(number/format(stats/sum(map/values(h)), 0))
"#;
    let original = compile(source, 256).unwrap().scheduled().unwrap();
    let fused = original.clone().fuse_record_encoding();
    assert!(fused.nodes.iter().any(|n| n.op == 57));
    assert!(fused.clone().scheduled().is_err());
    for program in [original, fused] {
        let jit = JitProgram::compile(&program, 256, false).unwrap();
        for (input, expected) in [
            (
                "preamble\r@selectedX\nX\n@selected a\rAB\r\n;X\rA\n@next\nX",
                "3",
            ),
            ("@other\nAA", "0"),
        ] {
            let mut ctx = Context::new(&program.constants, Some(input.as_bytes().to_vec()), false);
            jit.run(&mut ctx).unwrap();
            assert_eq!(ctx.output, expected.as_bytes());
        }
        let mut denied = Context::activated(&program.constants, Box::new(NoResources)).unwrap();
        assert!(
            jit.run(&mut denied)
                .unwrap_err()
                .contains("legacy process IO")
        );
    }
    let stream = compile("r := io/read-commented-records(\"@\", \";\")\n", 256).unwrap();
    let mut denied = Context::activated(&stream.constants, Box::new(NoResources)).unwrap();
    let jit = JitProgram::compile(&stream, 256, false).unwrap();
    assert!(
        jit.run(&mut denied)
            .unwrap_err()
            .contains("legacy process IO")
    );
}

#[test]
fn polynomial_induction_matches_scalar_on_tails_and_checked_fallbacks() {
    for (expr, expected_error) in [
        ("(i + j) * (i + j + 1) / 2 + i + 1", None),
        ("(i + j + 3) * (j + 5) / 2 + 1", None),
        ("(j + 9) * (j + 10) / 2 / 2", None),
        ("(i + j + 3) * (j + 5) / 4 + i + 1", None),
        ("(i + 1) * (j + 2) / 1 + j", None),
        ("(i + 2) * (j + 8) / 3", None),
        ("(i + 2) * (j + 8) / 2 - j", None),
        ("(i + 1) * (j + 2) - 5", Some("overflow")),
        ("(i + 3) * (j + 8) / j", Some("division by zero")),
    ] {
        for mode in ["apply", "apply-transpose"] {
            let source = format!(
                "weight(i<u64>, j<u64>) => <f64> := number/to-f64({expr}) + 0.5\n\
                 x := matrix/{mode}(sequence/fill(19, 2.0), 7, weight, \"multiply\")\n\
                 io/write(text/join(number/format(x, 1), \",\"))\n"
            );
            let graph = compile(&source, 256).unwrap().scheduled().unwrap();
            let run = |simd| {
                let jit = JitProgram::compile(&graph, 256, simd).unwrap();
                let mut context = Context::new(&graph.constants, None, false);
                jit.run(&mut context).map(|()| context.output)
            };
            let scalar = run(false);
            if let Some(message) = expected_error {
                assert!(scalar.as_ref().unwrap_err().contains(message), "{source}");
            } else {
                assert!(!scalar.as_ref().unwrap().is_empty());
            }
            assert_eq!(run(true), scalar, "{source}");
        }
    }
}

#[test]
fn induced_quotients_preserve_integer_rounding() {
    for columns in [1, 2, 3, 19] {
        for offset in [1, 2] {
            // Consecutive factors always have even product. With an offset of
            // two the product can be odd, and truncation must remain per lane.
            let source = format!(
                "weight(i<u64>, j<u64>) => <f64> := number/to-f64((i + j) * (i + j + {offset}) / 2 + j)\n\
                 x := matrix/apply(sequence/fill({columns}, 1.0), 7, weight, \"multiply\")\n\
                 io/write(text/join(number/format(x, 0), \",\"))\n"
            );
            let expected = (0..7)
                .map(|i| {
                    (0..columns)
                        .map(|j| (i + j) * (i + j + offset) / 2 + j)
                        .sum::<u64>()
                        .to_string()
                })
                .collect::<Vec<_>>()
                .join(",");
            let graph = compile(&source, 256).unwrap().scheduled().unwrap();
            for simd in [true, false] {
                let jit = JitProgram::compile(&graph, 256, simd).unwrap();
                let mut context = Context::new(&graph.constants, None, false);
                jit.run(&mut context).unwrap();
                assert_eq!(context.output, expected.as_bytes(), "{source}");
            }
        }
    }
}

#[test]
fn matrix_row_scheduling_preserves_partial_chunks_and_offsets() {
    for mode in ["apply", "apply-transpose"] {
        let source = format!(
            "weight(i<u64>, j<u64>) => <f64> := number/to-f64((i + 5) * (j + 3) + i)\n\
             x := matrix/{mode}(sequence/fill(41, 1.25), 139, weight, \"divide\")\n\
             io/write(text/join(number/format(x, 12), \",\"))\n"
        );
        let graph = compile(&source, 256).unwrap().scheduled().unwrap();
        let run = |simd, partitions, grain| {
            let jit = JitProgram::compile(&graph, 256, simd).unwrap();
            let mut context = Context::new(&graph.constants, None, false)
                .with_histogram_policy(partitions, true, false)
                .unwrap()
                .with_array_grain(grain)
                .unwrap();
            jit.run(&mut context).unwrap();
            context.output
        };
        let reference = run(false, 1, 1);
        for (parts, grain) in [(2, 1), (3, 2), (4, 4), (4, 9), (8, 64)] {
            assert_eq!(run(true, parts, grain), reference, "{mode} {parts} {grain}");
        }
    }
}

#[test]
fn nested_parallel_reductions_keep_iteration_values_and_errors() {
    for expr in ["(i + 1) * (j + 3)", "i + (100 / j)"] {
        for turns in [0, 1, 5] {
            let source = format!(
                "weight(i<u64>, j<u64>) => <f64> := number/to-f64({expr})\n\
                 evolve(y<[f64]>) => <[f64]> := matrix/apply(y, 75, weight, \"divide\")\n\
                 x := sequence/iterate(sequence/fill(75, 3.1), {turns}, evolve)\n\
                 io/write(text/join(number/format(x, 12), \",\"))\n"
            );
            let graph = compile(&source, 256).unwrap().scheduled().unwrap();
            let run = |simd, parts| {
                let jit = JitProgram::compile(&graph, 256, simd).unwrap();
                let mut context = Context::new(&graph.constants, None, false)
                    .with_histogram_policy(parts, true, false)
                    .unwrap();
                jit.run(&mut context).map(|_| context.output)
            };
            let reference = run(false, 1);
            assert_eq!(reference.is_err(), turns > 0 && expr.contains('/'));
            assert_eq!(run(true, 4), reference);
        }
    }
}

#[test]
fn sort_permutations_select_typed_vectors_like_explicit_gathers() {
    let input = r#"codes := bytes/encode("BCCCCAAA", "ABC", "exact")
h := map/histogram(sequence/packed-windows(codes, 2, 1))
labels := sequence/decode(map/keys(h), 2, 1, "ABC")
counts := map/values(h)
weights := number/to-f64(counts)
order := sequence/sort-indices(counts, "desc", labels, "asc")
"#;
    let select = r#"io/write(text/join(labels[order], ",") + "|")
io/write(text/join(number/format(counts[order], 0), ",") + "|")
io/write(text/join(number/format(weights[order], 1), ","))
"#;
    let brackets = compile(&format!("{input}{select}"), 256)
        .unwrap()
        .scheduled()
        .unwrap();
    let explicit = select
        .replace("labels[order]", "sequence/select(labels, order)")
        .replace("counts[order]", "sequence/select(counts, order)")
        .replace("weights[order]", "sequence/select(weights, order)");
    let calls = compile(&format!("{input}{explicit}"), 256)
        .unwrap()
        .scheduled()
        .unwrap();
    assert_eq!(brackets.nodes, calls.nodes);
    assert_eq!(brackets.constants, calls.constants);
    for simd in [false, true] {
        let run = JitProgram::compile(&brackets, 256, simd).unwrap();
        let mut context = Context::new(&brackets.constants, None, false);
        run.run(&mut context).unwrap();
        assert_eq!(context.output, b"C,A,B|4,3,1|4.0,3.0,1.0");
    }
    for invalid in [
        "counts[1]",
        "counts[counts]",
        "counts[order,order]",
        "h[order]",
        "counts[missing]",
    ] {
        assert!(
            compile(&format!("{input}bad := {invalid}\n"), 256).is_err(),
            "{invalid}"
        );
    }
    // Both the slice base and its permutation are captured lexically. A
    // caller binding of the same name must not replace the captured base.
    let captured = format!(
        r#"{input}
ranked(n<u64>) => <[f64]> := weights[order]
show(weights<[f64]>) => <string> := text/join(number/format(ranked(1), 1), ",")
io/write(show(sequence/fill(3, 9.0)))
"#
    );
    let graph = compile(&captured, 256).unwrap().scheduled().unwrap();
    let run = JitProgram::compile(&graph, 256, true).unwrap();
    let mut context = Context::new(&graph.constants, None, false);
    run.run(&mut context).unwrap();
    assert_eq!(context.output, b"4.0,3.0,1.0");
    let short = format!(
        "{input}short := sequence/fill(2, 1.0)\nio/write(text/join(number/format(short[order], 0), \",\"))\n"
    );
    let graph = compile(&short, 256).unwrap().scheduled().unwrap();
    let run = JitProgram::compile(&graph, 256, true).unwrap();
    let mut context = Context::new(&graph.constants, None, false);
    assert!(
        run.run(&mut context)
            .unwrap_err()
            .contains("selection index outside vector")
    );
}
