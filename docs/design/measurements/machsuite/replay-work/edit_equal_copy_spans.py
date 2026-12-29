from pathlib import Path
from subprocess import run
s=Path('four-complete-ranges-src.rs').read_text()
s=s.replace('''            emit_span(b, data, out, width, Direction::Forward);
            let reflected = cell_pointer(b, input.data, last);
            let tail = cell_pointer(b, scratch.data, middle);
            emit_span(b, reflected, tail, width, Direction::Reflected);''','''            let reflected = cell_pointer(b, input.data, last);
            let tail = cell_pointer(b, scratch.data, middle);
            if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
                // The short-span exits above consumed widths one and two.
                emit_equal_halves(b, data, reflected, out, tail, width);
            } else {
                emit_span(b, data, out, width, Direction::Forward);
                emit_span(b, reflected, tail, width, Direction::Reflected);
            }''')
i=s.index('// All ranges have the same positive length.')
s=s[:i]+'''// The two admitted copy ranges have equal length, disjoint destinations
// and immutable sources in a separate bank. Share one offset and backedge.
// The first source and both destinations advance together. Only the high
// source walks back. Width is at least three and its byte span is proved.
fn emit_equal_halves(
    b: &mut FunctionBuilder<'_>,
    first: Value,
    last: Value,
    left: Value,
    right: Value,
    width: Value,
) {
    let flags = MemFlags::new();
    let zero = b.ins().iconst(types::I64, 0);
    let even = b.ins().band_imm(width, -2);
    let limit = b.ins().ishl_imm(even, 3);
    let pairs = b.create_block();
    let finish = b.create_block();
    let tail = b.create_block();
    let done = b.create_block();
    let at = b.append_block_param(pairs, types::I64);
    b.ins().jump(pairs, &[zero.into()]);
    b.switch_to_block(pairs);
    let lo = b.ins().iadd(first, at);
    let hi = b.ins().isub(last, at);
    let a = b.ins().load(types::I8X16, flags, lo, 0);
    let pair = b.ins().load(types::I128, flags, hi, -8);
    let (lower, upper) = b.ins().isplit(pair);
    let reversed = b.ins().iconcat(upper, lower);
    let lhs = b.ins().iadd(left, at);
    let rhs = b.ins().iadd(right, at);
    b.ins().store(flags, a, lhs, 0);
    b.ins().store(flags, reversed, rhs, 0);
    let next = b.ins().iadd_imm(at, 16);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, limit);
    b.ins().brif(more, pairs, &[next.into()], finish, &[]);
    b.seal_block(pairs);
    b.switch_to_block(finish);
    b.seal_block(finish);
    let odd = b.ins().band_imm(width, 1);
    b.ins().brif(odd, tail, &[], done, &[]);
    b.switch_to_block(tail);
    b.seal_block(tail);
    let lo = b.ins().iadd(first, limit);
    let hi = b.ins().isub(last, limit);
    let lhs = b.ins().iadd(left, limit);
    let rhs = b.ins().iadd(right, limit);
    let a = b.ins().load(types::I64, flags, lo, 0);
    let c = b.ins().load(types::I64, flags, hi, 0);
    b.ins().store(flags, a, lhs, 0);
    b.ins().store(flags, c, rhs, 0);
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    b.seal_block(done);
}

'''+s[i:]
s+='''
#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn equal_halves_preserve_odd_and_even_ends() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};

    let builder = JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    let mut context = module.make_context();
    context.func.signature = module.make_signature();
    context.func.signature.params = vec![AbiParam::new(types::I64); 5];
    let function=module.declare_anonymous_function(&context.func.signature).unwrap();
    let mut frontend=FunctionBuilderContext::new();
    let mut b=FunctionBuilder::new(&mut context.func,&mut frontend);
    let entry=b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [first,last,left,right,width]=b.block_params(entry).try_into().unwrap();
    emit_equal_halves(&mut b,first,last,left,right,width);
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    module.define_function(function,&mut context).unwrap();
    module.finalize_definitions().unwrap();
    type Apply=unsafe extern "C" fn(*const u64,*const u64,*mut u64,*mut u64,u64);
    let apply:Apply=unsafe {std::mem::transmute(module.get_finalized_function(function))};
    for width in 3..=65 {
        let input=(0..2*width).map(|i| (i as u64).wrapping_mul(0x9e3779b97f4a7c15)).collect::<Vec<_>>();
        let mut output=vec![u64::MAX;input.len()+2];
        // The input consists of exactly two adjacent complete halves.
        // Keep a sentinel on either side of the disjoint result.
        unsafe {
            let out=output.as_mut_ptr().add(1);
            apply(input.as_ptr(),input.as_ptr().add(input.len()-1),out,out.add(width),width as u64);
        }
        assert_eq!(output[0],u64::MAX);
        assert_eq!(output[2*width+1],u64::MAX);
        assert_eq!(output[1..=width],input[..width]);
        assert!(output[width+1..=2*width].iter().eq(input[width..].iter().rev()));
    }
}
'''
p=Path('equal-copy-spans-src.rs')
p.write_text(s);run(['rustfmt','--edition','2024',p],check=True)

base=Path('four-complete-ranges-src.rs').read_text()
compiled=p.read_text()
start='            ordered_selection::emit_range('
stop='        }\n        let more = b'
i=compiled.index(start);j=base.index(start)
p.write_text(compiled[:i]+base[j:base.index(stop,j)]+compiled[compiled.index(stop,i):])
