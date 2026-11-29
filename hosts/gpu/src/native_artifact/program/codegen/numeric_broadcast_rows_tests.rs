use super::*;
use cranelift_codegen::ir::{AbiParam, Function, Opcode};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};

type Kernel = unsafe extern "C" fn(u64, u64, u64, u64, u64, u64, u64, u64, u64) -> u64;
fn function(op: NativeScalarOp) -> Function {
    let mut f = Function::new();
    f.signature.params = vec![AbiParam::new(types::I64); 9];
    f.signature.returns = vec![AbiParam::new(types::I64)];
    let mut context = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut f, &mut context);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let a = b.block_params(entry).to_vec();
        let done = b.create_block();
        emit(
            &mut b, op, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], done,
        );
        b.switch_to_block(done);
        let one = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[one]);
        b.seal_all_blocks();
        b.finalize();
    }
    f
}
fn compile(f: Function) -> (cranelift_jit::JITModule, Kernel) {
    assert!(
        f.layout
            .blocks()
            .flat_map(|block| f.layout.block_insts(block))
            .all(|i| !matches!(f.dfg.insts[i].opcode(), Opcode::Udiv | Opcode::Urem))
    );
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut context = module.make_context();
    context.func = f;
    context.func.signature.call_conv = module.make_signature().call_conv;
    context.set_disasm(true);
    let id = module
        .declare_function(
            "row_broadcast_test",
            Linkage::Local,
            &context.func.signature,
        )
        .unwrap();
    module.define_function(id, &mut context).unwrap();
    let assembly = context.compiled_code().unwrap().vcode.as_ref().unwrap();
    assert!(
        !assembly.contains("fmadd") && !assembly.contains("fmla"),
        "{assembly}"
    );
    module.finalize_definitions().unwrap();
    // SAFETY: exact nine-word ABI and retained JIT owner for every invocation.
    let kernel =
        unsafe { core::mem::transmute::<*const u8, Kernel>(module.get_finalized_function(id)) };
    (module, kernel)
}
fn cells(mode: u64, rows: u64, columns: u64, offset: usize) -> Vec<f64> {
    let pattern = [
        0.0,
        -0.0,
        f64::from_bits(1),
        -f64::MIN_POSITIVE,
        2.5,
        -3.25,
        f64::MAX,
    ];
    let count = match mode {
        0 => 0,
        1 => rows * columns,
        2 => rows,
        3 => columns,
        _ => unreachable!(),
    };
    (0..count as usize)
        .map(|i| pattern[(i + offset) % pattern.len()])
        .collect()
}
fn operand(mode: u64, input: &[f64], scalar: f64, row: u64, column: u64, columns: u64) -> f64 {
    if mode == 0 {
        return scalar;
    }
    input[match mode {
        1 => row * columns + column,
        2 => row,
        3 => column,
        _ => unreachable!(),
    } as usize]
}
#[test]
fn numeric_row_broadcast_runtime_modes_odd_rows_empty_nulls_and_ieee_bits() {
    let sentinel = 0x9876_5432_abcd_ef01u64;
    for op in [
        NativeScalarOp::F64Add,
        NativeScalarOp::F64Sub,
        NativeScalarOp::F64Mul,
        NativeScalarOp::F64Div,
    ] {
        let (_module, kernel) = compile(function(op));
        for rows in [0, 1, 2, 3, 5] {
            for columns in [0, 1, 2, 3, 5, 8, 9] {
                for lm in 0..4 {
                    for rm in 0..4 {
                        let left = cells(lm, rows, columns, 0);
                        let right = cells(rm, rows, columns, 3);
                        let original_left = left.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
                        let original_right = right.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
                        let mut output = vec![sentinel; (rows * columns) as usize + 2];
                        // Scalar and empty modes deliberately have null inputs.
                        let lp = if lm == 0 || rows * columns == 0 {
                            0
                        } else {
                            left.as_ptr() as u64
                        };
                        let rp = if rm == 0 || rows * columns == 0 {
                            0
                        } else {
                            right.as_ptr() as u64
                        };
                        let ls = -0.0f64;
                        let rs = -2.5f64;
                        assert_eq!(
                            unsafe {
                                kernel(
                                    lp,
                                    rp,
                                    ls.to_bits(),
                                    rs.to_bits(),
                                    output.as_mut_ptr().add(1) as u64,
                                    rows * columns,
                                    columns,
                                    lm,
                                    rm,
                                )
                            },
                            1
                        );
                        for row in 0..rows {
                            for column in 0..columns {
                                let a = std::hint::black_box(operand(
                                    lm, &left, ls, row, column, columns,
                                ));
                                let c = std::hint::black_box(operand(
                                    rm, &right, rs, row, column, columns,
                                ));
                                let expected = match op {
                                    NativeScalarOp::F64Add => a + c,
                                    NativeScalarOp::F64Sub => a - c,
                                    NativeScalarOp::F64Mul => a * c,
                                    NativeScalarOp::F64Div => a / c,
                                    _ => unreachable!(),
                                };
                                assert_eq!(
                                    output[(row * columns + column) as usize + 1],
                                    expected.to_bits(),
                                    "{op:?} modes{lm}/{rm} shape{rows}/{columns} cell{row}/{column}"
                                );
                            }
                        }
                        assert_eq!(output[0], sentinel);
                        assert_eq!(output[output.len() - 1], sentinel);
                        assert_eq!(
                            left.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                            original_left
                        );
                        assert_eq!(
                            right.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                            original_right
                        );
                    }
                }
            }
        }
    }
}
