"""Verify the ownership work of the exact benchmark Objects without timing."""
from runpy import run_path
import shutil
from common import *

contents=run_path(str(SCRATCH/'product-entry-competitors/study.py'))['contents']
out={}
name="gramschmidt"
for form in ("original","decoded"):
    pair=[]
    for role in ("baseline","candidate"):
        arm=read(HERE/role/'arm/arm.json')
        actor=arm['boundary_workers']['cases'][name][form]['whole']
        worker=Path(actor['argv'][0]); assert sha(worker)==actor['sha256']
        receipt=read(valid(actor['receipt']))
        item=arm['inventory']['cases'][name][form]
        obj=valid(item['object'])
        meta=read(valid(item['metadata']))
        phase,=meta["numeric_phases"]
        code=contents(obj,'_mech_compact_closed_v2',meta['code_bytes'])
        phase_code=contents(obj,'_'+phase['symbol'],phase['code_bytes'])
        exports=subprocess.check_output(['nm','-g',obj],text=True)
        assert ('mech_compact_terminal_f64_group_lifetime_v1' in exports)==(role=='candidate')
        folder=HERE/'proof'/role/name/form
        shutil.copytree(worker.parent,folder)
        assert sha(folder/'entry.o')==item['object']['sha256']
        shutil.copy2(REPO/'src/core/tests/support/allocation_probe.rs',folder/'allocation_probe.rs')
        runtime=folder/'compact_runtime/mod.rs'
        text=runtime.read_text()
        hooks={
            "pub fn discard_private(&mut self) {":1,
            "pub unsafe extern \"C\" fn mech_compact_release_owner(context: *mut Heap, owner: *mut Owner) -> u64 {":0,
            "    fn discard_invocation(&mut self) {":2,
        }
        for anchor,index in hooks.items():
            assert text.count(anchor)==1,anchor
            text=text.replace(anchor,anchor+f'\n        CLEANUP_COUNTS[{index}].fetch_add(1,std::sync::atomic::Ordering::Relaxed);')
        text+='''
static CLEANUP_COUNTS: [std::sync::atomic::AtomicU64; 4] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 4];
pub fn cleanup_counts() -> [u64; 4] {
    std::array::from_fn(|i| CLEANUP_COUNTS[i].load(std::sync::atomic::Ordering::Relaxed))
}
'''
        runtime.write_text(text)
        group=folder/'compact_runtime/f64_output_group.rs'
        text=group.read_text()
        anchor="    heap.counters.live_payload_bytes = 0;"
        index=text.index(anchor, text.index("fn discard_complete_group(")) + len(anchor)
        group.write_text(text[:index]+"\n    super::CLEANUP_COUNTS[3].fetch_add(1,Ordering::Relaxed);"+text[index:])
        host=folder/'automatic.rs'
        text=host.read_text()
        begin=text.index('fn whole(')
        end=text.index('#[cfg(direct_output)]\nfn raw',begin)
        whole=text[begin:end].replace('    let cleanup_start = timed.then(Instant::now);',
            '    let before_cleanup = compact_runtime::cleanup_counts();\n    let cleanup_start = timed.then(Instant::now);')
        anchor='    let cleanup = seconds(cleanup_start);'
        assert whole.count(anchor)==1
        whole=whole.replace(anchor,anchor+'''
    let [a,b,c,d] = compact_runtime::cleanup_counts().into_iter().zip(before_cleanup)
        .map(|(later,earlier)| later-earlier).collect::<Vec<_>>().try_into().unwrap();
    println!("cleanup {} {} {} {}", a,b,c,d);
''')
        host.write_text(text[:begin]+whole+text[end:])
        cmd=receipt['link']
        assert cmd[-2:]==['-o','worker']
        subprocess.run([cmd[0],'--cfg','allocation_probe',*cmd[1:-1],'proof'],cwd=folder,check=True)
        trace=subprocess.check_output([folder/'proof','whole','check'],cwd=folder,text=True)
        (folder/'proof.stdout').write_text(trace)
        parts={key:[list(map(int,line.split()[1:])) for line in trace.splitlines() if line.startswith(key+' ')]
               for key in ('cleanup','allocator','logical')}
        expected=([3,2,1,0] if role=='baseline' else [0,0,1,1])
        assert parts['cleanup']==[expected]*2,(role,form,parts)
        assert parts['allocator']==[[0,0]]*2,(role,form,parts)
        assert parts['logical']==[[3,16800,0,0,16800]]*2,(role,form,parts)
        assert '\nsample ' not in trace
        words=[line.split()[1] for line in trace.splitlines() if line.startswith('word ')]
        assert len(words) == 4200
        for start in (0,2100):
            assert hashlib.sha256(bytes.fromhex(''.join(words[start:start+2100]))).hexdigest()==actor['actual']['liveout_sha256']
        pair.append({'object_sha256':sha(obj),'entry_code_sha256':hashlib.sha256(code).hexdigest(),
                     'numerical_code_sha256':hashlib.sha256(phase_code).hexdigest(),
                     'worker':sha(worker),'probe':sha(folder/'proof'),'trace':sha(folder/'proof.stdout'),**parts})
    for key in ('entry_code_sha256','numerical_code_sha256'):
        assert pair[0][key]==pair[1][key],(form,key)
    out[form]={'previous':pair[0],'candidate':pair[1]}
    print(form,'verified one complete group retirement and identical Object instructions',flush=True)
write(HERE/'physical-work.json',out)
