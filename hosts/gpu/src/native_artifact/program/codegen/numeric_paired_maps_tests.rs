use super::*;
use cranelift_codegen::ir::{AbiParam, Function};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};

type Kernel = unsafe extern "C" fn(*mut u64, *const u64, u64, u64);
fn recipe() -> Recipe {
    let path = |values, result| CellPath {
        predicates: vec![],
        edges: vec![],
        reads: vec![],
        values,
        result,
    };
    Recipe {
        cutoff: 0,
        active: path(
            vec![
                CellValue::Read(0),
                CellValue::Capture(7),
                CellValue::Read(1),
                CellValue::Binary(Op::F64Mul, [1, 2]),
                CellValue::Binary(Op::F64Add, [0, 3]),
            ],
            4,
        ),
        endpoint: path(vec![CellValue::Capture(7)], 0),
        reads: vec![Read::Current, Read::Reflected],
    }
}
fn function(paired: bool) -> Function {
    let mut f = Function::new();
    f.signature.params = vec![AbiParam::new(types::I64); 4];
    let mut ctx = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut f, &mut ctx);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let args = b.block_params(entry).to_vec();
        let alpha = b.ins().bitcast(types::F64, MemFlags::new(), args[3]);
        let captures = BTreeMap::from([(7, alpha)]);
        let recipe = recipe();
        if paired {
            emit_body(&mut b, &recipe, args[0], args[2], &captures).unwrap();
        } else {
            // Independent old-bank output traversal, preserving the same scalar DAG.
            let head = b.create_block();
            let body = b.create_block();
            let done = b.create_block();
            b.append_block_param(head, types::I64);
            let one = b.ins().iconst(types::I64, 1);
            b.ins().jump(head, &[one.into()]);
            b.switch_to_block(head);
            let i = b.block_params(head)[0];
            let more = b.ins().icmp(IntCC::UnsignedLessThan, i, args[2]);
            b.ins().brif(more, body, &[], done, &[]);
            b.switch_to_block(body);
            let j = b.ins().isub(args[2], i);
            let a = address(&mut b, args[1], i);
            let c = address(&mut b, args[1], j);
            // Match the source scalar word transport, including both bitcasts.
            let old = b.ins().load(types::I64, MemFlags::new(), a, 0);
            let reflected = b.ins().load(types::I64, MemFlags::new(), c, 0);
            let reflected = b.ins().bitcast(types::F64, MemFlags::new(), reflected);
            let product = f64_arithmetic(&mut b, Op::F64Mul, alpha, reflected);
            let product_word = b.ins().bitcast(types::I64, MemFlags::new(), product);
            let old = b.ins().bitcast(types::F64, MemFlags::new(), old);
            let product = b.ins().bitcast(types::F64, MemFlags::new(), product_word);
            let result = f64_arithmetic(&mut b, Op::F64Add, old, product);
            let result = b.ins().bitcast(types::I64, MemFlags::new(), result);
            let out = address(&mut b, args[0], i);
            b.ins().store(MemFlags::new(), result, out, 0);
            let next = b.ins().iadd_imm(i, 1);
            b.ins().jump(head, &[next.into()]);
            b.switch_to_block(done);
            let out = address(&mut b, args[0], args[2]);
            b.ins().store(MemFlags::new(), alpha, out, 0);
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    f
}
fn compile(f: Function) -> (cranelift_jit::JITModule, Kernel) {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut ctx = module.make_context();
    ctx.func = f;
    ctx.func.signature.call_conv = module.make_signature().call_conv;
    let id = module
        .declare_function("paired_map_test", Linkage::Local, &ctx.func.signature)
        .unwrap();
    module.define_function(id, &mut ctx).unwrap();
    module.finalize_definitions().unwrap();
    // SAFETY: the generated entry has exactly the four declared word arguments.
    let entry =
        unsafe { core::mem::transmute::<*const u8, Kernel>(module.get_finalized_function(id)) };
    (module, entry)
}
#[test]
fn paired_maps_real_cranelift_pairs_centers_endpoint_suffix_and_ieee_bits() {
    let (_pm, paired) = compile(function(true));
    let (_om, old) = compile(function(false));
    let patterns = [
        0u64,
        (-0.0f64).to_bits(),
        1,
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        0x7ff8_0000_0000_0123,
        0x7ff8_0000_0000_0456,
        0x7ff0_0000_0000_0001,
        f64::MAX.to_bits(),
        1.5f64.to_bits(),
        (-2.0f64).to_bits(),
    ];
    // Generated loads/stores must work on unaligned current and old banks.
    let mut source = vec![0xabu8; 162];
    for (i, bits) in (0..20).map(|i| patterns[i % patterns.len()]).enumerate() {
        source[1 + i * 8..1 + (i + 1) * 8].copy_from_slice(&bits.to_ne_bytes());
    }
    let mut fast_bytes = source.clone();
    let mut expected_bytes = source.clone();
    // SAFETY: byte allocations contain all accessed words; the generated loads
    // and stores are explicitly unaligned, and no Rust word dereference occurs.
    unsafe {
        old(
            expected_bytes.as_mut_ptr().add(1).cast(),
            source.as_ptr().add(1).cast(),
            16,
            1.5f64.to_bits(),
        );
        paired(
            fast_bytes.as_mut_ptr().add(1).cast(),
            core::ptr::null(),
            16,
            1.5f64.to_bits(),
        );
    }
    assert_eq!(fast_bytes, expected_bytes);
    for cutoff in 2..=18u64 {
        for offset in 0..patterns.len() {
            for alpha in [
                1.5f64.to_bits(),
                0x7ff8_0000_0000_0789,
                0x7ff0_0000_0000_0002,
            ] {
                let original = (0..20)
                    .map(|i| patterns[(i + offset) % patterns.len()])
                    .collect::<Vec<_>>();
                let mut fast = original.clone();
                let mut expected = original.clone();
                // SAFETY: cutoff is within both 20-word allocations and no output overlaps the old bank.
                unsafe {
                    old(expected.as_mut_ptr(), original.as_ptr(), cutoff, alpha);
                    paired(fast.as_mut_ptr(), core::ptr::null(), cutoff, alpha);
                }
                assert_eq!(
                    fast, expected,
                    "cutoff={cutoff} offset={offset} alpha={alpha:x}"
                );
            }
        }
    }
}

/// General Cranelift loops, independent of any source fixture: each loop has
/// an exit sibling and an observable body, both using the same invariant FDIV.
fn context_loop_fixture(nested: bool, enabled: bool) -> Function {
    let mut f = Function::new();
    f.egraph_restore_dominator_loop_context = enabled;
    f.signature.params = vec![AbiParam::new(types::I64); 4];
    let mut frontend = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut f, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let args = b.block_params(entry).to_vec();
        let left = b.ins().bitcast(types::F64, MemFlags::new(), args[2]);
        let right = b.ins().bitcast(types::F64, MemFlags::new(), args[3]);
        let quotient = b.ins().fdiv(left, right);
        let zero = b.ins().iconst(types::I64, 0);
        let outer = b.create_block();
        let outer_body = b.create_block();
        let outer_exit = b.create_block();
        b.append_block_param(outer, types::I64);
        b.ins().jump(outer, &[zero.into()]);
        b.switch_to_block(outer);
        let i = b.block_params(outer)[0];
        let more = b.ins().icmp(IntCC::UnsignedLessThan, i, args[1]);
        b.ins().brif(more, outer_body, &[], outer_exit, &[]);
        b.switch_to_block(outer_body);
        if nested {
            let inner = b.create_block();
            let inner_body = b.create_block();
            let inner_exit = b.create_block();
            b.append_block_param(inner, types::I64);
            b.ins().jump(inner, &[zero.into()]);
            b.switch_to_block(inner);
            let j = b.block_params(inner)[0];
            let more = b.ins().icmp(IntCC::UnsignedLessThan, j, args[1]);
            b.ins().brif(more, inner_body, &[], inner_exit, &[]);
            b.switch_to_block(inner_body);
            // Distinct addresses preserve the effect and loop structure.
            let row = b.ins().imul_imm(i, 8);
            let index = b.ins().iadd(row, j);
            let offset = b.ins().ishl_imm(index, 3);
            let ptr = b.ins().iadd(args[0], offset);
            b.ins().store(MemFlags::new(), quotient, ptr, 0);
            let next = b.ins().iadd_imm(j, 1);
            b.ins().jump(inner, &[next.into()]);
            b.switch_to_block(inner_exit);
            b.ins().store(MemFlags::new(), quotient, args[0], 512);
        } else {
            let offset = b.ins().ishl_imm(i, 3);
            let ptr = b.ins().iadd(args[0], offset);
            b.ins().store(MemFlags::new(), quotient, ptr, 0);
        }
        let next = b.ins().iadd_imm(i, 1);
        b.ins().jump(outer, &[next.into()]);
        b.switch_to_block(outer_exit);
        b.ins().store(MemFlags::new(), quotient, args[0], 520);
        // A second sibling loop verifies that leaving one loop does not leak
        // its scope into the next; its exit also consumes the invariant.
        let second = b.create_block();
        let second_body = b.create_block();
        let second_exit = b.create_block();
        b.append_block_param(second, types::I64);
        b.ins().jump(second, &[zero.into()]);
        b.switch_to_block(second);
        let j = b.block_params(second)[0];
        let more = b.ins().icmp(IntCC::UnsignedLessThan, j, args[1]);
        b.ins().brif(more, second_body, &[], second_exit, &[]);
        b.switch_to_block(second_body);
        let offset = b.ins().ishl_imm(j, 3);
        let ptr = b.ins().iadd(args[0], offset);
        b.ins().store(MemFlags::new(), quotient, ptr, 528);
        let next = b.ins().iadd_imm(j, 1);
        b.ins().jump(second, &[next.into()]);
        b.switch_to_block(second_exit);
        b.ins().store(MemFlags::new(), quotient, args[0], 592);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    f
}
fn context_loop_divisions_in_loops(nested: bool, enabled: bool) -> usize {
    let module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut context = module.make_context();
    context.func = context_loop_fixture(nested, enabled);
    context.func.signature.call_conv = module.make_signature().call_conv;
    context.verify(module.isa()).unwrap();
    context
        .optimize(
            module.isa(),
            &mut cranelift_codegen::control::ControlPlane::default(),
        )
        .unwrap();
    context.verify(module.isa()).unwrap();
    context.flowgraph();
    context.compute_loop_analysis();
    context
        .func
        .layout
        .blocks()
        .filter(|&block| context.loop_analysis.innermost_loop(block).is_some())
        .flat_map(|block| context.func.layout.block_insts(block))
        .filter(|&inst| {
            context.func.dfg.insts[inst].opcode() == cranelift_codegen::ir::Opcode::Fdiv
        })
        .count()
}

type ContextLoopKernel = unsafe extern "C" fn(*mut u64, u64, u64, u64);
fn compile_context_loop(f: Function) -> (cranelift_jit::JITModule, ContextLoopKernel) {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut context = module.make_context();
    context.func = f;
    context.func.signature.call_conv = module.make_signature().call_conv;
    let id = module
        .declare_function(
            "dominator_loop_scope",
            Linkage::Local,
            &context.func.signature,
        )
        .unwrap();
    module.define_function(id, &mut context).unwrap();
    module.finalize_definitions().unwrap();
    // SAFETY: the generated function has the declared four-word signature.
    let entry = unsafe {
        core::mem::transmute::<*const u8, ContextLoopKernel>(module.get_finalized_function(id))
    };
    (module, entry)
}
#[test]
fn paired_maps_egraph_loop_context_restores_exit_siblings_and_nested_loops() {
    let mut witnessed_legacy_issue = false;
    for nested in [false, true] {
        let old = context_loop_divisions_in_loops(nested, false);
        let fixed = context_loop_divisions_in_loops(nested, true);
        witnessed_legacy_issue |= old > 0;
        assert_eq!(
            fixed, 0,
            "invariant FDIV remained inside a loop; nested={nested}"
        );
        let (_off_module, off) = compile_context_loop(context_loop_fixture(nested, false));
        let (_on_module, on) = compile_context_loop(context_loop_fixture(nested, true));
        for count in [0u64, 1, 4, 7] {
            for (a, b) in [
                (7.0f64.to_bits(), 2.0f64.to_bits()),
                (0x7ff8_0000_0000_0123, 0x7ff8_0000_0000_0456),
                ((-0.0f64).to_bits(), 0.0f64.to_bits()),
            ] {
                let mut expected = [0xdead_beef_dead_beefu64; 80];
                let mut actual = expected;
                // SAFETY: every addressed cell is within the 80-word output.
                unsafe {
                    off(expected.as_mut_ptr(), count, a, b);
                    on(actual.as_mut_ptr(), count, a, b);
                }
                assert_eq!(actual, expected, "nested={nested}, count={count}");
                assert_eq!(actual[79], 0xdead_beef_dead_beef);
            }
        }
    }
    assert!(
        witnessed_legacy_issue,
        "the fixture must actually exercise the lost-loop-context regression"
    );
}
#[test]
fn paired_maps_egraph_loop_context_flag_defaults_resets_and_participates_in_identity() {
    use std::hash::{Hash, Hasher};
    let mut f = Function::new();
    assert!(!f.egraph_restore_dominator_loop_context);
    let mut off = std::collections::hash_map::DefaultHasher::new();
    f.stencil.hash(&mut off);
    let off = off.finish();
    f.egraph_restore_dominator_loop_context = true;
    let mut on = std::collections::hash_map::DefaultHasher::new();
    f.stencil.hash(&mut on);
    assert_ne!(off, on.finish());
    assert!(f.stencil.clone().egraph_restore_dominator_loop_context);
    f.clear();
    assert!(!f.egraph_restore_dominator_loop_context);
}
