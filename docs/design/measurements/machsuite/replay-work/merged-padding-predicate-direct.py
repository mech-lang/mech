"""Check sparse pairs against the parent with values on both sides of the index bound."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from recover_workers import REPOSITORY, run, read, write, digest
from itertools import product
import json,sys,shutil
source='''#Block(data<[f64]:1,LENGTH>, keys<[u64]:1,LENGTH>, samples<[f64]:1,VALUES>, first<u64>) => <f64>
  | :Step(at<u64>, sum<f64>)
  | :Done(sum<f64>).
#Block(data, keys, samples, first) -> :Step(first, 0.0)
  :Step(at, sum)
    | at < first + WIDTHu64 -> {
        item := data[at] * samples[keys[at] + 1u64]
      } -> :Step(at + 1u64, sum + item)
    | * -> :Done(sum)
  :Done(sum) => sum.

[#Block(data<[f64]:1,LENGTH>, keys<[u64]:1,LENGTH>, samples<[f64]:1,VALUES>, (row - 1u64) * WIDTHu64 + 1u64) | row <- 1u64..=33u64]
'''
runner=r"""
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::Heap;
use std::ffi::c_void;
#[repr(C)] struct Status { status:u64, origin:u64 }
unsafe extern "C" {fn SYMBOL(heap:*mut c_void,input:*const u64,output:*mut u64)->Status;}
const N:usize=SIZE;
const V:usize=VALUE_COUNT;
fn view(data:&[u64])->[u64;6] {
    let n=data.len() as u64;
    [data.as_ptr() as u64,n,n,1,n,0]
}
fn main(){
    let mut heap=Heap::new();
    for end in 0..=N {for test in 0..N {for kind in 0..22 {
        let mut data=vec![0u64;33*N];
        let mut keys=vec![0u64;33*N];
        let mut samples=std::array::from_fn::<_,V,_>(|i| [0.75_f64,-1.0,1.0][i%3].to_bits());
        samples[0]=match kind {
            1=>f64::INFINITY,2=>f64::NEG_INFINITY,3=>f64::from_bits(0x7ff8000000123312),
            4=>f64::from_bits(0x7ff0000000123171),5=>-0.0,6=>0.0,7=>f64::from_bits(1),8=>f64::MAX,
            _=>-2.0f64 }.to_bits();
        let mut valid=true;
        for row in 0..33{
            for i in 0..end {
                keys[row*N+i]=1+((row*11+kind*5+i)%(V-1)) as u64;
                data[row*N+i]=[1.0e20f64,-1.0e20,1.0,-0.0,f64::from_bits(1),-1.0,0.25][(i+row+kind)%7].to_bits();
            }
        }
        let pos=((kind+test+end)%33)*N+test;
        match kind {
           9=>{keys[pos]=V as u64;valid=false;},10=>{keys[pos]=u64::MAX;valid=false;},
           11=>data[pos]=(-0.0f64).to_bits(),12=>data[pos]=1,13=>data[pos]=1.25f64.to_bits(),
           14=>{samples[V-1]=f64::INFINITY.to_bits();keys[pos]=(V-1) as u64;},
           15=>{data[pos]=0x7ff8000000123312;},
           16=>{keys[test]=V as u64;keys[N+test]=u64::MAX;valid=false;},
           17=>{data[pos]=0xfff0000000000041;},
           18=>{keys[33*N-1]=(V-1) as u64;},
           19=>{keys[33*N-1]=V as u64;valid=false;},
           20=>{keys[33*N-1]=1u64<<63;valid=false;},
           21=>{keys[0]=V as u64;keys[33*N-1]=u64::MAX;valid=false;},
           _=>{}
        }
        let mut inp=[0;18];
        for (at,bank) in [(DATA,&data[..]),(KEYS,&keys[..]),(SAMPLES,&samples[..])] {
            inp[at..at+6].copy_from_slice(&view(bank));
        }
        let mut out=[u64::MAX;6];
        let ret=unsafe {SYMBOL((&mut heap as *mut Heap).cast(),inp.as_ptr(),out.as_mut_ptr())};
        let mut actual=[u64::MAX;33];
        assert_eq!(ret.status==0,valid,"{N} {end} {test} {kind}");
        if valid {
            assert_eq!((out[1],out[3],out[4]),(33,1,33));
            assert_ne!(out[5],0);
            actual.copy_from_slice(unsafe{std::slice::from_raw_parts(out[0] as *const u64,33)});
            for r in 0..33 {
                let expected=(r*N..(r+1)*N).fold(0.0f64,|sum,j|{
                    let i=j as usize;
                    sum+f64::from_bits(data[i])*f64::from_bits(samples[keys[i] as usize])
                });
                assert!(actual[r]==expected.to_bits() || (f64::from_bits(actual[r]).is_nan() && expected.is_nan()),"{N} {end} {test} {kind}");
            }
        }else{assert_eq!(out,[u64::MAX;6]);}
        println!("{} {} {} {} {:?}",ret.status,ret.origin,heap.counters.payload_requests,heap.counters.initialized_bytes_copied,actual);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes,0);
    }}}
}
"""
def build(driver,folder,form,n,v,negative):
    code=source.replace('LENGTH',str(n*33)).replace('WIDTH',str(n)).replace('VALUES',str(v))
    if negative: code=code.replace(':Step(first, 0.0)', ':Step(first, -0.0)')
    folder.mkdir(parents=True)
    (folder/'main.mec').write_text(code)
    write(folder/'inputs.json',{k:dict(shape=[1,a],element=t,values=[0]*a) for k,a,t in [('data',n*33,'f64'),('keys',n*33,'u64'),('samples',v,'f64')]})
    cmd='emit-compact' if form=='original' else 'emit-compact-decoded'
    result=json.loads(run([driver,'main.mec','inputs.json','0',cmd+'=entry.o'],folder,'compile'))
    assert result['status']=='ok',result
    m=read(folder/'entry.metadata.json')
    assert (m['input_words'],m['output_words'])==(18,6)
    plan, = m['ordered_gather_folds']
    assert plan['fixed_width']==n and plan['gather_length']==v
    offsets={bytes.fromhex(p['name'].removeprefix('mech-source-input-')).decode():p['input_offset'] for p in m['inputs']}
    rust=runner.replace('SYMBOL',m['symbol']).replace('SIZE',str(n)).replace('VALUE_COUNT',str(v))
    if negative: rust=rust.replace('.fold(0.0f64,', '.fold(-0.0f64,')
    for name,pos in offsets.items():rust=rust.replace(name.upper(),str(pos))
    (folder/'probe.rs').write_text(rust)
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',folder/'compact_runtime')
    run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],folder,'link')
    result=run(['./probe'],folder,'execute')
    (folder/'probe.stdout').write_text(result)
    return result,digest(folder/'entry.o')
def compare(pair):
    (n,v),form,negative=pair
    case=f'{n}x{v}' + ('-negzero' if negative else '')
    path=root/case/form
    a,ha=build(parent,path/'before',form,n,v,negative)
    b,hb=build(candidate,path/'after',form,n,v,negative)
    paired = 8<=n<=16 and 33*(16*n+8)+8*v<=128*1024
    assert len(a.splitlines())==(n+1)*n*22 and a==b and (ha!=hb)==paired,(n,v,form,ha!=hb,paired)
    print(n,v,form,ha!=hb,len(a.splitlines()),flush=True)
    return f'{case}/{form}',dict(changed=ha!=hb,cases=len(a.splitlines()))
if __name__=='__main__':
    parent,candidate,root=[Path(k).resolve() for k in sys.argv[1:]]
    widths = [(2,4),(3,37),(7,41),(8,4),(9,513),(10,37),(11,37),(12,37),(13,65),(16,32),(17,37)]
    for width in range(7,14):
        boundary = 16_384 - 33 * (2 * width + 1)
        widths.extend((width, boundary + shift) for shift in (-1,0,1))
    with ThreadPoolExecutor(max_workers=3) as pool:
        programs=list(product(widths,('original','decoded'),(False,)))
        programs+=list(product(((8,4),(10,37),(16,32)),('original','decoded'),(True,)))
        write(root/'results.json',dict(pool.map(compare,programs)))
