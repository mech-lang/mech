#![allow(dead_code,unused_imports)]
use std::{ffi::c_void,hint::black_box};
#[cfg(compact)]
mod compact_runtime;
#[cfg(compact)]
use compact_runtime::{Heap, NativeStatus, OwnerStorage, Owner, mech_compact_release_owner};
enum Output { Matrix(usize,usize,usize), F64(usize), I64(usize), U64(usize) }
include!("packets.rs");
#[cfg(strict)]
include!("strict-inputs.rs");
unsafe extern "C" {
    fn profile_start(start:*const c_void,len:usize,interval:u32);
    fn profile_stage(x:i32);
    fn profile_end();
}
#[cfg(compact)]
unsafe extern "C" { fn mech_compact_closed_v2(heap:*mut c_void,input:*const u64,out:*mut u64)->NativeStatus; }
#[cfg(strict)]
unsafe extern "C" { fn strict_gramschmidt(a:*mut u64,r:*mut u64,q:*mut u64); }

#[cfg(compact)]
fn run(count:u32) {
    let mut input=[0u64;INPUT_WORDS];
    let arrays:Vec<Vec<u64>>=MATRICES.iter().map(|x|x.3.to_vec()).collect();
    for ((off,rows,cols,_),arr) in MATRICES.iter().zip(&arrays) {
        input[*off..*off+6].copy_from_slice(&[arr.as_ptr() as u64,arr.len() as u64,arr.len() as u64,*rows,*cols,0]);
    }
    for &(off,num) in SCALARS { input[off]=num; }
    for _ in 0..count {
        unsafe { profile_stage(0) };
        let mut s=OwnerStorage::default(); let mut heap=Heap::with_owner_storage(&mut s);
        let mut output=[0u64;OUTPUT_WORDS];
        unsafe { profile_stage(1) };
        let status=unsafe { mech_compact_closed_v2((&mut heap as *mut Heap).cast(),black_box(input.as_ptr()),black_box(output.as_mut_ptr())) };
        unsafe {profile_stage(2)};
        assert_eq!(status.status,0);
        let mut position=0usize;
        for leaf in OUTPUTS {
            let Output::Matrix(off,rows,cols)=*leaf else {panic!()};
            let length=rows*cols;
            if count==1 {
                assert_eq!([output[off+1],output[off+3],output[off+4]],[length as u64,rows as u64,cols as u64]);
                let words=unsafe{std::slice::from_raw_parts(output[off] as *const u64,length)};
                for (&got,&want) in words.iter().zip(&EXPECTED[position..position+length]) {let a=f64::from_bits(got);let e=f64::from_bits(want);assert!(a.is_finite() && e.is_finite() && (a-e).abs()<=1e-9_f64.max(1e-10*a.abs().max(e.abs())));}
                position+=length;
            }
            let owner=output[off+5] as *mut Owner;
            if !owner.is_null(){assert_eq!(unsafe{mech_compact_release_owner(&mut heap,owner)},0);}
        }
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes,0);
        if count==1 { assert_eq!(position,EXPECTED.len()); }
    }
}
#[cfg(strict)]
fn run(count:u32) {
    for _ in 0..count {
        unsafe{profile_stage(0)};
        let mut a=MATRIX_A;let mut r=MATRIX_R;let mut q=MATRIX_Q;
        unsafe{profile_stage(1);strict_gramschmidt(black_box(a.as_mut_ptr()),black_box(r.as_mut_ptr()),black_box(q.as_mut_ptr()));profile_stage(2);}
        if count==1 { assert!(a.iter().chain(&r).chain(&q).eq(EXPECTED)); }
        black_box((&a,&r,&q));
    }
}
fn main() {
    let args:Vec<u32>=std::env::args().skip(1).map(|word|word.parse().unwrap()).collect();
    let [count,length,us,delta]=args[..] else {panic!()};
    #[cfg(compact)]
    let ptr=mech_compact_closed_v2 as *const c_void;
    #[cfg(strict)]
    let ptr=strict_gramschmidt as *const c_void;
    run(1);
    unsafe{profile_start(ptr.wrapping_byte_offset(i64::from(delta as i32) as isize),length as usize,us)};
    run(count);
    unsafe{profile_end()};
}
