//! Exercise instruction selection as well as encoding. These tests run on
//! any host that builds the AArch64 backend.
use crate::Context;
use crate::cursor::{Cursor, FuncCursor};
use crate::ir::{AbiParam, Function, InstBuilder, MemFlags, Signature, Type, UserFuncName, types};
use crate::isa::{self, CallConv};
use crate::settings;
use alloc::vec::Vec;
use cranelift_control::ControlPlane;

fn multiply_add(ty: Type, product_first: bool, shared: bool, share_sum: bool) -> Vec<u32> {
    let mut signature = Signature::new(CallConv::AppleAarch64);
    signature.params.push(AbiParam::new(types::I64));
    let mut function = Function::with_name_signature(UserFuncName::user(0, 0), signature);
    let entry = function.dfg.make_block();
    function.layout.append_block(entry);
    let ptr = function.dfg.append_block_param(entry, types::I64);
    let mut b = FuncCursor::new(&mut function).at_bottom(entry);
    let flags = MemFlags::new();
    let [x, y, acc] = [0, 16, 32].map(|offset| b.ins().load(ty, flags, ptr, offset));
    let product = b.ins().imul(x, y);
    let sum = if product_first {
        b.ins().iadd(product, acc)
    } else {
        b.ins().iadd(acc, product)
    };
    b.ins().store(flags, sum, ptr, 48);
    if share_sum {
        b.ins().store(flags, sum, ptr, 80);
    }
    if shared {
        b.ins().store(flags, product, ptr, 64);
    }
    b.ins().return_(&[]);

    encodings(function)
        .into_iter()
        .filter(|word| word & 0xbf20_fc00 == 0x0e20_9400)
        .collect()
}

fn encodings(function: Function) -> Vec<u32> {
    let isa = isa::lookup("aarch64-apple-darwin".parse().unwrap())
        .unwrap()
        .finish(settings::Flags::new(settings::builder()))
        .unwrap();
    let mut context = Context::for_function(function);
    let code = context
        .compile(&*isa, &mut ControlPlane::default())
        .unwrap();
    code.code_buffer()
        .chunks_exact(4)
        .map(|word| u32::from_le_bytes(word.try_into().unwrap()))
        .map(|word| word & 0xffe0_fc00)
        .collect()
}

#[test]
fn integer_mla_preserves_lane_width_and_vector_length() {
    for (ty, encoding) in [
        (types::I8X8, 0x0e20_9400),
        (types::I8X16, 0x4e20_9400),
        (types::I16X4, 0x0e60_9400),
        (types::I16X8, 0x4e60_9400),
        (types::I32X2, 0x0ea0_9400),
        (types::I32X4, 0x4ea0_9400),
    ] {
        for first in [false, true] {
            for share_sum in [false, true] {
                assert_eq!(
                    multiply_add(ty, first, false, share_sum),
                    [encoding],
                    "{ty}"
                );
                assert!(multiply_add(ty, first, true, share_sum).is_empty(), "{ty}");
            }
        }
    }
}

#[test]
fn doubleword_products_have_no_integer_mla_encoding() {
    for ty in [types::I64X2, types::I64] {
        for first in [false, true] {
            assert!(multiply_add(ty, first, false, false).is_empty());
        }
    }
}

#[test]
fn signed_widening_mla_requires_matching_halves_and_a_private_product() {
    for high in [false, true] {
        for product_first in [false, true] {
            for (mixed, shared) in [(false, false), (true, false), (false, true)] {
                let mut signature = Signature::new(CallConv::AppleAarch64);
                signature.params.push(AbiParam::new(types::I64));
                let mut function =
                    Function::with_name_signature(UserFuncName::user(0, 0), signature);
                let entry = function.dfg.make_block();
                function.layout.append_block(entry);
                let ptr = function.dfg.append_block_param(entry, types::I64);
                let mut b = FuncCursor::new(&mut function).at_bottom(entry);
                let flags = MemFlags::new();
                let [x, y] = [0, 16].map(|offset| b.ins().load(types::I16X8, flags, ptr, offset));
                let acc = b.ins().load(types::I32X4, flags, ptr, 32);
                let x = if high {
                    b.ins().swiden_high(x)
                } else {
                    b.ins().swiden_low(x)
                };
                let y = if high ^ mixed {
                    b.ins().swiden_high(y)
                } else {
                    b.ins().swiden_low(y)
                };
                let product = b.ins().imul(x, y);
                let sum = if product_first {
                    b.ins().iadd(product, acc)
                } else {
                    b.ins().iadd(acc, product)
                };
                b.ins().store(flags, sum, ptr, 48);
                if shared {
                    b.ins().store(flags, product, ptr, 64);
                }
                b.ins().return_(&[]);
                let ops: Vec<_> = encodings(function)
                    .into_iter()
                    .filter(|word| word & 0xbfff_ffff == 0x0e60_8000)
                    .collect();
                if mixed || shared {
                    assert!(ops.is_empty());
                } else {
                    assert_eq!(ops, [if high { 0x4e60_8000 } else { 0x0e60_8000 }]);
                }
            }
        }
    }
}
