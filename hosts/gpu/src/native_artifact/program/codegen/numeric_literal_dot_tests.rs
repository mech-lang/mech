use super::*;
use cranelift_codegen::ir::{AbiParam, Function, Opcode};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

// The literal and dynamic branches share exactly the same stream recipes.
fn function(count: Option<u64>, rows: usize, vector: bool, options: (bool, bool)) -> Function {
    let mut f = Function::new();
    f.signature.params = vec![AbiParam::new(types::I64); 6];
    let mut state = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut f, &mut state);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let args = b.block_params(entry).to_vec();
    let left = (0..rows)
        .map(|row| {
            let pointer = b.ins().iadd_imm(args[0], (row * 1024) as i64);
            Stream {
                pointer,
                step: args[3],
                vector,
            }
        })
        .collect::<Vec<_>>();
    let right = Stream {
        pointer: args[1],
        step: args[4],
        vector: false,
    };
    let count = count.map_or(args[5], |n| b.ins().iconst(types::I64, n as i64));
    let result = emit_literal_or_loop(&mut b, &left, right, count, vector, options);
    for (row, value) in result.into_iter().enumerate() {
        b.ins().store(
            MemFlags::new(),
            value,
            args[2],
            (row * if vector { 16 } else { 8 }) as i32,
        );
    }
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    f
}
fn count(f: &Function, opcode: Opcode) -> usize {
    f.layout
        .blocks()
        .flat_map(|block| f.layout.block_insts(block))
        .filter(|&inst| f.dfg.insts[inst].opcode() == opcode)
        .count()
}
#[test]
fn literal_ordered_dot_admission_budget_and_ssa_order() {
    for vector in [false, true] {
        for n in 0..=32 {
            let f = function(Some(n), 1, vector, (true, true));
            assert_eq!(count(&f, Opcode::Fmul), n as usize);
            assert_eq!(count(&f, Opcode::Fadd), n as usize);
            assert_eq!(f.eager_f64_insts.len(), 2 * n as usize);
            let mut prior = None;
            for pair in f.eager_f64_insts.chunks_exact(2) {
                let term = f.dfg.inst_results(pair[0])[0];
                let args = f.dfg.inst_values(pair[1]).collect::<Vec<_>>();
                assert_eq!(args[1], term, "term remains the second add operand");
                if let Some(previous) = prior {
                    assert_eq!(args[0], previous, "one ordered accumulator chain");
                }
                prior = Some(f.dfg.inst_results(pair[1])[0]);
            }
            assert_eq!(f.layout.blocks().count(), 1);
        }
        for (n, rows, options) in [
            (Some(33), 1, (true, true)),
            (None, 1, (true, true)),
            (Some(32), 4, (true, true)),
            (Some(7), 1, (false, true)),
        ] {
            let f = function(n, rows, vector, options);
            assert!(f.layout.blocks().count() > 1);
            assert!(f.eager_f64_insts.is_empty());
        }
        let bare = function(Some(7), 1, vector, (true, false));
        assert_eq!(count(&bare, Opcode::Fadd), 7);
        assert!(bare.eager_f64_insts.is_empty());
    }
}

type Kernel = unsafe extern "C" fn(*const f64, *const f64, *mut u64, i64, i64, u64);
fn compile(mut f: Function) -> (JITModule, Kernel) {
    let mut module = JITModule::new(
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
    );
    f.signature.call_conv = module.make_signature().call_conv;
    let mut context = module.make_context();
    context.func = f;
    let id = module
        .declare_function("literal_dot", Linkage::Local, &context.func.signature)
        .unwrap();
    module.define_function(id, &mut context).unwrap();
    module.finalize_definitions().unwrap();
    let f = unsafe { std::mem::transmute::<*const u8, Kernel>(module.get_finalized_function(id)) };
    (module, f)
}
#[test]
fn literal_ordered_dot_native_matches_loop_ieee_and_strides() {
    let words = [
        0.0f64,
        -0.0,
        1.0,
        -1.0,
        1e16,
        -1e16,
        f64::from_bits(1),
        f64::INFINITY,
        f64::from_bits(0x7ff8_0000_0000_0037),
        f64::from_bits(0xfff0_0000_0000_0041),
    ];
    let exceptional = (0..300).map(|i| words[i % words.len()]).collect::<Vec<_>>();
    let finite = (0..300)
        .map(|i| [1e16, 1.0, -1e16, -0.0, 3.25][i % 5])
        .collect::<Vec<_>>();
    let ones = vec![1.0f64; 300];
    for vector in [false, true] {
        for n in [0, 1, 2, 3, 7, 15, 16, 20, 31, 32, 33] {
            let (_a, expanded) = compile(function(Some(n), 1, vector, (true, true)));
            let (_b, original) = compile(function(Some(n), 1, vector, (false, false)));
            for (values, rhs) in [(&finite, &ones), (&exceptional, &exceptional)] {
                for (left_step, right_step) in [(16, 8), (-16, -8), (32, 16), (-32, -16), (0, 0)] {
                    let mut a = [0xbad0_bad0_bad0_bad0; 3];
                    let mut b = a;
                    // Zero count must be valid even when neither stream has storage.
                    let left = if n == 0 {
                        std::ptr::null()
                    } else {
                        unsafe { values.as_ptr().add(150) }
                    };
                    let right = if n == 0 {
                        std::ptr::null()
                    } else {
                        unsafe { rhs.as_ptr().add(150) }
                    };
                    unsafe {
                        expanded(left, right, a.as_mut_ptr(), left_step, right_step, n);
                        original(left, right, b.as_mut_ptr(), left_step, right_step, n);
                    }
                    assert_eq!(a, b, "n={n} vector={vector} steps={left_step},{right_step}");
                    assert_eq!(a[2], 0xbad0_bad0_bad0_bad0);
                }
            }
        }
    }
}
#[test]
fn literal_dot_fp_anchors_survive_egraph_at_original_load_positions() {
    use std::hash::{Hash, Hasher};
    let module = JITModule::new(
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
    );
    for vector in [false, true] {
        let original = function(Some(7), 1, vector, (true, true));
        let marks = original.eager_f64_insts.clone();
        assert_eq!(marks.len(), 14);
        let mut clone = original.clone();
        let mut h1 = std::collections::hash_map::DefaultHasher::new();
        let mut h2 = std::collections::hash_map::DefaultHasher::new();
        original.stencil.hash(&mut h1);
        clone.stencil.hash(&mut h2);
        assert_eq!(h1.finish(), h2.finish());
        let mut unmarked = original.clone();
        unmarked.eager_f64_insts.clear();
        assert!(original.stencil != unmarked.stencil);
        let mut h3 = std::collections::hash_map::DefaultHasher::new();
        unmarked.stencil.hash(&mut h3);
        assert_ne!(h1.finish(), h3.finish());
        clone.clear();
        assert!(clone.eager_f64_insts.is_empty());
        let mut context = module.make_context();
        context.func = original;
        context.func.signature.call_conv = module.make_signature().call_conv;
        context.verify(module.isa()).unwrap();
        context
            .optimize(
                module.isa(),
                &mut cranelift_codegen::control::ControlPlane::default(),
            )
            .unwrap();
        context.verify(module.isa()).unwrap();
        let ops = context
            .func
            .layout
            .blocks()
            .flat_map(|block| context.func.layout.block_insts(block))
            .collect::<Vec<_>>();
        for (term, pair) in marks.chunks_exact(2).enumerate() {
            let mul = ops
                .iter()
                .position(|inst| *inst == pair[0])
                .expect("marked mul survives");
            let add = ops
                .iter()
                .position(|inst| *inst == pair[1])
                .expect("marked add survives");
            assert!(mul < add);
            if term < 6 {
                let next_load = ops
                    .iter()
                    .enumerate()
                    .skip(add + 1)
                    .find(|(_, inst)| context.func.dfg.insts[**inst].opcode() == Opcode::Load)
                    .map(|(i, _)| i)
                    .expect("following opaque load");
                let next_mul = ops
                    .iter()
                    .position(|inst| *inst == marks[(term + 1) * 2])
                    .unwrap();
                assert!(add < next_load && next_load < next_mul);
            }
        }
        // Without hints the same egraph sinks the pure arithmetic until after
        // the trapping loads; this makes the placement assertion nonvacuous.
        let mut bare = module.make_context();
        bare.func = function(Some(7), 1, vector, (true, false));
        bare.func.signature.call_conv = module.make_signature().call_conv;
        bare.optimize(
            module.isa(),
            &mut cranelift_codegen::control::ControlPlane::default(),
        )
        .unwrap();
        let ops = bare
            .func
            .layout
            .blocks()
            .flat_map(|block| bare.func.layout.block_insts(block))
            .collect::<Vec<_>>();
        let first_add = ops
            .iter()
            .position(|&inst| bare.func.dfg.insts[inst].opcode() == Opcode::Fadd)
            .unwrap();
        let last_load = ops
            .iter()
            .rposition(|&inst| bare.func.dfg.insts[inst].opcode() == Opcode::Load)
            .unwrap();
        assert!(
            last_load < first_add,
            "unmarked arithmetic should be demanded after the loads"
        );
    }
}

#[test]
fn literal_dot_fp_anchor_sibling_dominance_and_stale_marks() {
    let module = JITModule::new(
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
    );
    let mut context = module.make_context();
    context.func.signature.params = vec![AbiParam::new(types::I64); 2];
    context.func.signature.returns = vec![AbiParam::new(types::I64)];
    let mut state = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut state);
    let entry = b.create_block();
    let left = b.create_block();
    let right = b.create_block();
    let join = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.append_block_param(join, types::F64);
    b.switch_to_block(entry);
    let args = b.block_params(entry).to_vec();
    let input = b.ins().load(types::F64, MemFlags::new(), args[0], 0);
    let seed = b.ins().fmul(input, input);
    let mul = b.func.dfg.value_def(seed).unwrap_inst();
    let wrong = b.func.dfg.value_def(input).unwrap_inst();
    // A detached pure instruction and a live load are invalid hints. Neither
    // can gain changed semantics or a synthetic side effect from the hint.
    let narrow = b.ins().f32const(1.0);
    let narrow_sum = b.ins().fadd(narrow, narrow);
    let wrong_type = b.func.dfg.value_def(narrow_sum).unwrap_inst();
    let unused = b.ins().fsub(input, input);
    let stale = b.func.dfg.value_def(unused).unwrap_inst();
    b.func.layout.remove_inst(stale);
    b.func
        .eager_f64_insts
        .extend([mul, wrong, wrong_type, stale]);
    let condition = b.ins().icmp_imm(IntCC::NotEqual, args[1], 0);
    b.ins().brif(condition, left, &[], right, &[]);
    let mut adds = Vec::new();
    for (block, offset) in [(left, 8), (right, 16)] {
        b.switch_to_block(block);
        let value = b.ins().load(types::F64, MemFlags::new(), args[0], offset);
        let sum = b.ins().fadd(seed, value);
        let add = b.func.dfg.value_def(sum).unwrap_inst();
        b.func.eager_f64_insts.push(add);
        adds.push(add);
        let duplicate = b.ins().fadd(seed, value);
        let combined = b.ins().fadd(sum, duplicate);
        b.ins().jump(join, &[combined.into()]);
    }
    b.switch_to_block(join);
    let result = b.block_params(join)[0];
    let bits = b.ins().bitcast(types::I64, MemFlags::new(), result);
    b.ins().return_(&[bits]);
    b.seal_all_blocks();
    b.finalize();
    context.verify(module.isa()).unwrap();
    context
        .optimize(
            module.isa(),
            &mut cranelift_codegen::control::ControlPlane::default(),
        )
        .unwrap();
    context.verify(module.isa()).unwrap();
    assert!(context.func.layout.inst_block(mul).is_some());
    assert!(context.func.layout.inst_block(stale).is_none());
    assert!(
        context.func.layout.inst_block(wrong_type).is_none(),
        "wrong-type hint must not retain a dead op"
    );
    assert_eq!(context.func.dfg.insts[wrong].opcode(), Opcode::Load);
    let blocks = adds
        .iter()
        .map(|&inst| context.func.layout.inst_block(inst).unwrap())
        .collect::<Vec<_>>();
    assert_ne!(blocks[0], blocks[1]);
}

#[test]
fn literal_dot_anchors_revalidate_loop_and_aliased_literal() {
    let module = JITModule::new(
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
    );
    let mut context = module.make_context();
    context.func = function(None, 1, false, (false, false));
    context.func.signature.call_conv = module.make_signature().call_conv;
    let marks = context
        .func
        .layout
        .blocks()
        .flat_map(|block| context.func.layout.block_insts(block))
        .filter(|&inst| {
            matches!(
                context.func.dfg.insts[inst].opcode(),
                Opcode::Fadd | Opcode::Fmul
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(marks.len(), 2);
    context.func.eager_f64_insts = marks.clone();
    context
        .optimize(
            module.isa(),
            &mut cranelift_codegen::control::ControlPlane::default(),
        )
        .unwrap();
    context.verify(module.isa()).unwrap();
    assert!(
        marks
            .iter()
            .all(|&inst| context.func.layout.inst_block(inst).is_some())
    );

    let mut f = Function::new();
    f.signature.params = vec![AbiParam::new(types::I64); 2];
    let mut state = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut f, &mut state);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let args = b.block_params(entry).to_vec();
    let literal = b.ins().iconst(types::I64, 3);
    let other = b.ins().iconst(types::I64, 9);
    let source = b.func.dfg.value_def(literal).unwrap_inst();
    let obsolete = b.func.dfg.value_def(other).unwrap_inst();
    b.func.dfg.replace_with_aliases(obsolete, source);
    b.func.layout.remove_inst(obsolete);
    let step = b.ins().iconst(types::I64, 8);
    let left = Stream {
        pointer: args[0],
        step,
        vector: false,
    };
    let right = Stream {
        pointer: args[1],
        step,
        vector: false,
    };
    let _ = emit_literal_or_loop(&mut b, &[left], right, other, false, (true, true));
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    assert_eq!(count(&f, Opcode::Fadd), 3);
    assert_eq!(f.eager_f64_insts.len(), 6);
}
