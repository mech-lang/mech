from pathlib import Path
from recover_workers import read,write,run
import json,sys
source="#RowSums(xs<[f64]:1,7>, keys<[u64]:1,42>) => <[f64]:1,7>\n  | :Start\n  | :Row(out<[f64]:1,7>, i<u64>)\n  | :Term(out<[f64]:1,7>, i<u64>, q<u64>, total<f64>)\n  | :Done(out<[f64]:1,7>).\n#RowSums(xs, keys) -> :Start\n  :Start -> {\n    empty := [0.0 | j <- 1u64..=7u64]\n  } -> :Row(empty, 1u64)\n  :Row(out, i)\n    | i <= 7u64 -> :Term(out, i, 1u64, 1.5)\n    | * -> :Done(out)\n  :Term(out, i, q, total)\n    | q <= 6u64 -> {\n        k := keys[(i - 1u64) * 6u64 + q]\n        term := xs[i] * xs[k + 1u64]\n      } -> :Term(out, i, q + 1u64, total - term)\n    | * -> {\n        ~next := out\n        next[i] = total\n      } -> :Row(next, i + 1u64)\n  :Done(out) => out.\n#RowSums(xs<[f64]:1,7>, keys<[u64]:1,42>)\n"
def variants(s):
    return {
        'signed_seed':s, 'four':s.replace('q <= 6u64','q <= 4u64'),
        'shifted_store':s.replace('next[i]','next[q]'),
        'changed_step':s.replace(':Row(next, i + 1u64)',':Row(next, i + 2u64)'),
        'odd':s.replace('q <= 6u64','q <= 5u64'),
        'short_keys':s.replace('1,42','1,41'), 'long_rows':s.replace('i <= 7u64','i <= 8u64'),
    }
from concurrent.futures import ThreadPoolExecutor
import shutil
from recover_workers import REPOSITORY
baseline,compiler,out=map(lambda s: Path(s).resolve(),sys.argv[1:])
HARNESS=r"""
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{Heap,mech_compact_allocate};
use std::ffi::c_void;
#[repr(C)]
struct Status { status: u64, origin: u64 }
unsafe extern "C" {fn SYMBOL(heap:*mut c_void,input:*const u64,output:*mut u64)->Status;}
fn desc(heap:&mut Heap, data:&[u64], len:usize, owned:bool)->[u64;6] {
    let mut d=[data.as_ptr() as u64, len as u64, data.len() as u64,1,len as u64,0];
    if owned {
        let mut p=[0u64;6];
        assert_eq!(unsafe {mech_compact_allocate(heap,data.len() as u64,8,8,0,p.as_mut_ptr())},0);
        unsafe{std::ptr::copy_nonoverlapping(data.as_ptr(),p[0] as *mut u64,data.len())};
        d[0]=p[0];d[5]=p[5];
    }
    d
}
fn main(){
    let mut h=Heap::new();
    for pattern in 0..4 {
        let mut xs=[1.0f64,-0.0,0.0,1e-40,42.5,0.01234567890123456,-11.125];
        match pattern {1=>xs[1]=f64::MAX,2=>xs[5]=f64::from_bits(0x7ff8000000000064),3=>xs[2]=f64::INFINITY,_=>{}}
        let xs=xs.map(f64::to_bits);
        for backing in 0..4 {
            for i in 0..(2*CELLS+9) {
                let mut keys:[u64;CELLS]=std::array::from_fn(|j|((3*j+2)%7) as u64);
                let (mut xl,mut kl)=(7,CELLS);
                if i<CELLS {keys[i]=7} else if i<2*CELLS {keys[i-CELLS]=u64::MAX} else {
                    match i-2*CELLS { 0=>xl=0,1=>xl=6,2=>kl=0,3=>kl=CELLS-2,4=>kl=CELLS/2,5=>keys.fill(0),6=>keys.fill(6),_=>{}}
                }
                let mut packet=[0u64;12];
                packet[XS..XS+6].copy_from_slice(&desc(&mut h,&xs,xl,backing&1!=0));
                packet[KEYS..KEYS+6].copy_from_slice(&desc(&mut h,&keys,kl,backing&2!=0));
                let mut out=[u64::MAX;6];
                let status=unsafe{SYMBOL((&mut h as *mut Heap).cast(),packet.as_ptr(),out.as_mut_ptr())};
                let result = if status.status==0{
                    assert_eq!(out[1],7);
                    unsafe{std::slice::from_raw_parts(out[0] as *const u64,7)}.to_vec()
                }else{vec![]};
                println!("{} {} {result:?}",status.status,status.origin);
                h.discard_private();assert_eq!(h.counters.live_payload_bytes,0);
            }
        }
    }
}
"""
def test(pair):
    name,form=pair
    path=out/name/form
    n=41 if name=='short_keys' else 42
    def probe(label,driver):
        p=path/label
        p.mkdir(parents=True)
        inp={"xs":{"shape":[1,7],"element":"f64","values":[1.0]*7},"keys":{"shape":[1,n],"element":"u64","values":[1]*n}}
        write(p/'inputs.json',inp)
        (p/'main.mec').write_text(variants(source)[name])
        cmd="emit-compact-decoded" if form=="decoded" else "emit-compact"
        result=json.loads(run([driver,'main.mec','inputs.json','0',cmd+'=entry.o'],p,'compile'))
        assert result['status']=='ok'
        meta=read(p/'entry.metadata.json')
        [fold]=meta['ordered_float_range_folds']
        assert bool(fold.get('private_row_cycle'))==(label=='after' and name in ['signed_seed','four'])
        assert meta["input_words"]==12 and meta['output_words']==6
        h=HARNESS.replace('SYMBOL',meta['symbol']).replace('CELLS',str(n))
        for item in meta["inputs"]:
            port=bytes.fromhex(item["name"].removeprefix("mech-source-input-")).decode().upper()
            h=h.replace(port,str(item['input_offset']))
        (p/'probe.rs').write_text(h)
        shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',p/'compact_runtime')
        run(['rustc','--edition=2024','-O','--cfg','feature="canonical-native-runtime"','-C','link-arg=entry.o','probe.rs','-o','probe'],p,'link')
        return run(['./probe'],p,'execute').splitlines()
    a,b=probe('before',baseline),probe('after',compiler)
    assert len(a)==(n*2+9)*16
    assert a==b,(pair,next((x for x in enumerate(zip(a,b)) if x[1][0]!=x[1][1]),None))
    changed=(path/'before/entry.o').read_bytes()!=(path/'after/entry.o').read_bytes()
    assert changed==(name in ['signed_seed','four'])
    print(name,form,len(b),changed,flush=True)
    return name+'/'+form,len(b)
with ThreadPoolExecutor(max_workers=3) as pool:
    result=dict(pool.map(test,[(k,f) for k in variants(source) for f in ['original','decoded']]))
write(out/'results.json',result)
print(sum(result.values()),'linked comparisons')
