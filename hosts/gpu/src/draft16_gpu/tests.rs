use super::*;

fn hardware() -> Option<GpuBackend> {
    match GpuBackend::new() {
        Ok(gpu) => Some(gpu),
        Err(reason) => {
            assert_ne!(
                std::env::var("MECH_REQUIRE_GPU").as_deref(),
                Ok("1"),
                "required hardware execution unavailable: {reason}"
            );
            eprintln!("SKIP Draft 16 hardware test: {reason}");
            None
        }
    }
}

#[test]
fn physical_shape_counts_words_but_dispatches_lanes() {
    let key = Kernel {
        op: FloatOp::Sub,
        wide: true,
        elements: 3,
    };
    let plan = key.plan(&[0; 6], &[0; 6]);
    plan.validate().unwrap();
    assert_eq!(plan.dispatch_elements, 3);
    assert_eq!(plan.physical_outputs[0].sample_elements, 6);
    assert!(
        plan.bindings
            .iter()
            .all(|v| v.scalar == GpuPlanScalar::U32 && v.elements == 6)
    );
}

// A reproducible spread of sign, exponent and significand bits. Exact
// boundary cases would be unlikely to turn up in a random sample.
fn bits(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

macro_rules! check_width {
    ($gpu:ident, $float:ident, $variant:ident, $word:ty) => {{
        let mut seed = 0x71374fca083e1691u64;
        let boundary = [
            0.0,
            -0.0,
            1.0,
            -1.0,
            2.0,
            -2.0,
            0.5,
            1.0 + $float::EPSILON,
            $float::EPSILON,
            $float::MAX,
            -$float::MAX,
            $float::MIN_POSITIVE,
            -$float::MIN_POSITIVE,
            $float::from_bits(1),
            -$float::from_bits(1),
            $float::from_bits(3),
            $float::from_bits($float::MIN_POSITIVE.to_bits() - 1),
        ];
        for op in [FloatOp::Add, FloatOp::Sub, FloatOp::Mul, FloatOp::Div] {
            let mut left = vec![];
            let mut right = vec![];
            let mut expected = vec![];
            let mut lane = |a: $float, b: $float| {
                if !a.is_finite() || !b.is_finite() {
                    return;
                }
                let value = match op {
                    FloatOp::Add => a + b,
                    FloatOp::Sub => a - b,
                    FloatOp::Mul => a * b,
                    FloatOp::Div => a / b,
                };
                if value.is_finite() {
                    left.push(a);
                    right.push(b);
                    expected.push(value.to_bits());
                }
            };
            for &a in &boundary {
                for &b in &boundary {
                    lane(a, b);
                }
            }
            for _ in 0..8192 {
                lane(
                    $float::from_bits(bits(&mut seed) as $word),
                    $float::from_bits(bits(&mut seed) as $word),
                );
            }
            // Reversing both inputs ensures cached execution must upload
            // fresh values. The next operation uses a different pipeline.
            for optimized in [false, true, true] {
                let result = $gpu
                    .execute(
                        op,
                        FloatSlice::$variant(&left),
                        FloatSlice::$variant(&right),
                        optimized,
                    )
                    .unwrap();
                let Some(FloatOutput::$variant(out)) = result else {
                    panic!("missing hardware output");
                };
                assert_eq!(out.len(), expected.len());
                for (i, (actual, want)) in out.iter().zip(&expected).enumerate() {
                    assert_eq!(
                        actual.to_bits(),
                        *want,
                        "{:?} {op:?} {:?}, optimized={optimized}",
                        left[i],
                        right[i]
                    );
                }
                left.reverse();
                right.reverse();
                expected.reverse();
            }
        }
        for optimized in [false, true] {
            let div = |x: &[$float], y: &[$float]| {
                $gpu.execute(
                    FloatOp::Div,
                    FloatSlice::$variant(x),
                    FloatSlice::$variant(y),
                    optimized,
                )
            };
            assert_eq!(
                div(&[$float::MAX, 1.], &[0.5, -0.]).unwrap_err(),
                "floating overflow"
            );
            assert_eq!(
                div(&[1., $float::MAX], &[-0., 0.5]).unwrap_err(),
                "division by zero"
            );
            assert_eq!(
                div(&[$float::NAN], &[1.]).unwrap_err(),
                "non-finite floating input"
            );
            assert_eq!(
                div(&[1.], &[$float::INFINITY]).unwrap_err(),
                "non-finite floating input"
            );
            assert_eq!(div(&[], &[]).unwrap(), Some(FloatOutput::$variant(vec![])));
            assert_eq!(
                div(&[6.], &[2.]).unwrap(),
                Some(FloatOutput::$variant(vec![3.]))
            );
        }
    }};
}

#[test]
fn gpu_binary_rounding() {
    let Some(gpu) = hardware() else {
        return;
    };
    eprintln!("Testing {}", gpu.adapter_name());
    check_width!(gpu, f32, F32, u32);
    check_width!(gpu, f64, F64, u64);
}

#[test]
fn typed_gpu_turn_commits_only_after_successful_readback() {
    use mech_engine::draft16::{
        Capability, Host, Module, Number, Operation, Program, State, Value,
    };
    let Some(gpu) = hardware() else {
        return;
    };
    let src = r#"
+> @out := cli/stdout
@signal := test://signal{:read(x<f64>)}
~row<[m_f32]:1,3> := [1 2 3]
scaled := row * 2
@out/line <- "ok"
result := @signal/x * 2
"#;
    let mut program = Program::default();
    program
        .link(Module::compile("main", src, &[]).unwrap())
        .unwrap();
    program.set_backend(gpu);
    for optimized in [false, true] {
        program.set_optimized(optimized);
        let mut host = Host::default();
        host.bind(
            "cli/stdout",
            "out",
            vec![Capability::write("line", "string")],
        )
        .unwrap();
        host.bind(
            "test://signal",
            "signal",
            vec![Capability::read("x", "f64")],
        )
        .unwrap();
        host.grant("out", Operation::Write, "line", None).unwrap();
        host.grant("signal", Operation::Read, "x", None).unwrap();
        let mut state = State::default();
        for (x, n, expected) in [(3.0, 1, 6.0), (f64::MAX, 1, 6.0), (-0.0, 2, -0.0)] {
            host.input(
                "signal",
                "x",
                "f64",
                Value::numeric(Number::from_f64(x).unwrap()),
            )
            .unwrap();
            let run = program.run("main", &mut host, &mut state);
            if x == f64::MAX {
                assert!(run.unwrap_err().contains("floating overflow"));
            } else {
                run.unwrap();
                assert_eq!(program.execution_stats().dispatched_lanes, 4);
                assert_eq!(program.execution_stats().dispatched_kernels, 2);
            }
            assert_eq!(host.pending().len(), n);
            assert_eq!(
                state
                    .get("result")
                    .unwrap()
                    .number()
                    .unwrap()
                    .as_f64()
                    .unwrap()
                    .to_bits(),
                f64::to_bits(expected)
            );
            assert_eq!(
                state.get("scaled").unwrap().items().unwrap()[2]
                    .number()
                    .unwrap()
                    .as_f64(),
                Some(6.0)
            );
        }
    }
}

#[test]
fn alternating_primitives_reuse_only_completed_exact_shape_sessions() {
    let Some(gpu) = hardware() else { return };
    for left in [10.0f64, -2.0] {
        for (op, expected) in [
            (FloatOp::Add, left + 2.0),
            (FloatOp::Sub, left - 2.0),
            (FloatOp::Mul, left * 2.0),
            (FloatOp::Div, left / 2.0),
        ] {
            let n = if op == FloatOp::Div { 1 } else { 3 };
            let result = gpu
                .execute(
                    op,
                    FloatSlice::F64(&[left; 3][..n]),
                    FloatSlice::F64(&[2.; 3][..n]),
                    true,
                )
                .unwrap();
            assert_eq!(result, Some(FloatOutput::F64(vec![expected; n])));
        }
        assert_eq!(gpu.preparations.get(), 4);
    }
    let add = |a, optimized| {
        gpu.execute(
            FloatOp::Add,
            FloatSlice::F64(a),
            FloatSlice::F64(a),
            optimized,
        )
        .unwrap()
    };
    assert_eq!(add(&[3.], true), Some(FloatOutput::F64(vec![6.])));
    assert_eq!(gpu.preparations.get(), 5);
    assert_eq!(gpu.cached.borrow().len(), MAX_SESSIONS);
    // The oldest entry was the three-lane addition.
    add(&[1.; 3], true);
    assert_eq!(gpu.preparations.get(), 6);
    add(&[2.; 3], false);
    assert_eq!(gpu.preparations.get(), 7);
    assert!(gpu.cached.borrow().is_empty());
}
