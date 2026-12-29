"""Match both versions of each owner handoff to the exact linked leaf."""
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
prev,stem=sys.argv[1:]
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
def branch_work(folder):
    sites=read(folder/'source-cfg.json')['sites']
    src=sites[38]
    assert 'yes: 33,' in src['terminator'] and src['block']=='block47'
    assert 'U64Le' in src['action'] or 'U64Gt' in src['action']
    clif=(folder/'after-cleanup.clif').read_text()
    edge=re.search(r'(?m)^block47[^:]*:\n(?:    .*\n)*?    brif .*?, (block\d+)',clif)[1]
    text=clif[clif.index('\n'+edge+':'):] if '\n'+edge+':' in clif else clif[clif.index('\n'+edge+'('):]
    cut=re.search(r'(?m)^\s+jump block42\b',text)
    assert cut
    success=text[:cut.end()]
    return count(success)
for case,info in out.items():
    diff=info['difference'][0]
    assert diff[0]==diff[1] and diff[0]>0
    if case.split('/')[0] not in ('md','md-grid'): continue
    rows=len(read(Path('cases',case,'typed-inputs.json'))['xs']['values'])
    particle=case.startswith('md/')
    q=Path(stem+'-proof',case)
    before,after=[branch_work(q/role) for role in ('A','B')]
    assert before==[3,3] and after==[0,0]
    # The former visits the transition once per atom. Grid emits that
    # arm only on completion. Count the actual source arm, not code bytes.
    visits=rows if particle else 1
    info['particle_edge']=dict(before=before,after=after,visits=visits,removed_pairs=visits*3)
    print(case,'selected edge',before,after,'pairs eliminated',visits*3)
write(Path(stem+'-proof/results.json'),out)
