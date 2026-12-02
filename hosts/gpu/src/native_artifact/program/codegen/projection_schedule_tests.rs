use super::*;
use cranelift_codegen::ir::{AbiParam, Function};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};

type Kernel = unsafe extern "C" fn(*const f64, *mut f64, *mut f64, u64, f64) -> u64;

fn compile(rows: usize, columns: usize) -> (cranelift_jit::JITModule, Kernel) {
    let mut function = Function::new();
    function.signature.params = vec![AbiParam::new(types::I64); 4];
    function.signature.params.push(AbiParam::new(types::F64));
    function.signature.returns.push(AbiParam::new(types::I64));
    let mut ctx = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut function, &mut ctx);
        let entry = b.create_block();
        let rollback = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [q, a, r, pivot, norm] = <[Value; 5]>::try_from(b.block_params(entry)).unwrap();
        AdmittedProjection {
            q,
            a,
            r,
            pivot,
            norm,
            rows: rows as u64,
            columns: columns as u64,
            q_is_left_operand: true,
        }
        .emit(&mut b, rollback);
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
        let (_module, kernel) = compile(rows, columns);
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
