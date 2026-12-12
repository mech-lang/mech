//! Verify the selected instruction, including the scalar source order.
use crate::Context;
use crate::cursor::{Cursor, FuncCursor};
use crate::ir::{AbiParam, Function, InstBuilder, MemFlags, Signature, Type, UserFuncName, types};
use crate::isa::{self, CallConv};
use crate::settings;
use alloc::vec::Vec;
use cranelift_control::ControlPlane;

fn pack(ty: Type, lane: u8, shared: bool) -> Vec<u32> {
    let mut signature = Signature::new(CallConv::AppleAarch64);
    let scalar = ty.lane_type();
    for arg in [scalar, scalar, types::I64] {
        signature.params.push(AbiParam::new(arg));
    }
    signature.returns.push(AbiParam::new(ty));
    let mut function = Function::with_name_signature(UserFuncName::user(0, 0), signature);
    let entry = function.dfg.make_block();
    function.layout.append_block(entry);
    let [lo, hi, output] =
        [scalar, scalar, types::I64].map(|t| function.dfg.append_block_param(entry, t));
    let mut b = FuncCursor::new(&mut function).at_bottom(entry);
    let first = b.ins().scalar_to_vector(ty, lo);
    if shared {
        b.ins().store(MemFlags::new(), first, output, 0);
    }
    let pair = b.ins().insertlane(first, hi, lane);
    b.ins().return_(&[pair]);
    encodings(function)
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
        .collect()
}

fn zip_doublewords(word: u32) -> bool {
    word & 0xffe0_fc00 == 0x4ec0_3800
}
fn clear_upper(word: u32) -> bool {
    word & 0xffff_fc00 == 0x1e60_4000
}

#[test]
fn ordered_doublewords_pack_in_one_instruction() {
    let body = pack(types::F64X2, 1, false);
    // Apple AArch64 passes the low and high arguments in d0 and d1.
    let pairs: Vec<_> = body
        .iter()
        .copied()
        .filter(|&w| zip_doublewords(w))
        .collect();
    assert_eq!(pairs.len(), 1);
    assert_eq!((pairs[0] >> 5) & 31, 0);
    assert_eq!((pairs[0] >> 16) & 31, 1);
    assert!(!body.into_iter().any(clear_upper));
}

#[test]
fn observable_zero_lanes_survive_packing() {
    assert!(pack(types::F64X2, 1, true).into_iter().any(clear_upper));
    for (ty, lane) in [(types::F64X2, 0), (types::F32X4, 1)] {
        assert!(!pack(ty, lane, false).into_iter().any(zip_doublewords));
    }
}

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
