"""Compare checked signed product windows with an independent result at varied lengths and both parities."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from recover_workers import REPOSITORY, run, read, write, digest
import json,sys,shutil
from itertools import product
source='''weighted(a<[i64]:1,N>, b<[i64]:1,N>, i<u64>) => (v<i64>) :=
  row := (i - 1u64) / Wu64
  column := (i - 1u64) % Wu64
  inside := row > 0u64 && row < Hu64 && column > 0u64 && column < Ku64
  v := (inside? | true => (a[i - Wu64] + a[i] - a[i + Wu64]) * 3i64 + (b[i + Wu64] - b[i] + b[i - Wu64]) * 2i64 | false => b[i]).

[weighted(a, b, i) | i <- 1u64..=Nu64]
'''
runner=r"""
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::Heap;
use std::ffi::c_void;
#[repr(C)] struct Status { status:u64, origin:u64 }
unsafe extern "C" {fn SYMBOL(heap:*mut c_void,input:*const u64,output:*mut u64)->Status;}
const W:usize=WIDTH;
const N:usize=SIZE;
fn view(data:&[i64])->[u64;6] { [data.as_ptr() as u64, N as u64,N as u64,1,N as u64,0] }
fn main(){
    let mut heap=Heap::new();
    for trial in 0..96i64 {
        let mut a:Vec<i64>=(0..N).map(|i| ((i as i64*77+59*trial)%345)-165).collect();
        let mut b:Vec<i64>=(0..N).map(|i| (3017 - (i as i64*45+31*trial))%119).collect();
        let peak=MAXIMAL;
        match trial%12 {
            0=>{ a.fill(peak); b.fill(-peak); },
            1=>{ a.fill(-peak); b.fill(-peak); },
            2=>{ a.fill(peak+1); },
            3=>{ a[N/2]=i32::MAX as i64+1; b[N/2]=-17; },
            4=>{ b[9]=-32768; a[3]=32767; },
            5=>{ a[N/2]=i16::MIN as i64-1; },
            6=>{ for i in 0..N {a[i]=if i%2==0 {-peak} else {peak};} },
            _=>(),
        }
        if trial%3==1 { b[0]=i64::MIN; b[N-1]=i64::MAX; }
        let b=if trial%3==2 {&a} else {&b};
        let mut inp=[0;12];
        inp[PORTA..PORTA+6].copy_from_slice(&view(&a));
        inp[PORTB..PORTB+6].copy_from_slice(&view(b));
        let mut out=[u64::MAX;6];
        let ret=unsafe{ SYMBOL((&mut heap as *mut Heap).cast(),inp.as_ptr(),out.as_mut_ptr()) };
        assert_eq!(ret.status,0);
        assert_eq!((out[1],out[3],out[4]),(N as u64,1,N as u64));
        assert_ne!(out[5],0);
        let data=unsafe{std::slice::from_raw_parts(out[0] as *const i64,N)};
        for (i,&value) in data.iter().enumerate(){
            let want=if i/W>0 && i/W<N/W-1 && i%W>0 && i%W<W-1 {
                (a[i-W]+a[i]-a[i+W])*3+(b[i+W]-b[i]+b[i-W])*2
            }else{ b[i] };
            assert_eq!(want,value,"{} {} {}",trial,i,W);
        }
        println!("{} {} {} {}",trial,ret.origin,heap.counters.payload_requests,heap.counters.initialized_bytes_copied);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes,0);
    }
}
"""
def build(driver,folder,form,r,w,mode):
    n=r*w
    pred='row > 0u64 && row < Hu64'
    result='(a[i - Wu64] + a[i] - a[i + Wu64]) * 3i64 + (b[i + Wu64] - b[i] + b[i - Wu64]) * 2i64'
    y='i/W>0 && i/W<N/W-1'
    z='(a[i-W]+a[i]-a[i+W])*3+(b[i+W]-b[i]+b[i-W])*2'
    h=r-1
    raw=source
    asm=runner
    terms=[('a[i - Wu64]','a[i-W]'),('a[i]','a[i]'),('a[i + Wu64]','a[i+W]'),('a[i - 1u64]','a[i-1]'),('a[i + 1u64]','a[i+1]'),('b[i - Wu64]','b[i-W]'),('b[i]','b[i]'),('b[i + Wu64]','b[i+W]'),('b[i - 1u64]','b[i-1]'),('b[i + 1u64]','b[i+1]')]
    count=int(mode)
    different=[(0,2),(1,0),(2,1),(3,3),(4,1),(1,3),(2,0),(4,4)]
    if count%2:
        terms=terms[:5]+[(f'b[{v}u64]',f'b[{v-1}]') for v in range(2,7)]
    raw=raw.replace(result,' + '.join(terms[u][0]+' * '+terms[5+v][0] for u,v in different[:count]))
    asm=asm.replace(z,'+'.join(terms[u][1]+'*'+terms[5+v][1] for u,v in different[:count]))
    asm=asm.replace('MAXIMAL',str(int((2147483647/count)**.5)))
    code=raw.replace('N',str(n)).replace('W',str(w)).replace('H',str(h)).replace('K',str(w-1))
    folder.mkdir(parents=True)
    (folder/'main.mec').write_text(code)
    write(folder/'inputs.json',{k:dict(shape=[1,n],element='i64',values=[0]*n) for k in ('a','b')})
    cmd='emit-compact' if form=='original' else 'emit-compact-decoded'
    result=json.loads(run([driver,'main.mec','inputs.json','0',cmd+'=entry.o'],folder,'compile'))
    assert result['status']=='ok',result
    m=read(folder/'entry.metadata.json')
    assert (m['input_words'],m['output_words'])==(12,6)
    offsets={bytes.fromhex(p['name'].removeprefix('mech-source-input-')).decode():p['input_offset'] for p in m['inputs']}
    rust=asm.replace('SYMBOL',m['symbol']).replace('WIDTH',str(w)).replace('SIZE',str(n)).replace('PORTA',str(offsets['a'])).replace('PORTB',str(offsets['b']))
    (folder/'probe.rs').write_text(rust)
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',folder/'compact_runtime')
    run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],folder,'link')
    result=run(['./probe'],folder,'execute')
    (folder/'probe.stdout').write_text(result)
    return result,digest(folder/'entry.o')
def compare(pair):
    (r,w),form,mode=pair
    path=root/mode/f'{r}-{w}'/form
    a,ha=build(parent,path/'before',form,r,w,mode)
    b,hb=build(candidate,path/'after',form,r,w,mode)
    assert a==b and len(b.splitlines())==96
    if w<10: assert ha==hb,(r,w,mode,ha,hb)
    if int(mode)==3:
        # Three streams per source. The first and last corners are untouched.
        # Preserve the prior width where the scan cannot be amortized.
        eligible=(w-2>=8 and 3*(r-2)*(w-2)>=2*(r*w-2))
        size=((2*(r*w-2)+15)//16)*16
        separate=(8*r*w-size+2*(r-4)*w < 8*w*(r-1))
        assert (ha!=hb)==(eligible and not separate and size<=8192),(r,w,mode,ha,hb,eligible,separate)
    print(r,w,form,ha!=hb,96,flush=True)
    return f'{mode}/{r}-{w}/{form}',dict(changed=ha!=hb,cases=96,words=r*w*96)
if __name__=='__main__':
    parent,candidate,root=[Path(k).resolve() for k in sys.argv[1:]]
    with ThreadPoolExecutor(max_workers=3) as pool:
        write(root/'results.json',dict(pool.map(compare,product([(35,10),(34,7),(33,8),(35,9),(17,15),(21,11),(6,24),(5,32),(8,17)],('original','decoded'),('3','4','5','6','7','8')))))
