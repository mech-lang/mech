"""Check unaligned rows, scalar operand order, exceptional values, shapes, and input immutability."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import shutil,sys,json
from recover_workers import REPOSITORY,run,read,write,digest

worker=r"""
#![allow(dead_code)]
mod compact_runtime;
use std::ffi::c_void;
#[repr(C)]
struct NativeStatus { status: u64, origin: u64 }
unsafe extern "C" {
 fn SYMBOL(heap: *mut c_void, input: *const u64, output: *mut u64) -> NativeStatus;
}
fn main() {
 let mut heap=compact_runtime::Heap::new();
 let contents=[0.0,-0.0,1.25,-3.5,0.125,f64::from_bits(1),f64::MAX,f64::INFINITY,f64::NEG_INFINITY,
    f64::from_bits(0x7ff8_0000_8201_0503),f64::MIN_POSITIVE];
 for variant in 0..contents.len() {
    let values:Vec<f64>=(0..ROWS*COLUMNS).map(|i| contents[(i+variant)%contents.len()]).collect();
    let original=values.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    let n=values.len() as u64;
    for &s in &contents {
        for (r,c,len) in [(ROWS,COLUMNS,n),(ROWS,COLUMNS,n-1),(n,1,n),(0,0,0),(ROWS,COLUMNS,n)] {
            let mut input=[0;INPUT_WORDS];
            input[ARRAY..ARRAY+6].copy_from_slice(&[values.as_ptr() as u64,len,n,r,c,0]);
            input[SCALAR]=s.to_bits();
            let mut out=[u64::MAX;6];
            let status=unsafe{ SYMBOL((&mut heap as *mut compact_runtime::Heap).cast(),input.as_ptr(),out.as_mut_ptr()) };
            print!("{} {} {} {}",status.status,status.origin,heap.counters.payload_requests,heap.counters.requested_payload_bytes);
            if status.status==0 {
                let [data,length,capacity,rows,cols,_owner]=out;
                assert!(length<=capacity && length==rows*cols && length<=n);
                print!(" {length} {rows} {cols}");
                for i in 0..length as usize {
                    let v=values[i];
                    let x:f64=EXPRESSION;
                    let y=unsafe{*(data as *const u64).add(i)};
                    if x.is_nan(){assert!(f64::from_bits(y).is_nan())}else{assert_eq!(x.to_bits(),y);}
                    print!(" {y:016x}");
                }
            }else{assert_eq!(out,[u64::MAX;6]);}
            if (r,c,len)==(ROWS,COLUMNS,n){assert_eq!(status.status,0);}
            assert!(original.iter().zip(&values).all(|(&v,x)|v==x.to_bits()));
            heap.discard_private();
            assert_eq!(heap.counters.live_payload_bytes,0);
            println!();
        }
    }
 }
}
"""
drivers=dict(before=Path(sys.argv[1]).resolve(),after=Path(sys.argv[2]).resolve())
dest=Path(sys.argv[3])
def verify(job):
    index,shape,form=job
    op="+-*/"[min(index//2,3)]
    data="values<[f64]:%d,%d>"%shape
    scalar="factor<f64>"
    src='result := '+f" {op} ".join([data,scalar][::(-1 if index%2 else 1)])+'\n'
    exp=f's {op} v' if index%2 else f'v {op} s'
    if index==8:
        src=f"result := ({data} / {scalar}) / factor\n"
        exp="(v / s) / s"
    key=f"{index}-{shape[0]}x{shape[1]}/{form}"
    records=[]
    for label,driver in drivers.items():
        path=dest/key/label
        path.mkdir(parents=True)
        (path/'main.mec').write_text(src)
        write(path/'inputs.json',dict(values=dict(shape=shape,element='f64',values=[1.0]*(shape[0]*shape[1])),factor=2.0))
        selector='emit-compact' if form=='original' else 'emit-compact-decoded'
        answer=json.loads(run([driver,'main.mec','inputs.json','0',selector+'=entry.o'],path,'compile'))
        assert answer['status']=='ok',(src,answer)
        m=read(path/'entry.metadata.json')
        assert m['output_words']==6 and m['concrete_heap_context'],m
        offsets={bytes.fromhex(f['name'].removeprefix('mech-source-input-')).decode():f['input_offset'] for f in m['inputs']}
        rust=worker
        for k,v in dict(SYMBOL=m['symbol'],INPUT_WORDS=m['input_words'],ROWS=shape[0],COLUMNS=shape[1],
                        EXPRESSION=exp,SCALAR=offsets['factor'],ARRAY=offsets['values']).items():
            rust=rust.replace(k,str(v))
        shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',path/'compact_runtime')
        (path/'probe.rs').write_text(rust)
        run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],path,'link')
        out=run(['./probe'],path,'execute')
        (path/'probe.stdout').write_text(out)
        shared=b'mech_compact_divide_by_scalar' in (path/'entry.o').read_bytes()
        assert shared==(index==8),(src,label,shared)
        records.append((out,digest(path/'entry.o')))
    assert records[0][0]==records[1][0],key
    n=len(records[0][0].splitlines())
    assert n==605
    changed=records[0][1]!=records[1][1]
    assert changed==(index==8)
    print(key,n,changed,flush=True)
    return key,dict(comparisons=n,changed=changed)
jobs=[(i,shape,form) for i in (6,7,8) for shape in (((3,3),(3,8)) if i!=8 else [(1,n) for n in range(1,18)]+[(2,11),(3,13),(5,8),(6,11)]+[(1,n) for n in (63,64,65,127,128,129,137)]+[(4,16),(7,19)]) for form in ["original","decoded"]]
with ThreadPoolExecutor(max_workers=4) as pool:
    write(dest/'results.json',dict(pool.map(verify,jobs)))
