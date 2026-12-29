from pathlib import Path
from recover_workers import run,write,read
from sys import argv
import json
before,after,out=map(lambda s:Path(s).resolve(),argv[1:])
src="xs := values<[f64]:1,17>\nfresh := [xs[i] + 2.0 | i <- 1u64..=17u64]\nscaled := fresh / divisor<f64>\nscaled\n"
def variants(s):
    return {'last':s, 'live':s.removesuffix('scaled\n')+'(fresh, scaled)\n',
        'external':s.replace('fresh /','xs /'),
        'alias':s.replace('fresh / divisor<f64>',"fresh / fresh'"),
        'reverse':s.replace('fresh / divisor<f64>','divisor<f64> / fresh'),
        'scalar':s.replace('fresh / divisor<f64>','fresh * divisor<f64>')}

from concurrent.futures import ThreadPoolExecutor
from recover_workers import REPOSITORY,digest
import shutil
HARNESS=r"""
#![allow(unused_imports,dead_code)]
mod compact_runtime;
use compact_runtime::{Heap,WorkspaceRequirements,WorkspaceSlot,Workspace,NativeStatus};
use std::{ffi::c_void,mem::MaybeUninit,slice};
unsafe extern "C" {fn SYMBOL(heap:*mut c_void,input:*const u64,output:*mut u64)->NativeStatus;}
fn main(){
    for (mode,(bytes,slots)) in [(0,0),(8192,32),(8192,1),(136,8),(135,8),(0,0),(8192,2),(272,2)].into_iter().enumerate() {
        let mut arena=vec![MaybeUninit::<u64>::uninit();(bytes+7)/8];
        let mut records:Vec<WorkspaceSlot>=(0..slots).map(|_|Default::default()).collect();
        let mut ws;
        let mut heap=if mode==0 {Heap::new()}else{
            let req=WorkspaceRequirements::from_limits(bytes,slots,8).unwrap();
            ws=Workspace::new(req,&mut arena,&mut records).unwrap();
            Heap::with_workspace(&mut ws).unwrap()
        };
        for (test,scale) in [1.25f64,-0.0,0.0,1e308,f64::NAN,f64::INFINITY,-3.25].into_iter().enumerate() {
            for n in [17,15,0,17] {
                let mut xs:[u64;17]=std::array::from_fn(|i| ((i as f64)*0.7-2.0).to_bits());
                xs[5]=scale.to_bits();
                let mut packet=[0u64;INPUT_WORDS];
                packet[VALUES..VALUES+6].copy_from_slice(&[xs.as_ptr() as u64,n,17,1,n,0]);
                ASSIGN
                let mut output=[u64::MAX;OUTPUT_WORDS];
                let requests=heap.counters.payload_requests;
                let payload=heap.counters.requested_payload_bytes;
                let status=unsafe{SYMBOL((&mut heap as *mut Heap).cast(),packet.as_ptr(),output.as_mut_ptr())};
                let mut values=vec![];
                if status.status==0 {
                    for desc in output.chunks_exact(6) {
                        let [data,len,cap,r,c,_]=<[u64;6]>::try_from(desc).unwrap();
                        assert!(cap>=len && r.checked_mul(c)==Some(len));
                        values.push(r);values.push(c);
                        if len>0 {assert_ne!(data,0);values.extend(unsafe{slice::from_raw_parts(data as *const u64,len as usize)});}
                    }
                }else{assert_eq!(output,[u64::MAX;OUTPUT_WORDS]);}
                println!("{mode} {test} {n} {} {} {values:?}|{} {}",status.status,status.origin,heap.counters.payload_requests-requests,heap.counters.requested_payload_bytes-payload);
                heap.discard_private();assert_eq!(heap.counters.live_payload_bytes,0);
                if mode!=0 {heap.reset_workspace().unwrap();}
            }
        }
    }
}
"""
def test(pair):
    name,form=pair
    program=variants(src)[name]
    def probe(driver,label):
        p=out/name/form/label
        p.mkdir(parents=True)
        inp={'values':dict(shape=[1,17],element='f64',values=[i/7 for i in range(17)])}
        if 'divisor' in program:inp['divisor']=2.125
        write(p/'inputs.json',inp)
        (p/'main.mec').write_text(program)
        cmd='emit-compact-decoded' if form=='decoded' else 'emit-compact'
        r=json.loads(run([driver,'main.mec','inputs.json','0',cmd+'=entry.o'],p,'compile'))
        assert r['status']=='ok',r
        m=read(p/'entry.metadata.json')
        proof=[v for k,v in m.items() if 'reuse' in k]
        assert bool(proof)==(label=='B' and name not in ['live','external']), (pair,proof)
        offsets={bytes.fromhex(port['name'].removeprefix('mech-source-input-')).decode():port['input_offset'] for port in m['inputs']}
        emit=f"packet[{offsets['divisor']}]=scale.to_bits();" if 'divisor' in offsets else ""
        text=HARNESS.replace("SYMBOL",m["symbol"]).replace("INPUT_WORDS",str(m["input_words"])).replace("OUTPUT_WORDS",str(m["output_words"])).replace("VALUES",str(offsets["values"])).replace("ASSIGN",emit)
        (p/'probe.rs').write_text(text)
        shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',p/'compact_runtime')
        run(['rustc','--edition=2024','-C','opt-level=3','--cfg','feature="canonical-native-runtime"','-C','link-arg=entry.o','probe.rs','-o','probe'],p,'link')
        output=run(['./probe'],p,'execute')
        (p/'probe.stdout').write_text(output)
        return output.splitlines()
    a,b=probe(before,'A'),probe(after,'B')
    assert len(a)==len(b)==224
    for i,(r,s) in enumerate(zip(a,b)):
        assert r.split('|')[0]==s.split('|')[0],(pair,i,r,s)
        if not r.startswith('0 ') or name in ('live','external','alias'):
            assert r==s,(pair,i,r,s)
    d=[x[0].split('|')[1] for x in (a,b)]
    print(name,form,len(a),d,flush=True)
    return name+'/'+form,dict(cases=len(a),requests=d)
with ThreadPoolExecutor(max_workers=3) as pool:
    result=dict(pool.map(test,[(k,f) for k in variants(src) for f in ['original','decoded']]))
write(out/'results.json',result)
print(sum(r['cases'] for r in result.values()),'linked comparisons')
