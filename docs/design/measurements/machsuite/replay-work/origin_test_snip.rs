#[cfg(all(test, target_arch = "aarch64"))]
#[test]
fn packed_origins_are_local_to_each_input_and_cursor() {
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;

    let builder =
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    let mut context = module.make_context();
    context.func.signature.params = vec![AbiParam::new(types::I64); 4];
    let function = module
        .declare_anonymous_function(&context.func.signature)
        .unwrap();
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [a, c, output, cursor] = b.block_params(entry) else {
        unreachable!()
    };
    let (a, c, output, cursor) = (*a, *c, *output, *cursor);
    let bank = Bank {
        output,
        pointers: BTreeMap::new(),
        packed: BTreeMap::from([(0, (a, 121)), (1, (c, 40))]),
        invariants: Vec::new(),
        expression: &Expression {
            cells: Vec::new(),
            result: 0,
        },
        edge: Cell::Literal(0),
    };
    // Interleave two banks, read on both sides of each first tap, then
    // advance to a scalar tail. Some displacements exceed signed imm9.
    let taps = [(0, 75), (1, -46), (0, -10), (1, 43), (0, 26), (1, -91)];
    for vector in [true, false] {
        let mut origins = BTreeMap::new();
        let at = if vector { cursor } else { b.ins().iadd_imm(cursor, 4) };
        for (slot, (input, delta)) in taps.into_iter().enumerate() {
            let value = bank.narrow(&mut b, input, Index::Offset(delta), at, vector, &mut origins);
            let offset = slot * 20 + if vector { 0 } else { 16 };
            b.ins().store(MemFlags::new(), value, output, offset as i32);
        }
        assert_eq!(origins.len(), 2);
    }
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    module.define_function(function, &mut context).unwrap();
    module.finalize_definitions().unwrap();
    let read: unsafe extern "C" fn(*const i32, *const i32, *mut i32, i64) =
        unsafe { std::mem::transmute(module.get_finalized_function(function)) };
    let first: Vec<i32> = (0..192).map(|i| 1000 - i).collect();
    let second: Vec<i32> = (0..192).map(|i| i - 1000).collect();
    for at in 131..180 {
        let mut output = [i32::MIN; 30];
        unsafe { read(first.as_ptr(), second.as_ptr(), output.as_mut_ptr(), at) };
        for (slot, (input, delta)) in taps.into_iter().enumerate() {
            let (words, start) = if input == 0 { (&first, 121) } else { (&second, 40) };
            let from = (at + delta - start) as usize;
            assert_eq!(&output[slot * 5..][..5], &words[from..][..5]);
        }
    }
}
