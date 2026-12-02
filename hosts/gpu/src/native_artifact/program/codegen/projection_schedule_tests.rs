use super::*;
use cranelift_codegen::ir::{AbiParam, Function};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};

type Kernel = unsafe extern "C" fn(*const f64, *mut f64, *mut f64, u64, f64, *mut f64) -> u64;

fn compile(rows: usize, columns: usize, separate: bool) -> (cranelift_jit::JITModule, Kernel) {
    compile_mode(rows, columns, separate, false)
}

fn compile_mode(rows: usize, columns: usize, separate: bool, journal: bool) -> (cranelift_jit::JITModule, Kernel) {
    compile_with_fact(rows, columns, separate, journal, 0)
}

fn compile_with_fact(rows: usize, columns: usize, separate: bool, journal: bool, incoming: i64) -> (cranelift_jit::JITModule, Kernel) {
    let mut function = Function::new();
    function.signature.params = vec![AbiParam::new(types::I64); 4];
    function.signature.params.push(AbiParam::new(types::F64));
    function.signature.params.push(AbiParam::new(types::I64));
    function.signature.returns.push(AbiParam::new(types::I64));
    let mut ctx = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut function, &mut ctx);
        let entry = b.create_block();
        let rollback = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [q, a, r, pivot, norm, output] = <[Value; 6]>::try_from(b.block_params(entry)).unwrap();
        let region = AdmittedProjection {
            q,
            a,
            a_output: separate.then_some(output),
            r,
            pivot,
            norm,
            rows: rows as u64,
            columns: columns as u64,
            q_is_left_operand: true,
        };
        if journal {
            let empty = b.ins().iconst(types::I64, 0);
            let issued = b.declare_var(types::I64);
            b.def_var(issued, empty);
            let token = b.ins().iconst(types::I64, incoming);
            assert!(region.emit_exclusive(&mut b, rollback, Some((token, issued)), |_, _| {}));
        } else {
            region.emit(&mut b, rollback);
        }
        let ok = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[ok]);
        b.switch_to_block(rollback);
        let cancelled = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[cancelled]);
        b.seal_all_blocks();
        b.finalize();
    }

    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut ctx = module.make_context();
    ctx.func = function;
    ctx.func.signature.call_conv = module.make_signature().call_conv;
    let id = module
        .declare_function("checked_projection", Linkage::Local, &ctx.func.signature)
        .unwrap();
    module.define_function(id, &mut ctx).unwrap();
    module.finalize_definitions().unwrap();
    // SAFETY: this is the exact typed signature above. Retain the JIT module
    // through all calls to the returned function pointer.
    let kernel =
        unsafe { core::mem::transmute::<*const u8, Kernel>(module.get_finalized_function(id)) };
    (module, kernel)
}

#[test]
fn checked_projection_fixed_and_streamed_rows_preserve_order_and_abort_before_commit() {
    let columns = 8;
    let bits = |values: &[f64]| values.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let sentinel = -42.25;
    for rows in [4, 25] {
        let (_module, kernel) = compile(rows, columns, false);
        let source = [1.0e16, 1.0, -1.0e16, -0.0, 0.0, 4.0];
        let initial = (0..rows * columns + 2)
            .map(|i| {
                if i == 0 || i == rows * columns + 1 {
                    sentinel
                } else {
                    source[(i + i / columns) % source.len()]
                }
            })
            .collect::<Vec<_>>();
        let factors = (0..rows)
            .map(|row| if row % 4 == 2 { 0.5 } else { 1.0 })
            .collect::<Vec<_>>();
        let exact_factors = bits(&factors);
        for pivot in [1, 2, columns - 1, columns] {
            let mut a = initial.clone();
            let mut r = vec![sentinel; columns * columns + 2];
            let mut expected_a = a.clone();
            let mut expected_r = r.clone();
            let norm = 3.5;
            let r_row = 1 + (pivot - 1) * columns;
            expected_r[r_row + pivot - 1] = norm;
            for column in pivot..columns {
                let mut sum = 0.0;
                for (row, factor) in factors.iter().enumerate() {
                    let at = 1 + row * columns + column;
                    let product = std::hint::black_box(factor * initial[at]);
                    sum = std::hint::black_box(sum + product);
                }
                expected_r[r_row + column] = sum;
                for (row, factor) in factors.iter().enumerate() {
                    let at = 1 + row * columns + column;
                    let scaled = std::hint::black_box(factor * sum);
                    expected_a[at] = initial[at] - scaled;
                }
            }
            let q = if pivot == columns {
                core::ptr::null()
            } else {
                factors.as_ptr()
            };
            // SAFETY: both private output spans are disjoint and complete.
            // The last pivot writes only R's diagonal and may not read q.
            let status = unsafe {
                kernel(
                    q,
                    a.as_mut_ptr().add(1),
                    r.as_mut_ptr().add(1),
                    pivot as u64,
                    norm,
                    core::ptr::null_mut(),
                )
            };
            assert_eq!(status, 1);
            assert_eq!(bits(&a), bits(&expected_a));
            assert_eq!(bits(&r), bits(&expected_r));
            assert_eq!(bits(&factors), exact_factors);
        }

        for column in [1, columns - 1] {
            let mut a = vec![0.0; rows * columns + 2];
            let mut r = vec![0.0; columns * columns + 2];
            a[0] = sentinel;
            a[rows * columns + 1] = sentinel;
            r[0] = sentinel;
            r[columns * columns + 1] = sentinel;
            a[1 + column] = 1.0e308;
            let mut factors = vec![0.0; rows];
            factors[0] = 1.0;
            factors[1] = 2.0;
            // The ordered coefficient is finite. Only the second row's
            // update overflows, after the tile has written private cells.
            // SAFETY: all three loans are complete and disjoint.
            let status = unsafe {
                kernel(
                    factors.as_ptr(),
                    a.as_mut_ptr().add(1),
                    r.as_mut_ptr().add(1),
                    1,
                    3.5,
                    core::ptr::null_mut(),
                )
            };
            assert_eq!(status, 0);
            assert_eq!(a[0], sentinel);
            assert_eq!(a[rows * columns + 1], sentinel);
            assert_eq!(r[0], sentinel);
            assert_eq!(r[columns * columns + 1], sentinel);
        }
    }
}

#[test]
fn staged_projection_reads_frozen_inputs_and_writes_only_selected_cells() {
    let columns = 7;
    let poison = f64::from_bits(0x7ff800000000aa55);
    for rows in [4, 25] {
        let (_old, ordinary) = compile(rows, columns, false);
        let (_new, staged) = compile(rows, columns, true);
        for fail in [false, true] {
            let pivot = 2;
            let mut source: Vec<_> = (0..rows * columns).map(|i| i as f64 - 1.25).collect();
            if fail {
                source[columns - 1] = f64::INFINITY;
            }
            let initial: Vec<_> = source.iter().map(|x| x.to_bits()).collect();
            let q = vec![0.25f64; rows];
            let mut expected = source.clone();
            let mut expected_r = vec![poison; columns * columns];
            let mut scratch = vec![poison; rows * columns + 2];
            let mut r = vec![poison; columns * columns];
            // SAFETY: the two entries see full live loans. The staged entry's
            // destination is between canaries and disjoint from its frozen input.
            let old = unsafe {
                ordinary(
                    q.as_ptr(),
                    expected.as_mut_ptr(),
                    expected_r.as_mut_ptr(),
                    pivot as u64,
                    2.5,
                    std::ptr::null_mut(),
                )
            };
            let new = unsafe {
                staged(
                    q.as_ptr(),
                    source.as_mut_ptr(),
                    r.as_mut_ptr(),
                    pivot as u64,
                    2.5,
                    scratch.as_mut_ptr().add(1),
                )
            };
            assert_eq!((old, new), (u64::from(!fail), u64::from(!fail)));
            assert!(
                source
                    .iter()
                    .zip(&initial)
                    .all(|(x, &raw)| x.to_bits() == raw)
            );
            assert_eq!(scratch[0].to_bits(), poison.to_bits());
            assert_eq!(scratch.last().unwrap().to_bits(), poison.to_bits());
            if !fail {
                assert!(
                    r.iter()
                        .zip(&expected_r)
                        .all(|(x, y)| x.to_bits() == y.to_bits())
                );
                for (index, &reference) in expected.iter().enumerate() {
                    let value = if index % columns < pivot {
                        poison
                    } else {
                        reference
                    };
                    assert_eq!(scratch[1 + index].to_bits(), value.to_bits());
                }
            }
        }
    }
}


#[test]
fn exclusive_projection_restores_completed_pairs_and_the_scalar_tail_before_replay() {
    let (rows, columns) = (4, 8);
    let (_module, kernel) = compile_mode(rows, columns, true, true);
    let (_reference_module, reference) = compile(rows, columns, false);
    let poison = f64::from_bits(0x7ff800000000f123);
    let q: [f64; 4] = [4.0, 0.0, -0.0, 0.0];
    let raw = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    for (pivot, bad_column, value, fails) in [
        (1, 0, 1.0, false),
        (1, 1, f64::INFINITY, true),       // no column has changed
        (1, 4, f64::MAX / 8.0, true),     // overflow after current pair's stores
        (1, 7, f64::INFINITY, true),       // dot miss after preceding pairs
        (1, 7, f64::MAX / 8.0, true),     // overflow after the scalar tail's store
        (8, 0, 1.0, false),                // empty suffix
    ] {
        let mut initial = (0..rows*columns).map(|i| i as f64 - 3.25).collect::<Vec<_>>();
        initial[columns] = -0.0;
        initial[bad_column] = value;
        let mut a = initial.clone();
        let mut r = vec![poison;columns*columns];
        let mut backup = vec![poison;rows*columns+2];
        // SAFETY: all input, destination and backup spans are disjoint, live,
        // aligned and have the exact fixed dimensions of the generated entry.
        let status = unsafe { kernel(q.as_ptr(), a.as_mut_ptr(), r.as_mut_ptr(), pivot as u64,
            5.0, backup.as_mut_ptr().add(1)) };
        assert_eq!(status, u64::from(!fails));
        assert_eq!(backup[0].to_bits(),poison.to_bits());
        assert_eq!(backup.last().unwrap().to_bits(),poison.to_bits());
        if fails {
            assert_eq!(raw(&a),raw(&initial));
        } else {
            let mut expected = initial;
            let mut expected_r = vec![poison;columns*columns];
            // SAFETY: ordinary private in-place mode uses the two complete output spans.
            assert_eq!(unsafe { reference(q.as_ptr(), expected.as_mut_ptr(),
                expected_r.as_mut_ptr(), pivot as u64, 5.0, std::ptr::null_mut()) },1);
            assert_eq!(raw(&a),raw(&expected));
            assert_eq!(raw(&r),raw(&expected_r));
        }
    }
}

#[test]
fn projection_magnitude_certificate_uses_the_current_rectangle_and_keeps_the_checked_route() {
    let half = 0.5_f64;
    let two = 2_f64.to_bits();
    let threshold = 0x6000_0000_0000_0000_u64; // 2^513
    let sentinel = f64::from_bits(0x7ff8_0000_0000_37be);
    let raw = |v: &[f64]| v.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    for (rows, columns) in [(1, 6), (3, 7), (6, 8)] {
        let (_one, exclusive) = compile_mode(rows, columns, true, true);
        let (_two, ordinary) = compile(rows, columns, false);
        for pivot in [1, 2, columns - 1, columns] {
            for (factor, last, in_range, succeeds) in [
                (half, -0., true, true),
                (-f64::from_bits(two - 1), -f64::from_bits(threshold - 1), true, true),
                (f64::from_bits(1), -f64::from_bits(1), true, true),
                (2., 1., false, true),
                (-2., -1., false, true),
                (half, f64::from_bits(threshold), false, true),
                (half, -f64::from_bits(threshold), false, true),
                (half, f64::from_bits(0x7ff8_0000_0000_0117), false, false),
                (f64::INFINITY, 2., false, false),
            ] {
                let q = vec![factor; rows];
                let mut initial = (0..rows * columns).map(|i| i as f64 / 8. - 2.).collect::<Vec<_>>();
                initial[rows * columns - 1] = last;
                let mut actual = initial.clone();
                let mut expected = initial.clone();
                let mut upper = vec![sentinel; columns * columns];
                let mut expected_upper = upper.clone();
                let mut backup = vec![sentinel; rows * columns + 2];
                let empty = pivot == columns;
                // An empty suffix must not inspect a factor or form an input pair.
                let factors = if empty { std::ptr::null() } else { q.as_ptr() };
                // SAFETY: the generated read, write and private backup spans are
                // disjoint, aligned and sized for this exact geometry.
                let got = unsafe { exclusive(factors, actual.as_mut_ptr(), upper.as_mut_ptr(), pivot as u64, 1., backup.as_mut_ptr().add(1)) };
                // SAFETY: the reference mode uses only these complete private matrices.
                let want = unsafe { ordinary(factors, expected.as_mut_ptr(), expected_upper.as_mut_ptr(), pivot as u64, 1., std::ptr::null_mut()) };
                assert_eq!(got, want);
                assert_eq!(got != 0, empty || succeeds);
                assert_eq!(backup[0].to_bits(), sentinel.to_bits());
                assert_eq!(backup.last().unwrap().to_bits(), sentinel.to_bits());
                if got == 0 {
                    assert_eq!(raw(&actual), raw(&initial));
                } else {
                    assert_eq!(raw(&actual), raw(&expected));
                    assert_eq!(raw(&upper), raw(&expected_upper));
                    let pristine = backup.iter().all(|v| v.to_bits() == sentinel.to_bits());
                    assert_eq!(pristine, empty || in_range);
                }
            }
        }
    }
}

#[test]
fn covered_pair_reuses_its_bound_but_expanded_suffix_or_expired_budget_requires_a_seed() {
    let factors = [0.5, -0.25];
    let sentinel = f64::from_bits(0x7ff8_0000_0000_0aaa);
    for (credits, old_pivot, pivot, should_reuse) in [
        (71, 3, 3, true), (71, 3, 4, true), (71, 3, 2, false), (0, 3, 3, false),
    ] {
        let token = (credits << 32) | old_pivot;
        let (_module, run) = compile_with_fact(2, 6, true, true, token);
        // 2^515 fits an already certified 2^520 bound but exceeds the
        // initial scan threshold. Reusing, reseeding, and journaling can
        // therefore be distinguished from the actual stores.
        let mut matrix = [f64::from_bits(0x6020_0000_0000_0000); 12];
        let mut upper = [sentinel; 36];
        let mut backup = [sentinel; 12];
        // SAFETY: the matrix, upper result and backup are aligned, separate
        // and each covers its complete fixed geometry.
        let ok = unsafe { run(factors.as_ptr(), matrix.as_mut_ptr(), upper.as_mut_ptr(),
                              pivot, 1., backup.as_mut_ptr()) };
        assert_eq!(ok, 1);
        assert_eq!(backup.iter().all(|x| x.to_bits() == sentinel.to_bits()), should_reuse);
    }
}
