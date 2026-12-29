"""Audit the checked guard, proven cursor advance, and both linked workers."""
from pathlib import Path
from attribute_window import decode
from profile_radix_hot_paths import OBJDUMP
import subprocess,re
def root(path):
 return subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',path],text=True)
def work(t):
 a=decode(t); out={'add':[],'sub':[]}
 for at,(op,args) in a.items():
    if op not in out or not re.search(r'#0x1\b',args):continue
    lhs=a.get(at-4);rhs=a.get(at+4)
    if not (lhs and rhs and lhs[0]=='ldr' and rhs[0]=='str'):continue
    if lhs[1].split(', ')[-1]==rhs[1].split(', ')[-1] and re.search(r', \[x\d+\]$',lhs[1]):out[op].append(at)
 return out

from recover_workers import digest,read,write
import os,sys
prev,stem=sys.argv[1:3]
checks=read(Path(stem+'-probe-objects/results.json'))
timed=Path(stem+'-matched/plan.json')
audit=read(timed)['actors'] if timed.is_file() else None
def words(t):
 return re.findall(r'(?m)^\s*[0-9a-f]+:\s+([0-9a-f]{8})\s+',t)
def count(t):
 hits=re.findall(r'(?m)^    (v\d+) = load.i64 (v\d+)[^\n]*\n    (v\d+) = iadd_imm \1, (-?1)\n    store \3, \2\b',t)
 return [sum(x[3]==str(i) for x in hits) for i in [1,-1]]
def proof(case,actor):
 parent=actor=='A'
 qualified=Path(prev+'-qualified' if parent else stem+'-probe-objects',case)
 if parent:qualified=qualified/'original'
 ref=qualified/'entry.o'
 dest=Path(stem+'-proof',case,actor)
 if not (dest/'entry.o').exists():
    dest.mkdir(parents=True,exist_ok=True)
    driver=Path(prev+'-compiler' if parent else stem+'-probe-compiler','candidate-driver').resolve()
    args=[driver,Path('cases',case,'main.mec').resolve(),Path('cases',case,'typed-inputs.json').resolve(),'0','emit-compact=entry.o']
    with (dest/'compile.json').open('w') as fp,(dest/'compile.log').open('w') as log:
        subprocess.run(args,env={**os.environ,'MECH_COMPACT_ROUTE_DUMP':str(dest.resolve())},cwd=dest,stdout=fp,stderr=log,check=True)
 assert digest(ref)==digest(dest/'entry.o')==read(dest/'entry.metadata.json')['object_sha256']
 text=root(ref)
 (dest/'object.asm').write_text(text)
 ins=work(text)
 meta=read(dest/'entry.metadata.json')
 rec=dict(sha=digest(ref),size=meta['code_bytes'],stack=meta['stack_bytes'],counts=[count((dest/f).read_text()) for f in ('before-cleanup.clif','after-cleanup.clif')],sequences=ins)
 if audit:
    for lane in ('entry','whole'):
        r=audit[lane][case][actor]
        exe=Path(r['path'])/r['binary']
        assert digest(exe)==r['binary_sha256'] and digest(ref)==r['object_sha256']
        live=root(exe)
        reloc=subprocess.check_output([OBJDUMP,'-r',ref],text=True)
        (dest/'relocations.log').write_text(reloc)
        rel={int(at,16):ty for at,ty in re.findall(r'(?m)^([0-9a-f]{16}) (ARM64_RELOC_\w+)',reloc.split('RELOCATION RECORDS FOR [__text]:')[1].split('\n\n')[0])}
        start=int(re.search(r'(?m)^([0-9a-f]+) <_mech_compact_closed_v2>:',text)[1],16)
        original=words(text)
        final=words(live)
        assert len(final)>=len(original)==meta['code_bytes']//4,(case,len(final),len(original),meta['code_bytes'])
        changed=[i for i,(x,y) in enumerate(zip(original,final)) if x!=y]
        left,right=decode(text),decode(live)
        for index in changed:
            pc=index*4
            tag=rel.get(start+pc)
            before,after=left[pc],right[pc]
            assert tag is not None,(case,actor,lane,start,pc,tag,before,after)
            if tag.endswith('BRANCH26'):assert before[0]==after[0] and after[0] in ('b','bl')
            elif tag.endswith('PAGE21'):assert before[0]==after[0]=='adrp' and before[1].split(',')[0]==after[1].split(',')[0]
            elif tag.endswith('PAGEOFF12'):assert before[0] in ('ldr','add') and after[0] in ('ldr','add') and before[1].split(',')[0]==after[1].split(',')[0]
            else:raise ValueError((case,tag))
        rec[lane+'_relocated_words']=len(changed)
        (dest/(lane+'-live.asm')).write_text(live)
 return rec
out={}
for k,v in checks.items():
 if not v['changed']:continue
 a,b=[proof(k,actor) for actor in ('A','B')]
 diff=[[x-y for x,y in zip(u,v)] for u,v in zip(a['counts'],b['counts'])]
 print(k,[a['size'],b['size']],[a['stack'],b['stack']],diff,[len(a['sequences'][op])-len(b['sequences'][op]) for op in ['add','sub']],flush=True)
 out[k]=dict(before=a,after=b,difference=diff)
def region(folder):
    sites=read(folder/'source-cfg.json')['sites']
    f=(folder/'after-cleanup.clif').read_text()
    assert sites[42]['uses']==sites[43]['uses']==sites[44]['uses']
    [carrier]=sites[42]['uses']
    for pos in [42,43,44]:
        assert sites[pos]['recipe'].startswith('Project { source: NativeMatchValue('+str(carrier)+'), offset: '+str(1+(pos-42)*6)+',')
        assert sites[pos]['block']=='block'+str(pos+9)
    assert sites[56]['recipe'].startswith('Read NativeMatchValue(0) ') and sites[56]['block']=='block65'
    assert 'yes: 46, no: 39' in sites[57]['terminator']
    assert 'U64Ge' in sites[57]['action'] and sites[57]['block']=='block66'
    def piece(first,last):
        return f[f.index('\nblock'+str(first)+':'):f.index('\nblock'+str(last)+':')]
    retained=piece(51,54)
    check=piece(65,66)
    assert 'icmp ult' in check and 'load.i64' in check and 'jump block66' in check
    assert re.search(r'iconst.i64 56\n    return [^\n]+ = 56',check)
    assert '0x0001_9401' in check
    branches=piece(66,68)
    assert branches.count('jump block48\n')==1 and branches.count('jump block55\n')==1
    yes,no=[re.search(r'brif \w+, (block\d+), (block\d+)',branches)[i] for i in (1,2)]
    def edge(name,target):
        a=branches.index('\n'+name+':')
        b=branches.index('    jump block'+str(target)+'\n',a)
        return count(branches[a:b])
    return dict(before_read=count(retained),unused=edge(yes,55),occupied=edge(no,48),failure_origin=56)
assert set(out)=={'md-grid/'+sz for sz in ['small','stock','large']}
for case,details in out.items():
    d=Path(stem+'-proof',case)
    a,b=[region(d/role) for role in ('A','B')]
    assert a['before_read']==[3,0] and a['unused']==a['occupied']==[0,3]
    assert b['before_read']==b['unused']==b['occupied']==[0,0]
    inputs=read(Path('cases',case,'typed-fixture.json'))['inputs']
    slots=len(inputs['xs']['values'])
    counts=inputs['counts']['values']
    active=sum(counts)
    assert 0<active<slots and len(counts)*max(counts)<=slots
    details['guard']=dict(before=a,after=b,visits=slots,active=active,unused=slots-active,
                          conditional_pairs_eliminated=3*slots)
    print(case,'guard visits',slots,'unused',slots-active,'eliminated retain/release pairs',3*slots)
    assert not read(d/'A'/'entry.metadata.json').get('inactive_suffix_runs')
    [audit_run]=read(d/'B'/'entry.metadata.json')['inactive_suffix_runs']
    width=audit_run['group_width']
    assert audit_run==dict(entry=48,guard=38,tag=1,last=slots,group_width=width)
    assert len(counts)*width==slots and 0<=min(counts)<=max(counts)<=width
    path=[]
    i=0
    while i<slots:
        block,offset=divmod(i,width)
        path.append(i)
        i+=width-offset if offset>=counts[block] else 1
    assert len(path)==active+sum(c<width for c in counts)
    assert [i for i in path if i%width<counts[i//width]]==[i for i in range(slots) if i%width<counts[i//width]]
    f=(d/'B'/'after-cleanup.clif').read_text()
    fragment=f[f.index('\nblock57:'):f.index('\nblock58:')]
    assert 'select' in fragment and ('irsub_imm' in fragment or 'isub' in fragment),fragment
    details['suffix']=dict(**audit_run,visits_before=slots,visits_after=len(path),skipped=slots-len(path),active=active,retained_inactive=len(path)-active)
    print(case,'slots',slots,'->',len(path),'active',active,'skipped',slots-len(path))
    if audit and '--profile' in sys.argv:
        for role,tag in [('A','rotated-offsets'),('B',stem)]:
            prof=Path(tag+'-md-profile',case.split('/')[1])
            assert digest(prof/'entry.o')==digest(d/role/'entry.o')
            rows=[]
            # Keep a census of the full generated function and selected samples;
            # compare the link-invariant instruction words in each active body.
            for period in [173,277]:
                sampled=[(int(line.split()[1]),int(line.split()[2])) for line in (prof/f'samples-{period}.txt').read_text().splitlines() if line.startswith('1 ')]
                body=words((d/role/'object.asm').read_text())
                linked=words((prof/'mech-entry.asm').read_text())
                relocs={int(i,16)//4 for i in re.findall(r'(?m)^([0-9a-f]{16}) ARM64_RELOC_', (d/role/'relocations.log').read_text().split('RELOCATION RECORDS FOR [__text]:')[1].split('\n\n')[0])}
                assert all(lhs==rhs or i in relocs for i,(lhs,rhs) in enumerate(zip(body,linked))) and len(linked)>=len(body)
                total=sum(n for n,pc in sampled)
                live=sum(n for n,pc in sampled if 0<=pc<4*len(body))
                assert live>0
                rows.append([period,live,total])
            details[role+'_samples']=rows
write(Path(stem+'-proof/results.json'),out)
