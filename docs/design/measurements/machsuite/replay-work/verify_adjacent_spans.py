"""Check all pairs of adjacent ordered segments and errors in either prefix or suffix."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from recover_workers import REPOSITORY, run, read, write, digest
from itertools import product
import json,sys,shutil
source='''#Pieces(data<[f64]:1,9>, keys<[u64]:1,9>, samples<[f64]:1,4>, start<u64>, end<u64>) => <f64>
  | :Step(at<u64>, sum<f64>)
  | :Done(sum<f64>).
#Pieces(data, keys, samples, start, end) -> :Step(start, 0.25)
  :Step(at, sum)
    | at < end -> {
        item := data[at + 1u64] * samples[keys[at + 1u64] + 1u64]
      } -> :Step(at + 1u64, sum + item)
    | * -> :Done(sum)
  :Done(sum) => sum.

reduce-row(data<[f64]:1,9>, keys<[u64]:1,9>, samples<[f64]:1,4>, stops<[u64]:1,6>, i<u64>) => (result<f64>) :=
  first := stops[i]
  last := stops[i + 1u64]
  result := #Pieces(data, keys, samples, first, last).

[reduce-row(data<[f64]:1,9>, keys<[u64]:1,9>, samples<[f64]:1,4>, stops<[u64]:1,6>, i) | i <- 1u64..=5u64]
'''
runner=r"""
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::Heap;
use std::ffi::c_void;
#[repr(C)] struct Status { status:u64, origin:u64 }
unsafe extern "C" {fn SYMBOL(heap:*mut c_void,input:*const u64,output:*mut u64)->Status;}
const N:usize=SIZE;
fn view(data:&[u64])->[u64;6] {
    let n=data.len() as u64;
    [data.as_ptr() as u64,n,n,1,n,0]
}
fn main(){
    let mut heap=Heap::new();
    let samples=[1.0f64,-2.0,-0.0,0.75].map(f64::to_bits);
    let mut checks=0;
    for lo in 0..=N {for middle in lo..=N {for hi in middle..=N {for kind in 0..15{
        let mut data:Vec<u64>=(0..N).map(|i| {
            [1.0e20f64,-1.0e20,1.0,-0.0,f64::from_bits(1),-1.0,0.25][(i+kind)%7].to_bits()
        }).collect();
        let mut keys=vec![u64::MAX;N];
        for j in lo..hi {keys[j]=if kind==0 {0} else { ((j+kind)%4) as u64 };}
        let mut valid=true;
        let mut bounds=[lo as u64, middle as u64, hi as u64, 0, 0, 0];
        match kind {
            1 if lo<hi=>{keys[lo]=4;valid=false;}
            2 if lo+1<hi=>{keys[lo+1]=u64::MAX;valid=false;}
            3 if lo+2<hi=>{keys[hi-1]=1u64<<32;valid=false;}
            4=>{bounds[2]=u64::MAX;valid=false;}
            5 if lo+1<hi=>{data[lo+1]=f64::NEG_INFINITY.to_bits();}
            6 if lo<hi=>{data[lo]=0x7ff8000000000003;}
            7=>{bounds=[u64::MAX,u64::MAX-1,u64::MAX-2,0,0,0];}
            8=>{bounds[1]=u64::MAX;valid=false;}
            9 if middle<hi=>{keys[middle]=4;valid=false;}
            10 if middle+1<hi=>{keys[middle+1]=u64::MAX;valid=false;}
            11=>{bounds=[u64::MAX,lo as u64,middle as u64,hi as u64,0,0];}
            12=>{bounds=[lo as u64,middle as u64,hi as u64,lo as u64,middle as u64,hi as u64];}
            13=>{bounds[2]=(N+1) as u64;valid=false;}
            14=>{bounds=[u64::MAX,u64::MAX,u64::MAX,lo as u64,middle as u64,hi as u64];}
            _=>{}
        }
        let mut inp=[0;24];
        for (at,bank) in [(DATA,&data[..]),(KEYS,&keys[..]),(SAMPLES,&samples[..]),(STOPS,&bounds[..])] {
            inp[at..at+6].copy_from_slice(&view(bank));
        }
        let mut out=[u64::MAX;6];
        let ret=unsafe {SYMBOL((&mut heap as *mut Heap).cast(),inp.as_ptr(),out.as_mut_ptr())};
        let mut actual=[u64::MAX;5];
        assert_eq!(ret.status==0,valid,"{N} {lo} {hi} {kind}");
        if valid {
            assert_eq!((out[1],out[3],out[4]),(5,1,5));
            assert_ne!(out[5],0);
            actual.copy_from_slice(unsafe{std::slice::from_raw_parts(out[0] as *const u64,5)});
            for r in 0..5 {
                let expected=(bounds[r]..bounds[r+1]).fold(0.25f64,|sum,j|{
                    let i=j as usize;
                    sum+f64::from_bits(data[i])*f64::from_bits(samples[keys[i] as usize])
                });
                assert!(actual[r]==expected.to_bits() || (f64::from_bits(actual[r]).is_nan() && expected.is_nan()),"{N} {lo} {hi} {kind}");
            }
        }else{assert_eq!(out,[u64::MAX;6]);}
        println!("{} {} {} {} {:?}",ret.status,ret.origin,heap.counters.payload_requests,heap.counters.initialized_bytes_copied,actual);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes,0);
        checks+=1;
    }}}}
    assert_eq!(checks,(N+1)*(N+2)*(N+3)/6*15);
}
"""
def build(driver,folder,form,n):
    code=source.replace(':1,9>',':1,'+str(n)+'>')
    folder.mkdir(parents=True)
    (folder/'main.mec').write_text(code)
    write(folder/'inputs.json',{k:dict(shape=[1,a],element=t,values=[0]*a) for k,a,t in [('data',n,'f64'),('keys',n,'u64'),('samples',4,'f64'),('stops',6,'u64')]})
    cmd='emit-compact' if form=='original' else 'emit-compact-decoded'
    result=json.loads(run([driver,'main.mec','inputs.json','0',cmd+'=entry.o'],folder,'compile'))
    assert result['status']=='ok',result
    m=read(folder/'entry.metadata.json')
    assert (m['input_words'],m['output_words'])==(24,6)
    assert m['ordered_gather_folds'][0]['term_capacity']==n
    offsets={bytes.fromhex(p['name'].removeprefix('mech-source-input-')).decode():p['input_offset'] for p in m['inputs']}
    rust=runner.replace('SYMBOL',m['symbol']).replace('SIZE',str(n))
    for name,pos in offsets.items():rust=rust.replace(name.upper(),str(pos))
    (folder/'probe.rs').write_text(rust)
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',folder/'compact_runtime')
    run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],folder,'link')
    result=run(['./probe'],folder,'execute')
    (folder/'probe.stdout').write_text(result)
    return result,digest(folder/'entry.o')
def compare(pair):
    n,form=pair
    path=root/str(n)/form
    a,ha=build(parent,path/'before',form,n)
    b,hb=build(candidate,path/'after',form,n)
    assert len(a.splitlines())==(n+1)*(n+2)*(n+3)//6*15 and a==b
    print(n,form,ha!=hb,len(a.splitlines()),flush=True)
    return f'{n}/{form}',dict(changed=ha!=hb,cases=len(a.splitlines()))
if __name__=='__main__':
    parent,candidate,root=[Path(k).resolve() for k in sys.argv[1:]]
    with ThreadPoolExecutor(max_workers=3) as pool:
        write(root/'results.json',dict(pool.map(compare,product([1,2,3,7,12,17],('original','decoded')))))
