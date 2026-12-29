"""Cross-check source-order results and first errors for adjacent gathered rows."""
from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path
from string import Template
import json
import shutil
import sys

from recover_workers import REPOSITORY, digest, read, run, write

source = Template("""#Forces(xs<[f64]:1,$rows>, ys<[f64]:1,$rows>, keys<[u64]:1,$cells>, weights<[f64]:1,$terms>) => <([f64]:1,$rows, [f64]:1,$rows, [f64]:1,$rows)>
  | :Start
  | :Row(a<[f64]:1,$rows>, b<[f64]:1,$rows>, c<[f64]:1,$rows>, i<u64>)
  | :Term(a<[f64]:1,$rows>, b<[f64]:1,$rows>, c<[f64]:1,$rows>, i<u64>, q<u64>, x<f64>, y<f64>, z<f64>)
  | :Done(a<[f64]:1,$rows>, b<[f64]:1,$rows>, c<[f64]:1,$rows>).
#Forces(xs, ys, keys, weights) -> :Start
  :Start -> {
    zero := [0.0 | p <- 1u64..=${rows}u64]
  } -> :Row(zero, zero, zero, 1u64)
  :Row(a, b, c, i)
    | i <= ${rows}u64 -> :Term(a, b, c, i, 1u64, 1.5, 0.0, 2.75)
    | * -> :Done(a, b, c)
  :Term(a, b, c, i, q, x, y, z)
    | q <= ${terms}u64 -> {
        k := keys[(i - 1u64) * ${terms}u64 + q]
        da := xs[i] - xs[k + 1u64]
        db := ys[i] + ys[k + 1u64]
        scale := weights[q] * weights[1u64]
      } -> :Term(a, b, c, i, q + 1u64, x - da * scale, y + db * scale, z + da / db)
    | * -> {
        ~next-a := a
        ~next-b := b
        ~next-c := c
        next-a[i] = x
        next-b[i] = y
        next-c[i] = z
      } -> :Row(next-a, next-b, next-c, i + 1u64)
  :Done(a, b, c) => (a, b, c).
#Forces(xs, ys, keys, weights)
""")

harness = Template(r"""
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{Heap, mech_compact_allocate};
use std::ffi::c_void;

const ROWS:usize=$rows;
const TERMS:usize=$terms;
const CELLS:usize=ROWS*TERMS;
const INJECTED:usize=if CELLS>512 {96} else {CELLS};
#[repr(C)] struct Status { status:u64, origin:u64 }
unsafe extern "C" { fn $symbol(heap:*mut c_void,input:*const u64,output:*mut u64)->Status; }

fn desc(heap:&mut Heap<'_>, data:&[u64], len:usize, owned:bool)->[u64;6] {
    let mut d=[data.as_ptr() as u64,len as u64,data.len() as u64,1,len as u64,0];
    if owned {
        let mut p=[0u64;6];
        assert_eq!(unsafe {mech_compact_allocate(heap,data.len() as u64,8,8,0,p.as_mut_ptr())},0);
        unsafe {std::ptr::copy_nonoverlapping(data.as_ptr(),p[0] as *mut u64,data.len())};
        d[0]=p[0];
        d[5]=p[5];
    }
    d
}

fn main() {
    let mut heap=Heap::new();
    for pattern in 0..5 {
        let mut xs:[f64;ROWS]=std::array::from_fn(|i| i as f64 * 0.25 - 2.0);
        let mut ys:[f64;ROWS]=std::array::from_fn(|i| 4.0 - i as f64 * 0.5);
        let mut weights:[f64;TERMS]=std::array::from_fn(|i| (i as f64 + 1.0) * 0.125);
        match pattern {
            1 => { xs[1] = -0.0; ys[2] = -0.0; weights[3] = -0.0; }
            2 => { xs[2] = f64::MAX; ys[3] = f64::NEG_INFINITY; }
            3 => { xs[3] = f64::from_bits(0x7ff8000000000146); ys[2] = f64::from_bits(0x7ff8000000000690); }
            4 => { weights[2] = f64::from_bits(1); }
            _ => {}
        }
        for owned in [false,true] {
            for trial in 0..INJECTED+8 {
                let mut keys:[u64;CELLS]=std::array::from_fn(|j|((3*j+j/TERMS+2)%ROWS) as u64);
                let mut key_len = CELLS;
                let mut x_len = ROWS;
                let mut weight_len = TERMS;
                match trial {
                    i if i<INJECTED => keys[i*(CELLS-1)/(INJECTED-1)]=if i%2==0 { ROWS as u64 } else { u64::MAX },
                    i if i==INJECTED => { keys[TERMS+1]=ROWS as u64; keys[2*TERMS+2]=u64::MAX; }
                    i if i==INJECTED+1 => { keys[TERMS+1]=u64::MAX; keys[2*TERMS+2]=ROWS as u64; }
                    i if i==INJECTED+2 => key_len=CELLS-1,
                    i if i==INJECTED+3 => x_len=ROWS-1,
                    i if i==INJECTED+4 => weight_len=TERMS-1,
                    i if i==INJECTED+5 => keys.fill(0),
                    i if i==INJECTED+6 => keys.fill((ROWS-1) as u64),
                    _=>{}
                }
                let mut packet=[0;24];
                let raw_xs=xs.map(f64::to_bits);
                let raw_ys=ys.map(f64::to_bits);
                let raw_weights=weights.map(f64::to_bits);
                for (port,words,len) in [($xs,&raw_xs[..],x_len),($ys,&raw_ys[..],ROWS),
                                        ($keys,&keys[..],key_len),($weights,&raw_weights[..],weight_len)] {
                    packet[port..port+6].copy_from_slice(&desc(&mut heap,words,len,owned));
                }
                let mut out=[u64::MAX;18];
                let ret=unsafe { $symbol((&mut heap as *mut Heap).cast(),packet.as_ptr(),out.as_mut_ptr()) };
                let result=if ret.status==0 {
                    assert!(trial>=INJECTED+5);
                    let actual=std::array::from_fn::<_,3,_>(|port| {
                        let i=port*6;
                        assert_eq!((out[i+1],out[i+3],out[i+4]),(ROWS as u64,1,ROWS as u64));
                        unsafe { std::slice::from_raw_parts(out[i] as *const u64, ROWS) }
                    });
                    for row in 0..ROWS {
                        let (mut a,mut b,mut c)=(1.5,0.0,2.75);
                        for term in 0..TERMS {
                            let key=keys[row*TERMS+term] as usize;
                            let da=xs[row]-xs[key];
                            let db=ys[row]+ys[key];
                            let scale=weights[term]*weights[0];
                            a-=da*scale;
                            b+=db*scale;
                            c+=da/db;
                        }
                        for (expected,observed) in [a,b,c].into_iter().zip(actual.map(|v|v[row])) {
                            if expected.is_nan() {
                                assert!(f64::from_bits(observed).is_nan());
                            } else {
                                assert_eq!(observed,expected.to_bits(),"pattern {pattern} row {row} trial {trial}");
                            }
                        }
                    }
                    actual.concat()
                } else {
                    assert!(trial<INJECTED+5);
                    assert_eq!(out,[u64::MAX;18]);
                    Vec::new()
                };
                println!("{pattern} {owned} {trial} {} {} {result:?}",ret.status,ret.origin);
                heap.discard_private();
                assert_eq!(heap.counters.live_payload_bytes,0);
            }
        }
    }
}
""")

parent, candidate, root = (Path(p).resolve() for p in sys.argv[1:])

def probe(driver, folder, form, rows, terms):
    cells=rows*terms
    folder.mkdir(parents=True)
    (folder/'main.mec').write_text(source.substitute(rows=rows,terms=terms,cells=cells))
    inputs={p:dict(shape=[1,n],element=t,values=[value]*n) for p,n,t,value in [
        ('xs',rows,'f64',0.0),('ys',rows,'f64',1.0),('keys',cells,'u64',0),('weights',terms,'f64',1.0)]}
    write(folder/'inputs.json',inputs)
    cmd='emit-compact' if form=='original' else 'emit-compact-decoded'
    compile_result=json.loads(run([driver,'main.mec','inputs.json','0',cmd+'=entry.o'],folder,'compile'))
    assert compile_result['status']=='ok',compile_result
    meta=read(folder/'entry.metadata.json')
    assert (meta['input_words'],meta['output_words'])==(24,18)
    [fold]=meta['ordered_float_range_folds']
    assert bool(fold.get('private_row_cycle'))==(terms%2==0), (folder,fold)
    ports={bytes.fromhex(row['name'].removeprefix('mech-source-input-')).decode():row['input_offset']
           for row in meta['inputs']}
    (folder/'probe.rs').write_text(harness.substitute(symbol=meta['symbol'],rows=rows,terms=terms,**ports))
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',folder/'compact_runtime')
    run(['rustc','--edition=2024','-O','--cfg','feature="canonical-native-runtime"','-C','link-arg=entry.o','probe.rs','-o','probe'],folder,'link')
    result=run(['./probe'],folder,'execute')
    (folder/'execute.stdout').write_text(result)
    return result, digest(folder/'entry.o')

def verify(job):
    (rows,terms),form=job
    key=f'{rows}x{terms}/{form}'
    a,old=probe(parent,root/key/'before',form,rows,terms)
    b,new=probe(candidate,root/key/'after',form,rows,terms)
    cells=rows*terms
    cases=((96 if cells>512 else cells)+8)*10
    assert a==b and len(b.splitlines())==cases,(key,next((x for x in zip(a.splitlines(),b.splitlines()) if x[0]!=x[1]),None))
    footprint=(cells+5*rows+terms)*8
    assert (old!=new)==(terms%4==0 and footprint>128*1024),(key,old,new,footprint)
    print(key,cases,old!=new,flush=True)
    return key,dict(cases=cases,changed=old!=new)

with ThreadPoolExecutor(max_workers=3) as workers:
    verified=dict(workers.map(verify,product([(7,4),(8,6),(11,8),(8,12),(9,5),(263,64)],('original','decoded'))))
write(root/'results.json',verified)
print(sum(x['cases'] for x in verified.values()),'checked cases',flush=True)
