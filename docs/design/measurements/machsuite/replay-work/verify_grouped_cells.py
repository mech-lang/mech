"""Exercise full groups, odd widths, scalar tails, control cases and precise replay."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import shutil,sys,json
from recover_workers import REPOSITORY,run,read,write,digest
worker=r"""
#![allow(dead_code)]
mod compact_runtime;
use std::ffi::c_void;
#[repr(C)]
struct NativeStatus { status:u64,origin:u64 }
unsafe extern "C" {
 fn SYMBOL(heap: *mut c_void,input:*const u64,output:*mut u64) -> NativeStatus;
}
fn main(){
 let mut heap=compact_runtime::Heap::new();
 let (rows,cols,k,nx,ny):(usize,usize,usize,usize,usize)=(ROWS,COLS,PITCH,XLEN,YLEN);
 let n=rows*cols;
 for t in 0..39 {
    let values=|length:usize,j:usize| -> Vec<f64>{
        (0..length).map(|i| {
            let ordinary=(((i*17+j*37+3*t)%97) as f64-47.)/7.;
            if i!=(3*t+j)%length {return ordinary}
            match t%13{
                0=>ordinary,1=>0.,2=>-0.,3=>f64::MAX,4=>f64::INFINITY,
                5=>f64::NEG_INFINITY,6=>f64::from_bits(1),7=>f64::MIN_POSITIVE,
                8=>f64::from_bits(0x7ff8_0123_4321_9987),9=>f64::from_bits(0xfff8_3210_0987_0034),
                10=>-f64::MAX,11=>1e-208,_=>-1e17,
            }
        }).collect()
    };
    let a=values(n,0);
    let x=values(nx,1);
    let y=values(ny,2);
    let original=a.iter().chain(&x).chain(&y).map(|x|x.to_bits()).collect::<Vec<_>>();
    for scenario in 0..11{
       let mut input=[0u64;INPUT_WORDS];
       for (position,vs,h,w) in [(MAT_AT,&a,rows,cols),(X_AT,&x,nx,1),(Y_AT,&y,1,ny)]{
            input[position..position+6].copy_from_slice(&[vs.as_ptr() as u64,vs.len() as u64,vs.len() as u64,h as u64,w as u64,0]);
       }
       match scenario{
          1=>input[MAT_AT+1]-=1,2=>input[X_AT+1]-=1,3=>input[Y_AT+1]-=1,
          4=>input.swap(MAT_AT+3,MAT_AT+4),
          5=>input.swap(X_AT+3,X_AT+4),6=>input.swap(Y_AT+3,Y_AT+4),
          7=>input[X_AT+3]=0,8=>input[MAT_AT+4]=u64::MAX,9=>input[Y_AT+1]=0,
          _=>{}
       }
       let req=heap.counters.payload_requests;
       let bytes=heap.counters.requested_payload_bytes;
       let mut out=[u64::MAX;6];
       let status=unsafe{SYMBOL((&mut heap as *mut compact_runtime::Heap).cast(),input.as_ptr(),out.as_mut_ptr())};
       print!("{} {} {} {} {} {}",t,scenario,status.status,status.origin,heap.counters.payload_requests-req,heap.counters.requested_payload_bytes-bytes);
       let check=ADMITTED_CASE && (scenario==0 || scenario==10);
       if check && t%13==0 {assert_eq!(status.status,0);}
       if status.status==0{
          let [ptr,len,cap,h,w,_owner]=out;
          assert!(len<=cap && len==h*w && len==n as u64 && ptr!=0);
          print!(" {len} {h} {w}");
          for i in 0..n{
             let result=unsafe{*(ptr as *const u64).add(i)};
             if check {
                let expected=a[i]-(x[i/k]*y[i%k])*0.125;
                if expected.is_nan(){assert!(f64::from_bits(result).is_nan())}
                else{assert_eq!(expected.to_bits(),result,"{t} {i}");}
             }
             print!(" {result:016x}");
          }
       } else {assert_eq!(out,[u64::MAX;6]);}
       assert!(original.iter().zip(a.iter().chain(&x).chain(&y)).all(|(&v,y)|v==y.to_bits()));
       heap.discard_private();
       assert_eq!(heap.counters.live_payload_bytes,0);
       println!();
    }
 }
}
"""
drivers=dict(before=Path(sys.argv[1]).resolve(),after=Path(sys.argv[2]).resolve())
dest=Path(sys.argv[3])
def verify(job):
    (rows,cols,k,control),form=job
    x=(rows*cols+k-1)//k
    y=k
    factor=f"((i - 1u64) * {cols}u64 + j - 1u64)"
    quotient=f"{factor} / {k}u64 + 1u64"
    remainder=f"{factor} % {k}u64 + 1u64"
    matrix='a[i,j]'
    if control=='mixed':remainder=remainder.replace(f'% {k}u64',f'% {k-1}u64')
    if control=='shifted':quotient=quotient.replace('i - 1u64','i - 2u64')
    if control=='stride':quotient,remainder=[s.replace(f'* {cols}u64',f'* {cols-1}u64') for s in [quotient,remainder]]
    if control=='transposed':matrix='a[j,i]'
    if control=='axis':remainder=remainder.replace('+ j','+ i')
    src=f"""a := matrix<[f64]:{rows},{cols}>
x := factors<[f64]:{x},1>
y := coefficients<[f64]:1,{y}>
result := [[{matrix} - (x[{quotient}] * y[{remainder}]) * 0.125 | i <- 1u64..={rows}u64]' | j <- 1u64..={cols}u64]
"""
    key=f"{control}-{rows}x{cols}-by-{k}/{form}"
    records=[]
    for label,driver in drivers.items():
        path=dest/key/label
        path.mkdir(parents=True)
        (path/'main.mec').write_text(src)
        write(path/'inputs.json',{name:dict(shape=[r,c],element='f64',values=[1.]*(r*c)) for name,r,c in [('matrix',rows,cols),('factors',x,1),('coefficients',1,y)]})
        selector='emit-compact' if form=='original' else 'emit-compact-decoded'
        ans=json.loads(run([driver,'main.mec','inputs.json','0',selector+'=entry.o'],path,'compile'))
        assert ans['status']=='ok',(src,ans)
        m=read(path/'entry.metadata.json')
        assert m['output_words']==6 and m['concrete_heap_context'],m
        offsets={bytes.fromhex(f['name'].removeprefix('mech-source-input-')).decode():f['input_offset'] for f in m['inputs']}
        rust=worker
        for name,v in dict(SYMBOL=m['symbol'],INPUT_WORDS=m['input_words'],ROWS=rows,COLS=cols,XLEN=x,YLEN=y,
                           MAT_AT=offsets['matrix'],X_AT=offsets['factors'],Y_AT=offsets['coefficients'],
                           ADMITTED_CASE=str(control in ('ok','ragged')).lower(),PITCH=k).items():
            rust=rust.replace(name,str(v))
        shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',path/'compact_runtime')
        (path/'probe.rs').write_text(rust)
        run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],path,'link')
        data=run(['./probe'],path,'execute')
        (path/'probe.stdout').write_text(data)
        records.append((data,digest(path/'entry.o')))
    assert records[0][0]==records[1][0],key
    n=len(records[0][0].splitlines())
    assert n==429
    changed=records[0][1]!=records[1][1]
    if control in ('mixed','axis','shifted','transposed'):assert not changed,key
    if control=='ok':assert changed,key
    print(key,n,changed,flush=True)
    return key,dict(comparisons=n,changed=changed)
specs=[(r,c,k,'ok') for r,c,k in [(5,6,10),(4,7,4),(9,4,3),(3,8,6),(6,5,15),(5,9,5),(7,4,7),(8,7,2)]]
specs.extend([(5,6,4,'ragged'),(5,6,10,'mixed'),(5,6,10,'shifted'),(5,6,10,'stride'),(5,5,5,'transposed'),(5,6,10,'axis')])
jobs=[(item,form) for item in specs for form in ['original','decoded']]
with ThreadPoolExecutor(max_workers=4) as pool:
    write(dest/'results.json',dict(pool.map(verify,jobs)))
