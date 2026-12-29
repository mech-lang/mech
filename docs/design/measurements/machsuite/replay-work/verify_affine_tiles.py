"""Exercise paired affine windows, checked failures and the full 4/2/1 column decomposition."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import shutil,sys,json
from recover_workers import REPOSITORY,run,read,write,digest

worker=r"""
#![allow(dead_code)]
mod compact_runtime;
use std::ffi::c_void;
#[repr(C)] struct Status { status: u64, origin:u64 }
unsafe extern "C"{fn SYMBOL(heap:*mut c_void,input:*const u64,output:*mut u64)->Status;}
const M:usize=ROWS;
const N:usize=COLS;
fn main() {
 let values=[1e20f64,1.,-1e20,3.25,-0.0,1.,0.0, f64::from_bits(1),f64::MIN_POSITIVE,
        f64::MAX,-f64::INFINITY,f64::INFINITY,f64::from_bits(0x7ff8000012340003),f64::from_bits(0x7ff0000042010071)];
 let mut heap=compact_runtime::Heap::new();
 for mode in 0..64 {
    let x:Vec<f64>=(0..M*N+1).map(|i| values[(i+mode)%if mode<8{7}else{values.len()}]).collect();
    let y:Vec<f64>=(0..M+1).map(|i| if mode<7 {1.0} else{values[(i*5+2*mode)%values.len()]}).collect();
    let z:Vec<f64>=(0..N+1).map(|i|values[(i*3+mode)%if mode<8{7}else{values.len()}]).collect();
    let a=&x[1..];let b=&y[1..];let c=&z[1..];
    let original=a.iter().chain(b).chain(c).map(|v|v.to_bits()).collect::<Vec<_>>();
    for bad in 0..=4{
       let mut input=[0;WORDS];
       let mut left=[a.as_ptr() as u64, (M*N) as u64,(M*N) as u64,M as u64,N as u64,0];
       let mut right=[b.as_ptr() as u64,M as u64,M as u64,M as u64,1,0];
       let mut cols=[c.as_ptr() as u64, N as u64,N as u64,N as u64,1,0];
       match bad {1=>left[1]-=1,2=>right[1]-=1,3=>cols[1]-=1,_=>{}}
       input[LHS..LHS+6].copy_from_slice(&left);
       input[RHS..RHS+6].copy_from_slice(&right);
       input[COLV..COLV+6].copy_from_slice(&cols);
       let mut out=[u64::MAX;6];
       let status=unsafe{SYMBOL((&mut heap as *mut compact_runtime::Heap).cast(),input.as_ptr(),out.as_mut_ptr())};
       print!("{} {} {} {}",status.status,status.origin,heap.counters.payload_requests,heap.counters.requested_payload_bytes);
       if bad==0||bad==4 {
          assert_eq!(status.status,0);
          assert_eq!((out[1],out[3],out[4]),((M*N) as u64,M as u64,N as u64));
          for i in 0..M { for j in 0..N {
             let term=std::hint::black_box(b[i]*c[j]);
             let expected=a[i*N+j]-std::hint::black_box(term*0.01f64);
             let bits=unsafe{*(out[0] as *const u64).add(i*N+j)};
             assert!(bits==expected.to_bits()||expected.is_nan()&&f64::from_bits(bits).is_nan());
             print!(" {bits:016x}");
          }}
       } else { assert_ne!(status.status,0);assert_eq!(out,[u64::MAX;6]); }
       assert!(a.iter().chain(b).chain(c).zip(&original).all(|(v,o)|v.to_bits()==*o));
       heap.discard_private(); assert_eq!(heap.counters.live_payload_bytes,0);println!();
    }
 }
}
"""
drivers=dict(before=Path(sys.argv[1]).resolve(),after=Path(sys.argv[2]).resolve())
dest=Path(sys.argv[3])
def check(job):
    (m,n),form=job
    key=f"{m}x{n}/{form}"
    code=f'a := data<[f64]:{m},{n}>\nx := factors<[f64]:{m},1>\ny := weights<[f64]:{n},1>\nresult := [[a[i,j] - (x[i] * y[j]) * 0.01 | i <- 1u64..={m}u64]\' | j <- 1u64..={n}u64]\n'
    records=[]
    for label,driver in drivers.items():
        path=dest/key/label
        path.mkdir(parents=True)
        (path/'main.mec').write_text(code)
        write(path/'inputs.json',{tag:dict(shape=[r,c],element='f64',values=[1.]*(r*c)) for tag,r,c in [('data',m,n),('factors',m,1),('weights',n,1)]})
        selector='emit-compact' if form=='original' else 'emit-compact-decoded'
        answer=json.loads(run([driver,'main.mec','inputs.json','0',selector+'=entry.o'],path,'compile'))
        assert answer['status']=='ok',(code,answer)
        meta=read(path/'entry.metadata.json')
        assert meta['output_words']==6 and meta['concrete_heap_context']
        offsets={bytes.fromhex(f['name'].removeprefix('mech-source-input-')).decode():f['input_offset'] for f in meta['inputs']}
        rust=worker
        for tag,v in dict(SYMBOL=meta['symbol'],WORDS=meta['input_words'],ROWS=m,COLS=n,LHS=offsets['data'],RHS=offsets['factors'],COLV=offsets['weights']).items():
            rust=rust.replace(tag,str(v))
        shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',path/'compact_runtime')
        (path/'probe.rs').write_text(rust)
        run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],path,'link')
        output=run(['./probe'],path,'execute')
        (path/'probe.stdout').write_text(output)
        records.append((output,digest(path/'entry.o')))
    assert records[0][0]==records[1][0],key
    cases=len(records[0][0].splitlines())
    assert cases==320
    changed=records[0][1]!=records[1][1]
    print(key,cases,changed,flush=True)
    return key,dict(comparisons=cases,changed=changed)
shapes=[(2,1),(2,2),(3,3),(2,4),(3,5),(2,6),(4,7),(5,8),(6,9),(3,10),(4,11),(5,12),(2,13),(11,17),(12,33),(4,65),(9,66)]
jobs=[(shape,form) for shape in shapes for form in ['original','decoded']]
with ThreadPoolExecutor(max_workers=4) as pool:
    write(dest/'results.json',dict(pool.map(check,jobs)))
