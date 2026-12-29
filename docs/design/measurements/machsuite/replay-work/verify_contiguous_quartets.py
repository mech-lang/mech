"""Exercise general row/column inputs, checked failures and paired term order."""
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
const K:usize=TERMS;
const N:usize=COLS;
fn main() {
 let values=[1e20f64,1.,-1e20,3.25,-0.0,1.,0.0, f64::from_bits(1),f64::MIN_POSITIVE,
        f64::MAX,-f64::INFINITY,f64::INFINITY,f64::from_bits(0x7ff8000012340003),f64::from_bits(0x7ff0000042010071)];
 let mut heap=compact_runtime::Heap::new();
 for mode in 0..64 {
    let x:Vec<f64>=(0..M*K+1).map(|i| values[(i+mode)%if mode<8{7}else{values.len()}]).collect();
    let y:Vec<f64>=(0..K*N+1).map(|i| if mode<7 {1.0} else{values[(i*5+2*mode)%values.len()]}).collect();
    let a=&x[1..];let b=&y[1..];
    let original=a.iter().chain(b).map(|v|v.to_bits()).collect::<Vec<_>>();
    for bad in 0..=4{
       let mut input=[0;WORDS];
       let mut left=[a.as_ptr() as u64, (M*K) as u64,(M*K) as u64,M as u64,K as u64,0];
       let mut right=[b.as_ptr() as u64,(K*N) as u64,(K*N) as u64,K as u64,N as u64,0];
       match bad {1=>left[1]-=1,2=>right[1]-=1,3=>right[3]+=1,_=>{}}
       input[LHS..LHS+6].copy_from_slice(&left);
       input[RHS..RHS+6].copy_from_slice(&right);
       let mut out=[u64::MAX;6];
       let status=unsafe{SYMBOL((&mut heap as *mut compact_runtime::Heap).cast(),input.as_ptr(),out.as_mut_ptr())};
       print!("{} {} {} {}",status.status,status.origin,heap.counters.payload_requests,heap.counters.requested_payload_bytes);
       if bad==0||bad==4 {
          assert_eq!(status.status,0);
          assert_eq!((out[1],out[3],out[4]),((M*N) as u64,M as u64,N as u64));
          for i in 0..M { for j in 0..N {
             let expected=(0..K).fold(0.0f64,|s,k|s+std::hint::black_box(a[i*K+k]*b[k*N+j]));
             let bits=unsafe{*(out[0] as *const u64).add(i*N+j)};
             assert!(bits==expected.to_bits()||expected.is_nan()&&f64::from_bits(bits).is_nan());
             print!(" {bits:016x}");
          }}
       } else { assert_ne!(status.status,0);assert_eq!(out,[u64::MAX;6]); }
       assert!(a.iter().chain(b).zip(&original).all(|(v,o)|v.to_bits()==*o));
       heap.discard_private(); assert_eq!(heap.counters.live_payload_bytes,0);println!();
    }
 }
}
"""
drivers=dict(before=Path(sys.argv[1]).resolve(),after=Path(sys.argv[2]).resolve())
dest=Path(sys.argv[3])
def check(job):
    (m,k,n),form=job
    key=f"{m}x{k}x{n}/{form}"
    code=f'result := left<[f64]:{m},{k}> ** right<[f64]:{k},{n}>\n'
    records=[]
    for label,driver in drivers.items():
        path=dest/key/label
        path.mkdir(parents=True)
        (path/'main.mec').write_text(code)
        write(path/'inputs.json',{tag:dict(shape=[r,c],element='f64',values=[1.]*(r*c)) for tag,r,c in [('left',m,k),('right',k,n)]})
        selector='emit-compact' if form=='original' else 'emit-compact-decoded'
        answer=json.loads(run([driver,'main.mec','inputs.json','0',selector+'=entry.o'],path,'compile'))
        assert answer['status']=='ok',(code,answer)
        meta=read(path/'entry.metadata.json')
        assert meta['output_words']==6 and meta['concrete_heap_context']
        offsets={bytes.fromhex(f['name'].removeprefix('mech-source-input-')).decode():f['input_offset'] for f in meta['inputs']}
        rust=worker
        for tag,v in dict(SYMBOL=meta['symbol'],WORDS=meta['input_words'],ROWS=m,TERMS=k,COLS=n,LHS=offsets['left'],RHS=offsets['right']).items():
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
shapes=[(1,1,1),(3,7,1),(4,1,1),(4,2,1),(4,3,1),(4,17,1),(5,9,1),(6,8,1),(7,31,1),(8,32,1),(9,33,1),(12,7,1),(12,63,1),(16,65,1),(7,4,2),(8,11,3),(9,8,5)]
jobs=[(shape,form) for shape in shapes for form in ['original','decoded']]
with ThreadPoolExecutor(max_workers=4) as pool:
    write(dest/'results.json',dict(pool.map(check,jobs)))
