"""Diagnose the integer window workers without touching the benchmark or its timing paths."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
from statistics import median
import json,re,shutil,subprocess,sys
from profile_radix_hot_paths import OBJDUMP,SAMPLER
from profile_backprop_regression import DRIVER
from recover_workers import read,write,run,digest,CLANG,FROZEN
from profile_md_knn import profile_c

stem=sys.argv[1]
out=Path(stem+'-window-profile')
measure=Path(stem+'-matched')
plan=read(measure/'plan.json')
assert digest(measure/'observations.jsonl')==read(measure/'results.json')['observation_sha256']
observations=[json.loads(x) for x in (measure/'observations.jsonl').read_text().splitlines()]
names=['stencil3d']
cases=[k+'/'+s for k in names for s in ('small','stock','large')]
c_driver=r'''
void profile_start(void *, size_t, unsigned);
void profile_stage(int);
void profile_end(void);
int main(int argc, char **argv) {
    if(argc!=5)abort();
    struct bench_args_t data;
    load(4,argv[1],&data);
    struct private_storage *work=make_workspace();
    size_t n=strtoull(argv[2],NULL,10), width=strtoull(argv[3],NULL,10);
    unsigned frequency=strtoul(argv[4],NULL,10);
    profile_start((void *)SYMBOL,width,frequency);
    for(size_t i=0;i<n;i++){
        profile_stage(1);
        INVOKE;
        profile_stage(2);
        if(i==0){
            memcpy(data.sol,work->grid,sizeof data.sol);
            dump_outputs(&data,0);
        }
        profile_stage(0);
    }
    profile_end();
    free(work);
}
'''
def assembly(binary,symbol,save):
    text=subprocess.check_output([OBJDUMP,'-d','--disassemble-zeroes','--disassemble-symbols=_'+symbol,binary],text=True,stderr=subprocess.PIPE)
    save.write_text(text)
    lines=re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+(\S+)[ \t]*(.*)$',text)
    assert len(lines)>8,(symbol,binary)
    start=int(lines[0][0],16)
    return start,{int(p,16)-start:(op,args) for p,bits,op,args in lines},[bits for _,bits,_,_ in lines]

def build(key):
    kernel,size=key.split('/')
    folder=(out/key).resolve()
    folder.mkdir(parents=True,exist_ok=True)
    fixture=Path('cases',key).resolve()
    source=Path(stem+'-qualified',key,'original').resolve()
    receipt=read(source.parent/'qualification.json')['original']
    for name in ('entry.o','packets.rs'):
        shutil.copyfile(source/name,folder/name)
    shutil.copytree(source/'compact_runtime',folder/'compact_runtime',dirs_exist_ok=True)
    assert digest(folder/'entry.o')==receipt['object_sha256']
    shutil.copyfile(SAMPLER,folder/'sampler.c')
    entry=(source/'entry.rs').read_text()
    anchor='#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main() {'
    assert entry.count(anchor)==1
    runner=DRIVER.replace('iterations, width, period','iterations, width, period, back').replace('active_entry as *const c_void','(active_entry as *const u8).wrapping_sub(back).cast()')
    (folder/'entry.rs').write_text(entry.replace(anchor,anchor+'\n    profile_training();\n    return;')+runner)
    symbol,invoke=('stencil','stencil(data.orig,work->grid,data.filter)') if kernel=='stencil2d' else ('stencil3d','stencil3d(data.C,data.orig,work->grid)')
    (folder/'profile-c.c').write_text('#define main frozen_adapter_main\n#include "'+str(fixture/'adapter.c')+'"\n#undef main\n'+c_driver.replace('SYMBOL',symbol).replace('INVOKE',invoke))
    run([CLANG,*FROZEN['clang_flags'],'-O2','-c','sampler.c','-o','sampler.o'],folder,'sampler')
    run([*read(source/'entry-link.json'),'-C','link-arg=sampler.o'],folder,'mech-link')
    remap={'adapter.c':'profile-c.c','stencil.c':str(fixture/'stencil.c'),'local_support.c':str(fixture/'local_support.c'),'c-worker':'c-profile'}
    run([*(remap.get(arg,arg) for arg in read(fixture/'c-worker-command.json')),'sampler.o'],folder,'c-link')
    sym=subprocess.check_output([Path(OBJDUMP).with_name('llvm-nm'),'-n',folder/'entry.o'],text=True)
    leaves=re.findall(r'(?m)^[a-f0-9]+ [tT] _(\.Lfn\d+)$',sym)
    assert leaves
    addrs={}
    regions={}
    for leaf in leaves:
        _,asm,obj=assembly(folder/'entry.o',leaf,folder/(leaf[1:]+'-object.asm'))
        if not any('sqxtn' in op or op.startswith('cmhi.') for op,arg in asm.values()):continue
        linked={}
        for role in ('entry','whole','profile'):
            if role=='profile': binary=folder/'mech-entry'
            else:
                actor=plan['actors'][role][key]['B']
                binary=Path(actor['path'])/actor['binary']
                assert digest(binary)==actor['binary_sha256']
            addr,body,code=assembly(binary,leaf,folder/(leaf[1:]+'-'+role+'.asm'))
            n=next(i+1 for i in reversed(list(asm)) if asm[i][0].startswith('ret'))
            live=(n+3)//4
            assert code[:live]==obj[:live],(key,leaf,role)
            from verify_window_masks import disassemble,literals
            assert literals(disassemble(binary,'_'+leaf))==literals(disassemble(folder/'entry.o','_'+leaf)),(key,leaf,role)
            linked[role]=addr
        addrs[leaf]=linked
        regions[leaf]=(addr,body)
    assert len(regions)==1,(key,list(regions))
    win=next(iter(regions))
    start=regions[win][0]
    root,main,_=assembly(folder/'mech-entry','mech_compact_closed_v2',folder/'root.asm')
    base=min(start,root)
    bound=max(root+max(main)+4,start+max(regions[win][1])+4)
    actor=plan['actors']['entry'][key]['C']
    binary=Path(actor['path'])/actor['binary']
    assert digest(binary)==actor['binary_sha256']
    _,_,a=assembly(binary,symbol,folder/'frozen-c.asm')
    _,c,b=assembly(folder/'c-profile',symbol,folder/'c-profile.asm')
    assert a==b,(key,len(a),len(b))
    return folder,fixture,receipt,c,dict(sha=receipt['object_sha256'],symbol=win,addresses=addrs,root=root-base,leaf=start-base,base=base,width=bound-base),main,regions[win][1]

def sample(item):
    key,(folder,fixture,receipt,c,meta,main,leaf)=item
    rows=[s['time_ns'] for s in observations if s['case']==key and s['lane']=='entry']
    assert len(rows)==48
    results={}
    for role,period in [('B',173),('C',173),('C',277),('B',277)]:
        repeats=max(128,int(0.86e9/median(t[role] for t in rows)))
        if role=='C':
            results['clang-'+str(period)]=profile_c(folder,fixture,c,repeats,period)
            continue
        label='samples-'+str(period)
        text=run(['./mech-entry',str(repeats),str(meta['width']),str(period),str(meta['root'])],folder,label)
        (folder/(label+'.txt')).write_text(text)
        words=[r.split()[1] for r in text.splitlines() if r.startswith('word ')]
        assert sha256(bytes.fromhex(''.join(words))).hexdigest()==receipt['qualified']['entry']['output_sha256']
        symbols,pcs=Counter(),Counter()
        for line in text.splitlines():
            if not line.split(' ',1)[0].isdigit(): continue
            phase,count,pc,_,symbol=line.split(' ',4)
            if phase!='1':continue
            address=int(pc)
            if address-meta['leaf'] in leaf:
                pcs[address-meta['leaf']]+=int(count)
                symbol='window'
            elif address-meta['root'] in main: symbol='root'
            symbols[symbol]+=int(count)
        assert pcs,(key,symbols)
        results['mech-'+str(period)]=dict(repeats=repeats,symbols=symbols,leaf_samples=pcs)
    print(key,meta['symbol'],[round(r['symbols']['window']/sum(r['symbols'].values()),3) for k,r in results.items() if 'mech' in k],flush=True)
    return dict(meta=meta,results=results)

if __name__=='__main__':
    with ThreadPoolExecutor(max_workers=3) as pool:
        jobs=dict(zip(cases,pool.map(build,cases)))
    results={key:sample((key,job)) for key,job in jobs.items()}
    write(out/'results.json',results)
