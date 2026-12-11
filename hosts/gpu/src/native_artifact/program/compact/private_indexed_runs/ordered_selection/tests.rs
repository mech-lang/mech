use super::*;
use cranelift_codegen::ir::AbiParam;
use cranelift_frontend::FunctionBuilderContext;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Module, default_libcall_names};

#[test]
fn inward_selection_preserves_partial_cursors_and_ties() {
    for cc in [IntCC::SignedLessThan, IntCC::UnsignedLessThanOrEqual] {
        let mut module = JITModule::new(
            JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
        );
        let mut ctx = module.make_context();
        ctx.func.signature.params = vec![AbiParam::new(types::I64); 6];
        let id = module
            .declare_anonymous_function(&ctx.func.signature)
            .unwrap();
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [data, lower, limit, out, stop, cursors] = b.block_params(entry).try_into().unwrap();
        let (lo, hi) = select_span(&mut b, cc, data, lower, limit, out, stop);
        b.ins().store(MemFlags::new(), lo, cursors, 0);
        b.ins().store(MemFlags::new(), hi, cursors, 8);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(id, &mut ctx).unwrap();
        module.finalize_definitions().unwrap();
        type Entry =
            unsafe extern "C" fn(*const u64, *const u64, *const u64, *mut u64, *mut u64, *mut u64);
        // The function takes six machine word pointers and returns no values.
        let run: Entry = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
        let input = [u64::MAX, 7, 0, 1 << 63, 7, 7, 0, u64::MAX];
        for start in 0..input.len() {
            for end in start + 1..=input.len() {
                for count in 1..=end - start {
                    let mut actual = [42; 10];
                    let mut expected = actual;
                    let mut cursors = [0; 2];
                    let (mut left, mut right) = (start, end);
                    for cell in &mut expected[1..=count] {
                        let (low, high) = (input[left], input[right - 1]);
                        let high_wins = match cc {
                            IntCC::SignedLessThan => (high as i64) < (low as i64),
                            IntCC::UnsignedLessThanOrEqual => high <= low,
                            _ => unreachable!(),
                        };
                        *cell = if high_wins {
                            right -= 1;
                            high
                        } else {
                            left += 1;
                            low
                        };
                    }
                    // All subspans are initialized and nonempty. The disjoint
                    // output has exactly count writable cells between sentinels.
                    unsafe {
                        let base = input.as_ptr();
                        let dest = actual.as_mut_ptr().add(1);
                        run(
                            base,
                            base.add(start),
                            base.add(end),
                            dest,
                            dest.add(count),
                            cursors.as_mut_ptr(),
                        );
                    }
                    assert_eq!(actual, expected);
                    assert_eq!(cursors, [(left + 1) as u64, right as u64]);
                }
            }
        }
    }
}
