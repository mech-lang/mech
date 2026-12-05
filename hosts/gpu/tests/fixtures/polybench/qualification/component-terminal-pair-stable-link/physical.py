"""Count exact cleanup operations in untimed copies of qualified terminal output workers."""
from runpy import run_path
import shutil
from common import *

contents=run_path(str(SCRATCH/'product-entry-competitors/study.py'))['contents']
output={}
for name in ('bicg','mvt'):
    output[name]={}
    for form in ('original','decoded'):
        pair=[]
        for role in ('baseline','candidate'):
            arm=read(HERE/f'full-{role}'/'arm/arm.json')
            actor=arm['boundary_workers']['cases'][name][form]['whole']
            worker=Path(actor['argv'][0]);assert sha(worker)==actor['sha256']
            receipt=read(valid(actor['receipt']))
            item=arm['inventory']['cases'][name][form]
            obj=valid(item['object'])
            meta=read(valid(item['metadata']))
            code=contents(obj,'_mech_compact_closed_v2',meta['code_bytes'])
            imports=subprocess.check_output(['nm','-u',obj],text=True)
            assert 'mech_compact_allocate_owned_inline_f64_output_pair' in imports,imports
            exports=subprocess.check_output(['nm','-g',obj],text=True)
            assert ('mech_compact_terminal_f64_pair_lifetime_v1' in exports)==(role=='candidate')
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
                "        if f64_output_pair::discard_complete_inline_pair(self) {":3,
            }
            for anchor,index in hooks.items():
                assert text.count(anchor)==1,anchor
                text=text.replace(anchor,anchor+f'\n        CLEANUP_COUNTS[{index}].fetch_add(1,std::sync::atomic::Ordering::Relaxed);')
            text+='''\nstatic CLEANUP_COUNTS: [std::sync::atomic::AtomicU64; 4] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 4];
pub fn cleanup_counts() -> [u64; 4] {
    std::array::from_fn(|i| CLEANUP_COUNTS[i].load(std::sync::atomic::Ordering::Relaxed))
}
'''
            runtime.write_text(text)
            host=folder/'automatic.rs'
            text=host.read_text()
            begin=text.index('fn whole(');end=text.index('#[cfg(direct_output)]\nfn raw',begin)
            whole=text[begin:end]
            whole=whole.replace('    let cleanup_start = timed.then(Instant::now);',
                '    let before_cleanup = compact_runtime::cleanup_counts();\n    let cleanup_start = timed.then(Instant::now);')
            anchor='    let cleanup = seconds(cleanup_start);'
            assert whole.count(anchor)==1
            whole=whole.replace(anchor,anchor+'''\n    let [a,b,c,d] = compact_runtime::cleanup_counts().into_iter().zip(before_cleanup)
        .map(|(later,earlier)| later-earlier).collect::<Vec<_>>().try_into().unwrap();
    println!("cleanup {} {} {} {}", a,b,c,d);
''')
            host.write_text(text[:begin]+whole+text[end:])
            cmd=receipt['link'];assert cmd[-2:]==['-o','worker']
            subprocess.run([cmd[0],'--cfg','allocation_probe',*cmd[1:-1],'proof'],cwd=folder,check=True)
            trace=subprocess.check_output([folder/'proof','whole','check'],cwd=folder,text=True)
            (folder/'proof.stdout').write_text(trace)
            parts={key:[list(map(int,line.split()[1:])) for line in trace.splitlines() if line.startswith(key+' ')]
                   for key in ('cleanup','allocator','logical')}
            expected=([2,2,1,0] if role=='baseline' else [0,0,1,1])
            assert parts['cleanup']==[expected]*2,(role,name,parts)
            assert parts['allocator']==[[0,0]]*2,(role,name,parts)
            assert parts['logical']==[[2,640,0,0,640]]*2,(role,name,parts)
            assert '\nsample ' not in trace
            words=[line.split()[1] for line in trace.splitlines() if line.startswith('word ')]
            for start in (0,80):
                assert hashlib.sha256(bytes.fromhex(''.join(words[start:start+80]))).hexdigest()==actor['actual']['liveout_sha256']
            pair.append({'object_sha256':sha(obj),'entry_code_sha256':hashlib.sha256(code).hexdigest(),
                         'worker':sha(worker),'probe':sha(folder/'proof'),'trace':sha(folder/'proof.stdout'),**parts})
        assert pair[0]['entry_code_sha256']==pair[1]['entry_code_sha256'],(name,form,pair)
        output[name][form]={'previous':pair[0],'candidate':pair[1]}
        print(name,form,'verified one combined retirement and byte-identical Object instructions',flush=True)
write(HERE/'physical-work.json',output)
