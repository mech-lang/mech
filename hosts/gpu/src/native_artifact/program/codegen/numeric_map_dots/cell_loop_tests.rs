use super::*;
use cranelift_codegen::ir::{AbiParam, Function};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};
type Counted = unsafe extern "C" fn(*const f64, *mut u64, u64, u64, u64) -> u64;
fn compile_counted(selector: &str) -> (cranelift_jit::JITModule, Counted) {
    let source = format!(
        "a := input<[f64]>\n[[2.0 * a[i,{selector}] + 1.0 | i <- 1u64..=last_row<u64>]' | j <- 1u64..=last_column<u64>]\n"
    );
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0x4c4f4f50), Revision(1), source.as_str()).unwrap(),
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
    let region = layout
        .regions
        .iter()
        .find(|r| r.rectangle.is_some() && CellProgram::derive(&plan, r).is_some())
        .unwrap();
    let recipe = CellProgram::derive(&plan, region).unwrap();
    assert_eq!(recipe.paths.len(), 1);
    assert_eq!(region.matrices.len(), 1);
    let mut f = Function::new();
    f.signature.params = vec![AbiParam::new(types::I64); 5];
    f.signature.returns = vec![AbiParam::new(types::I64)];
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut f, &mut fc);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let a = b.block_params(entry).to_vec();
        let slow = b.create_block();
        let arithmetic = b.create_block();
        b.append_block_param(arithmetic, types::I64);
        let captures = region
            .captures
            .iter()
            .map(|&id| (id, a[3]))
            .collect::<BTreeMap<_, _>>();
        let context = Context {
            plan: &plan,
            captures: &captures,
            slow,
            arithmetic,
        };
        let one = b.ins().iconst(types::I64, 1);
        let zero = b.ins().iconst(types::I64, 0);
        let visits = b.declare_var(types::I64);
        b.def_var(visits, zero);
        let cells = b.ins().imul(a[2], a[4]);
        let masks = ResultMasks::new(&mut b);
        // This wrapper supplies exact disjoint live banks; production's outer
        // emitter retains owner/span admission and scratch certification.
        window(
            &mut b,
            &context,
            masks,
            &recipe.paths[0],
            &[(a[0], cells, a[2], a[4])],
            [one, one],
            [a[3], a[2]],
            [one, one],
            a[3],
            true,
            a[1],
            Some(visits),
        )
        .unwrap();
        masks.validate(&mut b, slow);
        let visits = b.use_var(visits);
        b.ins().return_(&[visits]);
        b.switch_to_block(arithmetic);
        b.ins().jump(slow, &[]);
        b.switch_to_block(slow);
        let declined = b.ins().iconst(types::I64, -1);
        b.ins().return_(&[declined]);
        b.seal_all_blocks();
        b.finalize();
    }
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    f.signature.call_conv = module.make_signature().call_conv;
    let id = module
        .declare_function("counted_affine_loop_dispatch", Linkage::Local, &f.signature)
        .unwrap();
    let mut ctx = module.make_context();
    ctx.func = f;
    ctx.set_disasm(true);
    module.define_function(id, &mut ctx).unwrap();
    let asm = ctx.compiled_code().unwrap().vcode.as_ref().unwrap();
    assert!(!asm.contains("fmadd") && !asm.contains("fmla"), "{asm}");
    module.finalize_definitions().unwrap();
    // SAFETY: exact five-word C signature; module retained throughout calls.
    let kernel =
        unsafe { core::mem::transmute::<*const u8, Counted>(module.get_finalized_function(id)) };
    (module, kernel)
}
#[test]
fn affine_map_loop_dispatch_once_per_row_forward_reverse_strided_invariant_exact_bits_tails_null_and_canaries()
 {
    let sentinel = 0xbad0_bad0_bad0_bad0;
    let words = [
        1e16f64,
        1.0,
        -1e16,
        -0.0,
        0.0,
        f64::from_bits(1),
        2.5,
        -3.25,
    ];
    for (kind, selector) in [
        "j",
        "last_column<u64> - j + 1u64",
        "2u64 * j",
        "2u64 * (last_column<u64> - j + 1u64)",
        "1u64",
    ]
    .into_iter()
    .enumerate()
    {
        let (_module, kernel) = compile_counted(selector);
        for rows in [0usize, 1, 2, 3, 5] {
            for columns in [0usize, 1, 2, 3, 7, 8] {
                let input_columns = match kind {
                    2 | 3 => columns * 2,
                    4 => 1,
                    _ => columns,
                };
                let mut input = vec![0xa5u8; rows * input_columns * 8 + 2];
                for i in 0..rows * input_columns {
                    input[1 + i * 8..1 + (i + 1) * 8]
                        .copy_from_slice(&words[i % words.len()].to_ne_bytes());
                }
                let before = input.clone();
                let mut out = vec![sentinel; rows * columns + 2];
                let empty = rows == 0 || columns == 0;
                let p = if empty {
                    core::ptr::null()
                } else {
                    unsafe { input.as_ptr().add(1).cast() }
                };
                let output = if empty {
                    core::ptr::null_mut()
                } else {
                    unsafe { out.as_mut_ptr().add(1) }
                };
                // SAFETY: deliberately unaligned immutable input and disjoint
                // output cover every reached cell. Empty kernels use null.
                let visits =
                    unsafe { kernel(p, output, rows as u64, columns as u64, input_columns as u64) };
                assert_eq!(
                    visits,
                    if empty { 0 } else { rows as u64 },
                    "{selector}, {rows}/{columns}"
                );
                for row in 0..rows {
                    for column in 0..columns {
                        let source = match kind {
                            0 => column,
                            1 => columns - column - 1,
                            2 => 2 * column + 1,
                            3 => 2 * (columns - column) - 1,
                            4 => 0,
                            _ => unreachable!(),
                        };
                        let value = words[(row * input_columns + source) % words.len()];
                        let product = std::hint::black_box(2.0 * value);
                        let expected = std::hint::black_box(product + 1.0);
                        assert_eq!(
                            out[1 + row * columns + column],
                            expected.to_bits(),
                            "{selector}, {rows}/{columns}, cell{row}/{column}"
                        );
                    }
                }
                assert_eq!(out[0], sentinel);
                assert_eq!(*out.last().unwrap(), sentinel);
                assert_eq!(input, before);
            }
        }
    }
}
#[test]
fn affine_map_loop_dispatch_preserves_preflight_decline_and_private_nonfinite_boundary() {
    let sentinel = 0xbad0_bad0_bad0_bad0;
    let (_module, kernel) = compile_counted("2u64 * j");
    let values = vec![1.0f64; 3 * 5];
    let mut out = vec![sentinel; 3 * 3 + 2];
    // SAFETY: required final column6 exceeds admitted width5; complete corner
    // preflight must decline before any private store or loop dispatch.
    assert_eq!(
        unsafe { kernel(values.as_ptr(), out.as_mut_ptr().add(1), 3, 3, 5) },
        u64::MAX
    );
    assert!(out.iter().all(|&x| x == sentinel));
    let (_module, kernel) = compile_counted("j");
    for bad in [0usize, 7, 14] {
        let mut values = vec![1.0f64; 15];
        values[bad] = f64::from_bits(0x7ff0_0000_0000_1234);
        let before = values.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        let mut out = vec![sentinel; 17];
        // SAFETY: exact disjoint banks; no complete scratch authority is
        // granted when any early/middle/late private result is nonfinite.
        assert_eq!(
            unsafe { kernel(values.as_ptr(), out.as_mut_ptr().add(1), 3, 5, 5) },
            u64::MAX
        );
        assert_eq!(out[0], sentinel);
        assert_eq!(*out.last().unwrap(), sentinel);
        assert_eq!(
            values.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            before
        );
    }
}
