// Execution check against wrapping reference arithmetic with unaligned operands.
use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, Type, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Module, default_libcall_names};
fn check(ty: Type, first: bool, share_product: bool, share_sum: bool) {
    let mut m = JITModule::new(
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
    );
    let mut c = m.make_context();
    c.func.signature.params.push(AbiParam::new(types::I64));
    let id = m.declare_anonymous_function(&c.func.signature).unwrap();
    {
        let mut ctx = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut c.func, &mut ctx);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        b.seal_block(entry);
        let p = b.block_params(entry)[0];
        let f = MemFlags::new();
        let [x, y, z] = [0, 16, 32].map(|o| b.ins().load(ty, f, p, o));
        let prod = b.ins().imul(x, y);
        let sum = if first {
            b.ins().iadd(prod, z)
        } else {
            b.ins().iadd(z, prod)
        };
        b.ins().store(f, sum, p, 48);
        if share_product {
            b.ins().store(f, prod, p, 64);
        }
        if share_sum {
            b.ins().store(f, sum, p, 80);
        }
        b.ins().return_(&[]);
        b.finalize();
    }
    m.define_function(id, &mut c).unwrap();
    let code = c.compiled_code().unwrap().code_buffer();
    let count = code
        .chunks_exact(4)
        .filter(|w| u32::from_le_bytes((*w).try_into().unwrap()) & 0xbf20_fc00 == 0x0e20_9400)
        .count();
    assert_eq!(
        count,
        (!share_product) as usize,
        "{ty} {first} {share_product} {share_sum}"
    );
    m.finalize_definitions().unwrap();
    let f: unsafe extern "C" fn(*mut u8) =
        unsafe { std::mem::transmute(m.get_finalized_function(id)) };
    let bytes = ty.lane_bits() as usize / 8;
    let mut r = 0x98a4105df79cu64;
    for n in 0..1024 {
        let mut mem = [0x99u8; 113];
        let off = n % 16;
        for v in &mut mem[off..off + 48] {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            *v = match n {
                0 => 255,
                1 => 0,
                2 => 128,
                3 => 127,
                _ => r as u8,
            };
        }
        let mut expect = mem;
        for start in (0..ty.bytes() as usize).step_by(bytes) {
            let at = start + off;
            let [a, b, c] = [0, 16, 32]
                .map(|i| u32::from_le_bytes(mem[at + i..at + i + 4].try_into().unwrap()));
            let prod = a.wrapping_mul(b);
            let sum = prod.wrapping_add(c);
            for (dest, data, put) in [
                (48, sum, true),
                (64, prod, share_product),
                (80, sum, share_sum),
            ] {
                if put {
                    expect[at + dest..at + dest + bytes]
                        .copy_from_slice(&data.to_le_bytes()[..bytes]);
                }
            }
        }
        unsafe {
            f(mem.as_mut_ptr().add(off));
        }
        assert_eq!(
            mem, expect,
            "{ty} {first} {share_product} {share_sum} trial {n}"
        );
    }
    unsafe {
        m.free_memory();
    }
}
fn main() {
    for ty in [
        types::I8X8,
        types::I8X16,
        types::I16X4,
        types::I16X8,
        types::I32X2,
        types::I32X4,
    ] {
        for flags in 0..8 {
            check(ty, flags & 1 != 0, flags & 2 != 0, flags & 4 != 0);
        }
        println!("{ty}: 8 functions x 1024 verified executions");
    }
}
