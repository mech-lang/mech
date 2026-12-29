"""Trace the reached row branches in each verified object with the input segment lengths."""
from pathlib import Path
from collections import Counter
from attribute_window import decode
from profile_radix_hot_paths import OBJDUMP
from recover_workers import read,write,digest
import sys,subprocess,re
p,s=sys.argv[1:3]
post='--profile' in sys.argv
if post:
    plan=read(Path(s+'-matched/plan.json'))
    diag=read(Path(s+'-profile/results.json'))
prior=read(Path('segmented-gather-profile/results.json'))
status=read(Path(s+'-probe-objects/results.json'))
assert len(status)==30 and all(k.startswith('spmv/')==v['changed'] for k,v in status.items())
def words(text):
    pattern=r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+'
    rows=re.findall(pattern,text)
    cut=max(i for i,(_,op) in enumerate([(i,x[0]) for i,x in decode(text).items()]) if op.startswith('ret'))
    return int(rows[0][0],16),[w for _,w in rows[:cut+1]]
def inspect(folder,area,role,key,counts):
    obj=folder/'entry.o'
    sha=digest(obj)
    meta=read(folder/'entry.metadata.json')
    [proof]=meta['ordered_gather_folds']
    assert proof['fixed_width']==None and proof['rows']==len(counts)
    assert sha==meta['object_sha256']==digest(folder.parent/'decoded/entry.o')
    def dump(exe,name):
        asm=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',exe],text=True)
        (area/(role+'-'+name+'.asm')).write_text(asm)
        return asm
    raw=dump(obj,'object')
    asm=decode(raw)
    _,body=words(raw)
    old=role=='A'
    if old:assert prior[key]['sha256']==sha
    if not old:
        assert asm[0x24][0]=='cmp' and asm[0x28][0]=='ccmp' and asm[0x2c][0]=='b.ls'
        assert asm[0x58][0]=='ldp' and asm[0x64][0]=='ccmp'
        assert asm[0x80][0]=='fmul.2d' and asm[0x84][0]==asm[0x8c][0]=='fadd'
    start=0x3c if old else 0x98
    assert asm[start][0]=='ldr' and asm[start+36][0]=='b.lo'
    assert int(asm[start+36][1].split()[0],16)==start
    def span(x,y):return list(range(x,y+1,4))
    def reach(n):
        assert n>=1
        if old:
            return span(0x20,0x24)+span(0x30,0x38)+span(0x3c,0x60)*n
        if n==1:
            return span(0x20,0x34)+span(0x40,0x4c)+span(0x98,0xbc)
        return span(0x20,0x2c)+span(0x50,0x94)+span(0x98,0xbc)*(n-2)
    def census(lengths):
        reached=[asm[pc] for n in lengths for pc in reach(n)]
        ops=Counter(op for op,args in reached)
        assert ops['fadd']==ops['fmul']+2*ops['fmul.2d']==sum(lengths)
        assert not any('[sp' in arg or op.startswith(('fmla','fmadd')) for op,arg in reached)
        return dict(instructions=sum(ops.values()),branches=sum(n for op,n in ops.items() if op=='b' or op.startswith('b.')),opcodes=dict(ops))
    result=dict(sha=sha,leaf_bytes=len(body)*4,one=census([1]),two=census([2]),overall=census(counts))
    if post:
        result['placement']={}
        for lane in ['whole','entry']:
            actor=plan['actors'][lane][key][role]
            binary=Path(actor['path'])/actor['binary']
            assert digest(binary)==actor['binary_sha256'] and digest(binary.parent/'entry.o')==sha
            addr,live=words(dump(binary,lane))
            assert live==body
            result['placement'][lane]=addr
        root=Path(('segmented-gather' if old else s)+'-profile')/key
        assert words((root/'profile-leaf.asm').read_text())[1]==body
        if not old:
            assert diag[key]['sha256']==sha
            result['pair_samples']=[(d['pair'],d['n']) for d in diag[key]['samples'].values()]
    return result
out={}
for key,v in status.items():
    if not v['changed']:continue
    area=Path(s+'-proof',key)
    area.mkdir(parents=True,exist_ok=True)
    data=read(Path('cases',key,'typed-inputs.json'))
    offsets=data['offsets']['values']
    assert all(x<len(data['vector']['values']) for x in data['columns']['values'])
    assert offsets[0]==0 and offsets[-1]==len(data['columns']['values'])==len(data['weights']['values'])
    counts=[b-a for a,b in zip(offsets,offsets[1:])]
    r=[inspect(Path(x+'-qualified',key,'original'),area,role,key,counts) for x,role in [(p,'A'),(s,'B')]]
    assert [t['two']['instructions'] for t in r]==[25,22]
    assert [t['two']['branches'] for t in r]==[6,3]
    print(key,Counter(counts),[(t['leaf_bytes'],t['overall']['instructions'],t['overall']['branches'],t.get('pair_samples')) for t in r],flush=True)
    if post:print('leaf placements',r[0]['placement']==r[1]['placement'])
    out[key]=dict(histogram=dict(Counter(counts)),before=r[0],after=r[1])
write(Path(s+'-proof/results.json'),out)
