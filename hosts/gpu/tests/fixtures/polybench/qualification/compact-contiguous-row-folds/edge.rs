#![allow(dead_code,unused_imports)]
mod compact_runtime;
use compact_runtime::{Heap,NativeStatus,Owner,OwnerStorage,mech_compact_release_owner};
use std::{ffi::c_void,hint::black_box,slice};
unsafe extern "C" {fn mech_compact_closed_v2(heap:*mut c_void,input:*const u64,output:*mut u64)->NativeStatus;}
const SIZE:usize=7;
const CELLS:usize=SIZE*SIZE;
fn finite(seed:usize)->[f64;CELLS] {
    std::array::from_fn(|n| {
        let row=n/SIZE;let col=n%SIZE;
        if row==col { 80.0+(11*row+seed) as f64/2.0 }
        else if col>row { ((seed+col*2+row) as f64)*-0.125 }
        else { (((seed+row*9+col*7)%17) as f64 - 8.0) / 8.0 }
    })
}
fn oracle(mut a:[f64;CELLS],bound:usize)->[f64;CELLS]{
    for i in 0..bound { for j in 0..=i {let mut sum=0.0f64;
        for k in 0..j{sum=black_box(sum+black_box(a[i*SIZE+k]*a[j*SIZE+k]));}
        let d=black_box(a[i*SIZE+j]-sum);
        a[i*SIZE+j]=if i==j {d.sqrt()} else {d / a[j*SIZE+j]};
    }}a
}
fn main(){
    let mut s=OwnerStorage::default();let mut heap=Heap::with_owner_storage(&mut s);
    let mut cases: Vec<(&str,usize,[f64;CELLS],usize)>=(0..=SIZE).map(|n|("finite",n,finite(n),SIZE)).collect();
    let mut nan=finite(5);nan[5*SIZE+1]=f64::from_bits(0x7ff8_0000_0000_0043);
    let mut inf=finite(2);inf[3*SIZE]=f64::MAX/2.0;
    let mut bad=finite(3);bad[0]=0.0;
    cases.extend([("nan",7,nan,7),("overflow",7,inf,7),("zerodiag",7,bad,7),("beyond-last-row",8,finite(2),7),("shape",5,finite(7),6),("retry",7,finite(10),7)]);
    let ids:Vec<usize>=std::env::args().skip(1).map(|x|x.parse().unwrap()).collect();let [width,a_offset,n_offset]=ids[..] else {panic!()};
    for (bytes,slots) in [(0usize,0usize),(CELLS*8-8,1),(CELLS*8,0),(CELLS*8,1),(32768,32)] {
        use compact_runtime::{Workspace,WorkspaceRequirements,WorkspaceSlot};
        let req=WorkspaceRequirements::from_limits(bytes,slots,8).unwrap();
        let mut payload=vec![std::mem::MaybeUninit::<u64>::uninit();req.payload_words()];
        let mut records=(0..slots).map(|_|WorkspaceSlot::default()).collect::<Vec<_>>();
        let mut ws=Workspace::new(req,&mut payload,&mut records).unwrap();let mut limited=Heap::with_workspace(&mut ws).unwrap();
        let a=finite(4);let before=a.map(f64::to_bits);let mut input=vec![0u64;width];input[a_offset..a_offset+6].copy_from_slice(&[a.as_ptr()as u64,CELLS as u64,CELLS as u64,SIZE as u64,SIZE as u64,0]);input[n_offset]=7;
        let mut out=[0x11aa22bb33cc44ddu64;6];let st=unsafe{mech_compact_closed_v2((&mut limited as *mut Heap).cast(),input.as_ptr(),out.as_mut_ptr())};assert_eq!(a.map(f64::to_bits),before);
        println!("bounded {bytes} {slots} {} {}",st.status,st.origin);
        if st.status!=0 {assert_eq!(out,[0x11aa22bb33cc44ddu64;6]);} else {assert_eq!(out[1],CELLS as u64);let got=unsafe{slice::from_raw_parts(out[0] as *const u64,CELLS)};assert_eq!(got,oracle(a,7).map(f64::to_bits));if out[5]!=0{assert_eq!(unsafe{mech_compact_release_owner(&mut limited,out[5]as *mut Owner)},0);}}
        if bytes< CELLS*8 || slots==0 {assert_ne!(st.status,0);} if bytes==32768 {assert_eq!(st.status,0);}
        limited.discard_private();assert_eq!(limited.counters.live_payload_bytes,0);limited.reset_workspace().unwrap();
    }
    for (name,n,a,cols) in cases {
        let before=a.map(f64::to_bits);let mut input=vec![0u64;width];let cells=cols*SIZE;input[a_offset..a_offset+6].copy_from_slice(&[a.as_ptr() as u64,cells as u64,CELLS as u64,SIZE as u64,cols as u64,0]);input[n_offset]=n as u64;
        let mut output=[0x11aa22bb33cc44ddu64;6];let status=unsafe{mech_compact_closed_v2((&mut heap as *mut Heap).cast(),input.as_ptr(),output.as_mut_ptr())};
        assert_eq!(a.map(f64::to_bits),before);println!("{name} {n} {} {}",status.status,status.origin);
        if status.status==0 {
            let [ptr,len,capacity,rows,columns,owner]=output;assert!(ptr!=0&&ptr%8==0&&len<=capacity&&len as usize<=CELLS&&len==rows*columns);
            let words=unsafe{slice::from_raw_parts(ptr as *const u64,len as usize)};
            if name=="finite"||name=="retry"{assert_eq!(words,oracle(a,n).map(f64::to_bits));}
            print!("out");for word in words{print!(" {word:016x}");}println!();
            if owner!=0{assert_eq!(unsafe{mech_compact_release_owner(&mut heap,owner as *mut Owner)},0);}
        }else {assert_ne!(name,"finite");assert_ne!(name,"retry");println!("visible-error-packet-unchanged {}",output==[0x11aa22bb33cc44ddu64;6]);}
        heap.discard_private();assert_eq!(heap.counters.live_payload_bytes,0);
    }
}
