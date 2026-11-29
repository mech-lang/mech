use super::*;
use cranelift_codegen::ir::{AbiParam, Function};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};
fn coordinate(axis: u8) -> Index {
    Index {
        expr: Expr::Coordinate(axis),
        dependencies: std::array::from_fn(|at| at == usize::from(axis)),
    }
}
fn constant(n: u64) -> Index {
    Index {
        expr: Expr::Constant(n),
        dependencies: [false; 2],
    }
}
fn capture(id: u32) -> Index {
    Index {
        expr: Expr::Capture(id),
        dependencies: [false; 2],
    }
}
fn binary(op: NativeScalarOp, a: Index, c: Index) -> Index {
    let dependencies = std::array::from_fn(|axis| a.dependencies[axis] || c.dependencies[axis]);
    Index {
        expr: Expr::Binary {
            op,
            left: Box::new(a),
            right: Box::new(c),
        },
        dependencies,
    }
}
fn operand(indices: Vec<Index>) -> Operand {
    Operand { matrix: 0, indices }
}
#[test]
fn reverse_affine_cells_coefficients_checked_constants_captures_cancellation_and_mixed_selectors() {
    use NativeScalarOp::{U64Add as Add, U64Mul as Mul, U64Sub as Sub};
    let x = coordinate(0);
    let y = coordinate(1);
    let backwards = binary(Sub, capture(7), x.clone());
    assert_eq!(coefficient(&backwards, 0), Some(-1));
    assert!(decreasing_inner(&operand(vec![backwards.clone()])));
    assert!(!decreasing_inner(&operand(vec![binary(
        Sub,
        x.clone(),
        constant(1)
    )])));
    assert!(decreasing_inner(&operand(vec![binary(
        Sub,
        capture(7),
        binary(Mul, x.clone(), constant(2))
    )])));
    assert!(decreasing_inner(&operand(vec![binary(
        Add,
        binary(Sub, capture(7), binary(Mul, x.clone(), constant(2))),
        x.clone()
    )])));
    assert!(!decreasing_inner(&operand(vec![binary(
        Sub,
        capture(7),
        binary(Mul, x.clone(), capture(8))
    )])));
    assert!(!decreasing_inner(&operand(vec![binary(
        Sub,
        x.clone(),
        x.clone()
    )])));
    assert!(decreasing_inner(&operand(vec![
        backwards.clone(),
        y.clone()
    ])));
    assert!(decreasing_inner(&operand(vec![y, backwards.clone()])));
    assert!(!decreasing_inner(&operand(vec![x.clone(), backwards])));
    let overflow = binary(Mul, binary(Mul, x, constant(u64::MAX)), constant(u64::MAX));
    assert_eq!(coefficient(&overflow, 0), None);
    assert!(!decreasing_inner(&operand(vec![overflow])));
    assert_eq!(literal(&binary(Add, constant(u64::MAX), constant(1))), None);
    assert_eq!(literal(&binary(Sub, constant(0), constant(1))), None);
    assert_eq!(literal(&binary(Mul, constant(u64::MAX), constant(2))), None);
}
fn compile(mut function: Function, name: &str) -> (cranelift_jit::JITModule, *const u8, String) {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    function.signature.call_conv = module.make_signature().call_conv;
    let mut context = module.make_context();
    context.func = function;
    context.set_disasm(true);
    let id = module
        .declare_function(name, Linkage::Local, &context.func.signature)
        .unwrap();
    module.define_function(id, &mut context).unwrap();
    let asm = context
        .compiled_code()
        .unwrap()
        .vcode
        .as_ref()
        .unwrap()
        .clone();
    assert!(!asm.contains("fmadd") && !asm.contains("fmla"), "{asm}");
    module.finalize_definitions().unwrap();
    let ptr = module.get_finalized_function(id);
    (module, ptr, asm)
}
type Pair = unsafe extern "C" fn(*const f64, *mut u64, u64, i64) -> u64;
fn pair(reverse: bool) -> (cranelift_jit::JITModule, Pair, String) {
    let mut f = Function::new();
    f.signature.params = vec![AbiParam::new(types::I64); 4];
    f.signature.returns = vec![AbiParam::new(types::I64)];
    let mut context = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut f, &mut context);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let a = b.block_params(entry).to_vec();
        let zero = b.ins().iconst(types::I64, 0);
        let prepared = Prepared {
            pointer: a[0],
            inner_step: a[3],
            outer_step: zero,
            outer_dependent: false,
            inner_dependent: true,
            inner_reverse: reverse,
        };
        let active = b.create_block();
        let empty = b.create_block();
        let any = b.ins().icmp_imm(IntCC::NotEqual, a[2], 0);
        b.ins().brif(any, active, &[], empty, &[]);
        b.switch_to_block(empty);
        let mark = b.ins().iconst(types::I64, 2);
        b.ins().return_(&[mark]);
        b.switch_to_block(active);
        let one = b.create_block();
        let two = b.create_block();
        let enough = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, a[2], 2);
        b.ins().brif(enough, two, &[], one, &[]);
        b.switch_to_block(one);
        let value = prepared.cell(&mut b, zero, zero, false);
        b.ins().store(MemFlags::new(), value, a[1], 0);
        b.ins().return_(&[zero]);
        b.switch_to_block(two);
        let packed = b.create_block();
        let scalar = b.create_block();
        let eligible = prepared.packed_inner(&mut b);
        b.ins().brif(eligible, packed, &[], scalar, &[]);
        b.switch_to_block(packed);
        let value = prepared.cell(&mut b, zero, zero, true);
        b.ins().store(MemFlags::new(), value, a[1], 0);
        let mark = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[mark]);
        b.switch_to_block(scalar);
        let first = prepared.cell(&mut b, zero, zero, false);
        b.ins().store(MemFlags::new(), first, a[1], 0);
        let at = b.ins().iconst(types::I64, 1);
        let second = prepared.cell(&mut b, at, zero, false);
        b.ins().store(MemFlags::new(), second, a[1], 8);
        b.ins().return_(&[zero]);
        b.seal_all_blocks();
        b.finalize();
    }
    let (m, p, a) = compile(
        f,
        if reverse {
            "reverse_pair"
        } else {
            "forward_pair"
        },
    );
    // SAFETY: four exact machine-word arguments and one word result.
    let k = unsafe { core::mem::transmute::<*const u8, Pair>(p) };
    (m, k, a)
}
#[test]
fn reverse_affine_cells_executable_pair_marker_exact_ieee_bits_unaligned_tails_and_stride_fallback()
{
    let bits = [
        0u64,
        0x8000_0000_0000_0000,
        1,
        0x8000_0000_0000_0001,
        f64::MAX.to_bits(),
        f64::INFINITY.to_bits(),
        0x7ff8_1234_5678_abcd,
        0xfff0_1234_5678_abcd,
    ];
    let sentinel = 0xbad0_bad0_bad0_bad0;
    for reverse in [false, true] {
        let (_module, k, asm) = pair(reverse);
        if reverse {
            assert!(
                asm.contains("ext") || asm.contains("shuffle") || asm.contains("shuf"),
                "lane reversal:{asm}"
            );
        }
        for misalign in [0usize, 1, 8] {
            let mut bytes = vec![0x5a; misalign + bits.len() * 8 + 16];
            for (i, value) in bits.iter().enumerate() {
                bytes[misalign + i * 8..misalign + (i + 1) * 8]
                    .copy_from_slice(&value.to_ne_bytes());
            }
            for step in [8i64, -8, 16, -16, 0] {
                for first in 0..bits.len() {
                    let second = first as i64 + step / 8;
                    if !(0..bits.len() as i64).contains(&second) {
                        continue;
                    }
                    let second = second as usize;
                    for count in [0, 1, 2, 3] {
                        let mut out = [sentinel; 4];
                        let pointer = if count == 0 {
                            core::ptr::null()
                        } else {
                            bytes
                                .as_ptr()
                                .wrapping_add(misalign + first * 8)
                                .cast::<f64>()
                        };
                        // SAFETY: all reached cells lie in this live byte bank; JIT loads permit unaligned addresses. Output has two disjoint writable words.
                        let marker = unsafe { k(pointer, out.as_mut_ptr().add(1), count, step) };
                        let eligible = step == if reverse { -8 } else { 8 };
                        assert_eq!(
                            marker,
                            if count == 0 {
                                2
                            } else if count >= 2 && eligible {
                                1
                            } else {
                                0
                            }
                        );
                        assert_eq!(out[0], sentinel);
                        assert_eq!(out[3], sentinel);
                        if count > 0 {
                            assert_eq!(out[1], bits[first]);
                        } else {
                            assert_eq!(out[1], sentinel);
                        }
                        if count >= 2 {
                            assert_eq!(out[2], bits[second]);
                        } else {
                            assert_eq!(out[2], sentinel);
                        }
                    }
                }
            }
        }
    }
}
const SOURCE: &str =
    "a := values<[f64]>\n[a[i] + alpha<f64> * a[bound<u64> - i] | i <- first<u64>..last<u64>]\n";
const STRIDED: &str = "a := values<[f64]>\n[a[i] + alpha<f64> * a[bound<u64> - i * 2u64] | i <- first<u64>..last<u64>]\n";
const UNKNOWN: &str = "a := values<[f64]>\n[a[i] + alpha<f64> * a[bound<u64> - i * scale<u64>] | i <- first<u64>..last<u64>]\n";
type Map = unsafe extern "C" fn(
    *mut Frame,
    *const f64,
    *mut u64,
    u64,
    u64,
    u64,
    u64,
    u64,
    u64,
    u64,
) -> u64;
fn map(source: &str) -> (cranelift_jit::JITModule, Map, String) {
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0x52455646), Revision(1), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
    let catalog = mech_stdlib::source_catalog();
    let artifact = mech_engine::CanonicalSourceFrontend
        .compile_document_with_catalog(
            &DocumentSyntax::cast(parsed.syntax()).unwrap(),
            catalog.clone(),
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
    let plan =
        mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog).unwrap();
    let layout =
        crate::native_artifact::program::prepare::numeric_maps::Layout::derive(&plan).unwrap();
    let region=layout.regions.iter().find(|r|r.rectangle.is_none()&&crate::native_artifact::program::prepare::numeric_maps::dots::CellProgram::derive(&plan,r).is_some()).unwrap();
    assert_eq!(region.matrices.len(), 1);
    let mut f = Function::new();
    f.signature.params = vec![AbiParam::new(types::I64); 10];
    f.signature.returns = vec![AbiParam::new(types::I64)];
    let mut context = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut f, &mut context);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let a = b.block_params(entry).to_vec();
        let slow = b.create_block();
        let complete = b.create_block();
        let zero = b.ins().iconst(types::I64, 0);
        let one = b.ins().iconst(types::I64, 1);
        let (n, overflow) = b.ins().umul_overflow(a[3], a[4]);
        let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        super::super::require(&mut b, good, slow);
        for cells in [n, a[6]] {
            let good = b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual,
                cells,
                (isize::MAX as u64 / 8) as i64,
            );
            super::super::require(&mut b, good, slow);
        }
        for (pointer, cells) in [(a[1], n), (a[2], a[6])] {
            let empty = b.ins().icmp_imm(IntCC::Equal, cells, 0);
            let nonnull = b.ins().icmp_imm(IntCC::NotEqual, pointer, 0);
            let good = b.ins().bor(empty, nonnull);
            super::super::require(&mut b, good, slow);
            let bytes = b.ins().imul_imm(cells, 8);
            let (_, overflow) = b.ins().uadd_overflow(pointer, bytes);
            let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
            super::super::require(&mut b, good, slow);
        }
        let tail = b.ins().iadd_imm(a[6], -1);
        let (_, overflow) = b.ins().uadd_overflow(a[5], tail);
        let empty = b.ins().icmp_imm(IntCC::Equal, a[6], 0);
        let no_overflow = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        let good = b.ins().bor(empty, no_overflow);
        super::super::require(&mut b, good, slow);
        let last = b.ins().iadd(a[5], a[6]);
        let mut captures = BTreeMap::new();
        for &id in &region.captures {
            let word =
                if let Some(input) = plan.inputs().iter().find(|input| input.value().get() == id) {
                    let name = mech_engine::decode_source_input_name(input.name()).unwrap();
                    match name.as_str() {
                        "alpha" => a[9],
                        "bound" => a[7],
                        "scale" => a[8],
                        "first" => a[5],
                        "last" => last,
                        _ => panic!("capture{name}"),
                    }
                } else {
                    let constant = plan
                        .constants()
                        .iter()
                        .find(|c| c.value().get() == id)
                        .unwrap_or_else(|| panic!("capture{id}"));
                    let mech_core::ValueData::U64(value) = constant.constant().data() else {
                        panic!("capture{id} is not U64")
                    };
                    b.ins().iconst(types::I64, *value as i64)
                };
            captures.insert(id, word);
        }
        super::super::cells::emit(
            &mut b,
            a[0],
            region,
            &plan,
            &captures,
            &[(a[1], n, a[3], a[4])],
            a[5],
            a[6],
            a[6],
            one,
            one,
            a[2],
            None,
            None,
            complete,
        )
        .unwrap();
        b.ins().jump(slow, &[]);
        b.switch_to_block(slow);
        b.ins().return_(&[one]);
        b.switch_to_block(complete);
        b.ins().return_(&[zero]);
        b.seal_all_blocks();
        b.finalize();
    }
    let (m, p, a) = compile(f, "reverse_affine_map");
    // SAFETY: ten exact words and one word status; retained executable module.
    let k = unsafe { core::mem::transmute::<*const u8, Map>(p) };
    (m, k, a)
}
fn physical(index: usize, rows: usize, columns: usize) -> usize {
    (index % rows) * columns + index / rows
}
#[test]
fn reverse_affine_cells_complete_dynamic_maps_rows_columns_strides_and_exact_tail_arithmetic() {
    let sentinel = 0xbad0_bad0_bad0_bad0;
    for (source, multiplier, scale) in [
        (SOURCE, 1usize, 1u64),
        (STRIDED, 2, 1),
        (UNKNOWN, 1, 1),
        (UNKNOWN, 2, 2),
    ] {
        let (_module, k, asm) = map(source);
        if source == SOURCE && cfg!(target_arch = "aarch64") {
            assert!(asm.contains(".2d") || asm.contains("f64x2"), "{asm}");
        }
        for n in [1usize, 2, 3, 5, 8, 9, 17] {
            for (rows, cols) in [(1, n), (n, 1)] {
                let values = (0..n).map(|i| i as f64 * 0.125 - 0.75).collect::<Vec<_>>();
                let alpha = 0.375f64;
                let bound = n + 1;
                for count in 0..=n / multiplier {
                    let mut out = vec![sentinel; count + 2];
                    let mut frame = Frame::default();
                    // SAFETY: current exact live banks and disjoint scratch; every reached index is in the admitted span.
                    let status = unsafe {
                        k(
                            &mut frame,
                            values.as_ptr(),
                            out.as_mut_ptr().add(1),
                            rows as u64,
                            cols as u64,
                            1,
                            count as u64,
                            bound as u64,
                            scale,
                            alpha.to_bits(),
                        )
                    };
                    assert_eq!(status, 0, "n{n},count{count},mult{multiplier}");
                    assert_eq!(frame.next, count as u64);
                    assert_eq!(out[0], sentinel);
                    assert_eq!(*out.last().unwrap(), sentinel);
                    for at in 0..count {
                        let i = at + 1;
                        let left = values[physical(i - 1, rows, cols)];
                        let right = values[physical(bound - multiplier * i - 1, rows, cols)];
                        let term = std::hint::black_box(alpha * right);
                        let expected = std::hint::black_box(left + term);
                        assert_eq!(out[at + 1], expected.to_bits());
                    }
                }
            }
        }
    }
    let (_module, k, _) = map(SOURCE);
    let values = (0..12).map(|i| i as f64 * 0.25).collect::<Vec<_>>();
    let mut out = [sentinel; 5];
    let mut frame = Frame::default();
    // SAFETY: one same-column affine physical segment in a non-vector matrix, requiring nonunit scalar strides.
    assert_eq!(
        unsafe {
            k(
                &mut frame,
                values.as_ptr(),
                out.as_mut_ptr().add(1),
                3,
                4,
                1,
                3,
                4,
                1,
                0.5f64.to_bits(),
            )
        },
        0
    );
    for at in 0..3 {
        let i = at + 1;
        let term = std::hint::black_box(0.5 * values[physical(4 - i - 1, 3, 4)]);
        assert_eq!(
            out[at + 1],
            (values[physical(i - 1, 3, 4)] + term).to_bits()
        );
    }
    assert_eq!(out[0], sentinel);
    assert_eq!(out[4], sentinel);
}
#[test]
fn reverse_affine_cells_null_inactive_bad_bounds_overflow_alias_and_nonfinite_never_publish() {
    let (_module, k, _) = map(SOURCE);
    let sentinel = 0xbad0_bad0_bad0_bad0;
    let mut frame = Frame::default();
    // SAFETY: empty window cannot touch either null pointer.
    assert_eq!(
        unsafe {
            k(
                &mut frame,
                core::ptr::null(),
                core::ptr::null_mut(),
                0,
                0,
                1,
                0,
                1,
                1,
                1f64.to_bits(),
            )
        },
        0
    );
    assert_eq!(frame.next, 0);
    let mut values = [1f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let before = values.map(f64::to_bits);
    for (first, count, bound) in [(0, 2, 7), (1, 2, 0), (1, 2, u64::MAX), (u64::MAX, 2, 7)] {
        let mut out = [sentinel; 8];
        frame = Frame::default();
        // SAFETY: allocated complete banks; invalid arithmetic/index ranges must decline before completion.
        assert_eq!(
            unsafe {
                k(
                    &mut frame,
                    values.as_ptr(),
                    out.as_mut_ptr().add(1),
                    6,
                    1,
                    first,
                    count,
                    bound,
                    1,
                    0.5f64.to_bits(),
                )
            },
            1
        );
        assert_eq!(frame.next, 0);
        assert!(out.iter().all(|&v| v == sentinel));
    }
    frame = Frame::default();
    // SAFETY: exact alias is presented solely to verify rejection before any store.
    assert_eq!(
        unsafe {
            k(
                &mut frame,
                values.as_ptr(),
                values.as_mut_ptr().cast(),
                6,
                1,
                1,
                6,
                7,
                1,
                0.5f64.to_bits(),
            )
        },
        1
    );
    assert_eq!(values.map(f64::to_bits), before);
    assert_eq!(frame.next, 0);
    for bits in [
        f64::INFINITY.to_bits(),
        0x7ff8_1234_5678_abcd,
        0xfff0_1234_5678_abcd,
    ] {
        values[4] = f64::from_bits(bits);
        let snapshot = values.map(f64::to_bits);
        let mut out = [sentinel; 8];
        frame = Frame::default();
        // SAFETY: complete private scratch; nonfinite result may write private cells but grants no publication certificate.
        assert_eq!(
            unsafe {
                k(
                    &mut frame,
                    values.as_ptr(),
                    out.as_mut_ptr().add(1),
                    6,
                    1,
                    1,
                    6,
                    7,
                    1,
                    0.5f64.to_bits(),
                )
            },
            1
        );
        assert_eq!(frame.next, 0);
        assert_eq!(out[0], sentinel);
        assert_eq!(out[7], sentinel);
        assert_eq!(values.map(f64::to_bits), snapshot);
    }
}
