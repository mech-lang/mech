from pathlib import Path
path = Path("vendor/cranelift-codegen/src/isa/aarch64/lower.isle")
text = path.read_text()
before = """(rule (lower (has_type $F64X2 (scalar_to_vector _ x)))
      (fpu_extend x (ScalarSize.Size64)))
"""
after = """;; A D-register load zeros the upper 64 bits of its SIMD register.
(rule 1 (lower (has_type $F64X2
                 (scalar_to_vector _ x @ (has_type $F64
                   (load _ (little_or_native_endian flags) address offset)))))
      (if-let inst (is_sinkable_inst x))
      (let ((_ Unit (sink_inst inst)))
        (aarch64_fpuload64 (amode $F64 address offset) flags)))

""" + before
assert text.count(before) == 1
path.write_text(text.replace(before, after))
path = Path("vendor/cranelift-codegen/src/isa/aarch64/pack_lanes_tests.rs")
text = path.read_text()
before = """    b.ins().return_(&[pair]);

    let isa"""
after = """    b.ins().return_(&[pair]);
    encodings(function)
}

fn encodings(function: Function) -> Vec<u32> {
    let isa"""
assert text.count(before) == 1
text = text.replace(before, after)
path.write_text(text + """
#[test]
fn scalar_load_pads_to_two_doublewords_without_a_move() {
    for (offset, load) in [(8, 0xfd40_0400), (-8, 0xfc5f_8000)] {
        let mut signature = Signature::new(CallConv::AppleAarch64);
        signature.params.push(AbiParam::new(types::I64));
        signature.returns.push(AbiParam::new(types::F64X2));
        let mut function = Function::with_name_signature(UserFuncName::user(0, 0), signature);
        let entry = function.dfg.make_block();
        function.layout.append_block(entry);
        let pointer = function.dfg.append_block_param(entry, types::I64);
        let mut b = FuncCursor::new(&mut function).at_bottom(entry);
        let low = b.ins().load(types::F64, MemFlags::new(), pointer, offset);
        let pair = b.ins().scalar_to_vector(types::F64X2, low);
        b.ins().return_(&[pair]);
        assert_eq!(encodings(function), [load, 0xd65f_03c0]);
    }
}
""")
