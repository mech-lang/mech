from pathlib import Path
from attribute_window import decode,loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import read,digest,write
from collections import Counter
import sys,re,subprocess
stem=sys.argv[1]
index=read(Path(stem+'-alignment-profile/results.json'))
plan=read(Path(stem+'-matched/plan.json'))
def body(binary):
    return subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.Lfn6',binary],text=True,stderr=subprocess.PIPE)
def code(txt):
    s=re.findall(r'(?m)^[ \t]*[0-9a-f]+:[ \t]+([0-9a-f]{8})[ \t]+',txt)
    last=max(pc for pc,(op,_) in decode(txt).items() if op.startswith('ret'))//4+1
    return s[:last]
result={}
for size,obs in index.items():
    key='nw/'+size
    folder=Path(stem+'-alignment-profile',size)
    actors=plan['actors']
    raw=body(folder/'entry.o')
    assert code(raw)==code(body(folder/'mech-entry'))
    for lane in ['whole','entry']:
        actor=actors[lane][key]['B']
        exe=Path(actor['path'])/actor['binary']
        assert digest(exe)==actor['binary_sha256']
        assert digest(exe.parent/'entry.o')==digest(folder/'entry.o')
        assert code(raw)==code(body(exe))
    (folder/'Lfn6.asm').write_text(raw)
    asm=decode(raw)
    count=Counter(op for op,args in asm.values())
    runs=[x for name,x in obs.items() if name.startswith('mech-')]
    fractions=[r['symbols'].get('.Lfn6',0)/sum(r['symbols'].values()) for r in runs]
    result[key]=dict(sha=digest(folder/'entry.o'),samples=fractions,instructions=len(asm),ops=count,loops=[(s,e,c) for s,e,c in loops(asm)])
    print(key, [round(x*100,2) for x in fractions],len(asm),'instructions',count['udiv'],'udiv')
write(Path(stem+'-alignment-work.json'),result)
