use super::*;
use cranelift_codegen::ir::{AbiParam, Function, MemFlags, Opcode};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{default_libcall_names, Linkage, Module};
type Kernel = unsafe extern "C" fn(u64, *mut u64) -> u64;
fn kernel(comparison: Option<Comparison>, extent: u64) -> (cranelift_jit::JITModule, Kernel) {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut context = module.make_context();
    context.func = Function::new();
    context.func.signature = module.make_signature();
    context.func.signature.params = vec![AbiParam::new(types::I64); 2];
    context.func.signature.returns = vec![AbiParam::new(types::I64)];
    let mut frontend = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let args = b.block_params(entry).to_vec();
        let selection = if let Some(comparison) = comparison {
            AxisSelection::new(&mut b, comparison, args[0], extent)
        } else {
            AxisSelection::from_constraint(&mut b, None, extent, &BTreeMap::new()).unwrap()
        };
        let count = selection.selected;
        b.ins().store(MemFlags::new(), count, args[1], 0);
        let head = b.create_block();
        let body = b.create_block();
        let done = b.create_block();
        b.append_block_param(head, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(head, &[zero.into()]);
        b.switch_to_block(head);
        let ordinal = b.block_params(head)[0];
        let more = b.ins().icmp(IntCC::UnsignedLessThan, ordinal, count);
        b.ins().brif(more, body, &[], done, &[]);
        b.switch_to_block(body);
        let before = b.func.layout.block_insts(body).count();
        let index = selection.coordinate(&mut b, ordinal);
        let coordinate_ops = b
            .func
            .layout
            .block_insts(body)
            .skip(before)
            .map(|inst| b.func.dfg.insts[inst].opcode())
            .collect::<Vec<_>>();
        assert_eq!(
            coordinate_ops
                .iter()
                .filter(|&&op| op == Opcode::Select)
                .count(),
            ((comparison == Some(Comparison::Ne)) as usize),
            "Only a proved split domain retains the interval selection"
        );
        let offset = b.ins().imul_imm(ordinal, 8);
        let output = b.ins().iadd(args[1], offset);
        b.ins().store(MemFlags::new(), index, output, 8);
        let next = b.ins().iadd_imm(ordinal, 1);
        b.ins().jump(head, &[next.into()]);
        b.switch_to_block(done);
        b.ins().return_(&[count]);
        b.seal_all_blocks();
        b.finalize();
    }
    let id = module
        .declare_function(
            "source_selected_coordinates",
            Linkage::Local,
            &context.func.signature,
        )
        .unwrap();
    module.define_function(id, &mut context).unwrap();
    module.finalize_definitions().unwrap();
    // SAFETY: exact two-word signature; caller retains the module.
    let kernel =
        unsafe { core::mem::transmute::<*const u8, Kernel>(module.get_finalized_function(id)) };
    (module, kernel)
}
#[test]
fn numeric_map_selection_contiguous_and_split_ranges_match_all_predicates_and_canaries() {
    let sentinel = 0xfeed_1234_5678_abcd;
    for extent in [0u64, 1, 2, 7, 40, 63, 257] {
        for comparison in [
            None,
            Some(Comparison::Eq),
            Some(Comparison::Ne),
            Some(Comparison::Lt),
            Some(Comparison::Le),
            Some(Comparison::Gt),
            Some(Comparison::Ge),
        ] {
            let (_module, kernel) = kernel(comparison, extent);
            let mut bounds = (0..=extent.min(9) + 2).collect::<Vec<_>>();
            bounds.extend([
                extent / 2,
                extent.saturating_sub(1),
                extent,
                extent + 1,
                extent + 2,
                u64::MAX,
            ]);
            for bound in bounds {
                let expected = (1..=extent)
                    .filter(|&at| match comparison {
                        None => true,
                        Some(Comparison::Eq) => at == bound,
                        Some(Comparison::Ne) => at != bound,
                        Some(Comparison::Lt) => at < bound,
                        Some(Comparison::Le) => at <= bound,
                        Some(Comparison::Gt) => at > bound,
                        Some(Comparison::Ge) => at >= bound,
                    })
                    .map(|at| at - 1)
                    .collect::<Vec<_>>();
                let mut output = vec![sentinel; extent as usize + 4];
                // SAFETY: selected count is bounded by extent; the initialized
                // output has separate count and surrounding canary words.
                let count = unsafe { kernel(bound, output.as_mut_ptr().add(1)) };
                assert_eq!(
                    count as usize,
                    expected.len(),
                    "{comparison:?}, extent{extent}, bound{bound}"
                );
                assert_eq!(output[0], sentinel);
                assert_eq!(output[1], count);
                assert_eq!(&output[2..2 + expected.len()], expected);
                assert!(output[2 + expected.len()..]
                    .iter()
                    .all(|&word| word == sentinel));
            }
        }
    }
}
