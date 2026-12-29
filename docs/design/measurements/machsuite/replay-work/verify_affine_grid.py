"""Exercise the same compiler on independent non-square grids and observable failures."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from recover_workers import REPOSITORY,write,read,run,digest
from verify_score_row_runs import HARNESS
from verify_range_replay import INJECT
import json,shutil,sys
SAMPLE="grid-value(index<u64>) => (value<i64>) :=\n  row := (index - 7u64) / 17u64\n  col := (index - 7u64) % 17u64\n  x<i64> := col\n  y<i64> := row\n  value := (row == 3u64? | true => 8i64 - x * 2i64 | false => (col == 5u64? | true => y + 6i64 | false => 7i64)).\n\n[grid-value(index) | index <- 7u64..=193u64]\n"
RUNNER=HARNESS.split('fn borrowed')[0]+r"""
fn main(){
    let mut heap=Heap::new();
    for deny in [0,1,0] {
        ALLOCATION.store(0,SeqCst);
        DENY_AT.store(deny,SeqCst);
        let requests=heap.counters.payload_requests;
        let copies=heap.counters.initialized_bytes_copied;
        let mut out=[u64::MAX;6];
        let status=unsafe{SYMBOL((&mut heap as *mut Heap).cast(),std::ptr::NonNull::<u64>::dangling().as_ptr(),out.as_mut_ptr())};
        println!("case {} {} {} {} {} {}",deny,status.status,status.origin,ALLOCATION.load(SeqCst),heap.counters.payload_requests-requests,heap.counters.initialized_bytes_copied-copies);
        if status.status==0 {
            assert_ne!(out[0],0);
            assert_ne!(out[5],0);
            assert!(out[1]<=out[2] && out[1]==out[3]*out[4] && out[1]<5000);
            let data=unsafe{std::slice::from_raw_parts(out[0] as *const i64,out[1] as usize)};
            println!("grid {data:?}");
        } else {
            assert_eq!(out,[u64::MAX;6]);
        }
        if deny==1 {assert!(ALLOCATION.load(SeqCst)>=1);}
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes,0);
    }
}
"""
def cases():
    for start,rows,cols,line,col in [(7,11,17,3,5),(1,15,12,0,0),(19,20,11,19,10),(3,9,26,6,1)]:
        name=f'g{start}-{rows}-{cols}'
        text=SAMPLE.replace('index - 7u64',f'index - {start}u64').replace('17u64',f'{cols}u64').replace('row == 3u64',f'row == {line}u64').replace('col == 5u64',f'col == {col}u64').replace('7u64..=193u64',f'{start}u64..={start+rows*cols-1}u64')
        want=[8-2*c if r==line else r+6 if c==col else 7 for r in range(rows) for c in range(cols)]
        yield name,text,want,True
    yield 'uneven',SAMPLE.replace('193u64','192u64'),[8-2*(i%17) if i//17==3 else i//17+6 if i%17==5 else 7 for i in range(186)],False
    yield 'two-widths',SAMPLE.replace('% 17u64','% 11u64'),[8-2*(i%11) if i//17==3 else i//17+6 if i%11==5 else 7 for i in range(187)],False
    yield 'signed-overflow',SAMPLE.replace('8i64 - x * 2i64','9223372036854775807i64 + x'),None,False
    yield 'unsigned-underflow',SAMPLE.replace('col := (index - 7u64)','col := (index - 8u64)'),None,False

def build(driver,folder,text,form,selected,want):
    folder.mkdir(parents=True)
    (folder/'main.mec').write_text(text)
    write(folder/'inputs.json',{})
    cmd='emit-compact' if form=='original' else 'emit-compact-decoded'
    rec=json.loads(run([driver,'main.mec','inputs.json','0',cmd+'=entry.o'],folder,'compile'))
    assert rec['status']=='ok',rec
    meta=read(folder/'entry.metadata.json')
    assert (meta['input_words'],meta['output_words'])==(0,6)
    assert ('compact affine integer fill' in (folder/'compile.stderr').read_text())==selected,folder
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',folder/'compact_runtime')
    mod=folder/'compact_runtime/mod.rs'
    code=mod.read_text()
    at=code.index('        if stride == 0 || alignment == 0',code.index('fn allocate_numeric_scratch<'))
    mod.write_text(code[:at]+INJECT+code[at:])
    (folder/'probe.rs').write_text(RUNNER.replace('SYMBOL',meta['symbol']))
    run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],folder,'link')
    out=run(['./probe'],folder,'execute')
    (folder/'probe.stdout').write_text(out)
    normal=[int(x.split()[2]) for x in out.splitlines() if x.startswith('case 0 ')]
    assert len(normal)==2 and all((s==0)==(want is not None) for s in normal),(folder,normal)
    for line in out.splitlines():
        if line.startswith('grid '):assert json.loads(line[5:])==want,folder
    return out

def compare(item):
    name,text,want,admit,form=item
    folder=root/name/form
    a=build(before,folder/'before',text,form,False,want)
    b=build(after,folder/'after',text,form,admit,want)
    assert a==b,(name,form,a[:120],b[:120])
    print(name,form,admit,flush=True)
    return name+'/'+form,dict(selected=admit,count=3,words=None if want is None else len(want))
if __name__=='__main__':
    before,after,root=(Path(p).resolve() for p in sys.argv[1:])
    with ThreadPoolExecutor(max_workers=3) as workers:
        write(root/'results.json',dict(workers.map(compare,[(n,t,w,s,f) for n,t,w,s in cases() for f in ('original','decoded')])))
