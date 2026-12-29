from pathlib import Path
from collections import Counter
from attribute_window import decode,loops
from recover_workers import read,write,digest
from profile_radix_hot_paths import OBJDUMP
import re,subprocess,sys
prev,stem=sys.argv[1:]
status=read(Path(stem+'-probe-objects/results.json'))
assert all(k.startswith('ellpack/')==v['changed'] for k,v in status.items()) and len(status)==30
old=read(Path('gather-flags-profile/results.json'))
c=read(Path('fold-coverage-sparse-summary.json'))
out={}
def inspect(p,area,role):
    meta=read(p/'entry.metadata.json')
    [plan]=meta['ordered_gather_folds']
    symbol=re.findall(r'(?m)^[0-9a-f]+ [tT] _(\.Lfn\d+)$',subprocess.check_output([str(Path(OBJDUMP).with_name('llvm-nm')),'-n',p/'entry.o'],text=True))
    assert len(symbol)==1
    t=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_'+symbol[0],p/'entry.o'],text=True)
    (area/(role+'-object.asm')).write_text(t)
    a=decode(t)
    [(lo,hi,h)]=[(lo,hi,ops) for lo,hi,ops in loops(a) if ops['fmul']+2*ops['fmul.2d']==ops['fadd']==plan['fixed_width'] and not ops['umax.4s']]
    assert not any('[sp' in a[pc][1] for pc in range(lo,hi+4,4))
    assert not h['fmadd'] and not h['fmla'] and not h['fmla.2d']
    record=dict(sha=digest(p/'entry.o'),fold=plan,hot=dict(h),bounds=[lo,hi],leaf_bytes=4*len(a),instructions=sum(h.values()))
    assert record['sha']==meta['object_sha256']
    assert h['b.hs']==3 and h['ccmp']==7
    assert h['fmul.2d']==(0 if role=='A' else plan['fixed_width']//2)
    assert h['ldp']==(5 if role=='A' else 7)
    assert h['ldr']==(20 if role=='A' else 11)
    assert not any(op=='umax.4s' for op,args in a.values())
    return record
for k,v in status.items():
    if not v['changed']:continue
    path=Path(stem+'-proof',k)
    path.mkdir(parents=True,exist_ok=True)
    a=inspect(Path(prev+'-qualified',k,'original'),path,'A')
    b=inspect(Path(stem+'-probe-objects',k),path,'B')
    assert a['fold']==b['fold'] and a['sha']==old[k]['sha256']
    assert b['hot']['ldr']+b['hot']['ldp'] < a['hot']['ldr']+a['hot']['ldp']
    out[k]=dict(before=a,after=b,body_pct=[100*t['body']/t['n'] for t in old[k]['samples'].values()],strict_c=c[k]['clang']['instructions'])
    print(k,a['instructions'],b['instructions'],a['hot']['ldr'],b['hot']['ldr'],b['hot']['ldp'],a['leaf_bytes'],b['leaf_bytes'])
write(Path(stem+'-proof/results.json'),out)
