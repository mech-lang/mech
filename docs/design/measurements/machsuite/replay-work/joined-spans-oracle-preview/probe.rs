
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{Heap, mech_compact_allocate};
use std::{ffi::c_void, sync::atomic::{AtomicUsize, Ordering::SeqCst}};
static ALLOCATION: AtomicUsize = AtomicUsize::new(0);
static DENY_AT: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct Status { status: u64, origin: u64 }
unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64) -> Status;
}

fn borrowed(data: &[u64], len: u64) -> [u64; 6] {
    [data.as_ptr() as u64, len, data.len() as u64, 1, len, 0]
}

fn owned(heap: &mut Heap, data: &[u64], len: u64) -> [u64; 6] {
    let mut view = [0; 6];
    assert_eq!(unsafe { mech_compact_allocate(heap, data.len() as u64, 8, 8, 0, view.as_mut_ptr()) }, 0);
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), view[0] as *mut u64, data.len()) };
    [view[0], len, data.len() as u64, 1, len, view[5]]
}

fn check(step: u64, start: u64, in_len:u64, out_len:u64, input:u64, ownership: u64, mode:u64, deny:usize) {
    let mut items=[0i64,-17,7,i64::MIN,1,1,5,i64::MAX,7,7,-2,0].map(|v|v as u64);
    match input { 1=>items.fill(1),2=>items.reverse(),_=>() }
    let seed=[41;12];
    let mut heap=Heap::new();
    let (xs,ys,initial)=match ownership {
      0=>(borrowed(&items,in_len),borrowed(&seed,out_len),seed),
      1=>(owned(&mut heap,&items,in_len),owned(&mut heap,&seed,out_len),seed),
      2=>(borrowed(&items,in_len),borrowed(&items,out_len),items),
      3=>{
          let mut x=owned(&mut heap,&items,in_len);
          let mut y=x; y[1]=out_len; y[4]=out_len;
          (x,y,items)
      }
      _=>unreachable!()
    };
    let mut packet=[0;15];
    packet[0..0+6].copy_from_slice(&xs);
    packet[6..6+6].copy_from_slice(&ys);
    packet[13]=start;
    packet[12]=step;
    packet[14]=mode;
    ALLOCATION.store(0,SeqCst);
    DENY_AT.store(deny,SeqCst);
    let mut output=[u64::MAX;13];
    let status=unsafe{ mech_compact_closed_v2((&mut heap as *mut Heap).cast(), packet.as_ptr(),output.as_mut_ptr()) };
    let attempts=ALLOCATION.load(SeqCst);
    DENY_AT.store(0,SeqCst);
    let expected=(|| {
       if mode==0 && (in_len!=12 || out_len!=12){return None;}
       let mut a=items;
       let mut b=initial;
       let mut f=start;
       while step<8 && f<=12 {
           let end=f+step*2;
           if f==0 || end-1 >in_len || end-1>out_len { return None; }
           let p=(f-1)as usize;
           let q=(end-1) as usize;
           b[p..q].copy_from_slice(&a[p..q]);
           b[p+step as usize..q].reverse();
           let mut low=p;
           let mut high=q-1;
           for x in &mut a[p..q] {
               let left=b[low];
               let right=b[high];
               if (right as i64) <= (left as i64) { *x=right; high=high.saturating_sub(1); }
               else { *x=left; low+=1; }
           }
           f=end;
       }
       Some((a,b,f))
    })();
    let mut values=vec![];
    if status.status==0 {
        let (a,b,f)=expected.unwrap();
        for (slot,len,wanted) in [(0,in_len,a),(6,out_len,b)]{
          assert_eq!(output[slot+1],len);
          assert!(output[slot+2]>=len);
          assert_eq!(output[slot+3]*output[slot+4],len);
          let actual=unsafe{std::slice::from_raw_parts(output[slot] as *const u64,len as usize)};
          assert_eq!(actual,&wanted[..len as usize]);
          values.extend_from_slice(actual);
        }
        assert_eq!(output[12],f);
        values.push(f);
    }else{
        assert!(expected.is_none() || deny!=0 && attempts>=deny);
        assert_eq!(output,[u64::MAX;13]);
    }
    println!("{step} {start} {in_len} {out_len} {input} {ownership} {mode} {deny} {} {} {attempts} {} {} {} {} {values:?}",
        status.status,status.origin,heap.counters.payload_requests,heap.counters.initialized_bytes_copied,
        heap.counters.zeroed_bytes,heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes,0);
}

fn main(){
    for [step,start,n,m] in [
       [1,1,12,12],[2,1,12,12],[3,1,12,12],[6,1,12,12],[1,3,12,12],[2,5,12,12],
       [4,1,12,12],[5,1,12,12],[7,1,12,12],[8,1,12,12],[1,0,12,12],[1,2,12,12],
       [0,13,12,12],[u64::MAX,1,12,12],[2,u64::MAX,12,12],[1,1,9,12],[1,1,12,9],
    ]{
        for ownership in 0..=3 {for mode in 0..=1{for data in 0..=2{for deny in 0..=3{
           check(step,start,n,m,data,ownership,mode,deny);
        }}}}
    }
}
