from pathlib import Path
from collections import Counter
from attribute_window import decode,loops
from recover_workers import read,write,digest
from profile_radix_hot_paths import OBJDUMP
import re,subprocess,sys
prev,stem=sys.argv[1:]
status=read(Path(stem+'-probe-objects/results.json'))
assert all(k.startswith('ellpack/')==v['changed'] for k,v in status.items()) and len(status)==30
old=read(Path('segmented-gather-profile/results.json'))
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
    [(lo,hi,h)]=[(lo,hi,ops) for lo,hi,ops in loops(a) if ops['fmul']==ops['fadd']==plan['fixed_width'] and not ops['umax.4s']]
    assert not any('[sp' in a[pc][1] for pc in range(lo,hi+4,4))
    assert not h['fmadd'] and not h['fmla'] and not h['fmla.2d']
    record=dict(sha=digest(p/'entry.o'),fold=plan,hot=dict(h),bounds=[lo,hi],leaf_bytes=4*len(a),instructions=sum(h.values()))
    assert record['sha']==meta['object_sha256']
    if role=='A':
        assert h['b.hs']==plan['fixed_width']
    else:
        assert not h['b.hs']
        [(l,r,scan)]=[(l,r,ops) for l,r,ops in loops(a) if ops['umax.4s']==8 and not ops['fadd']]
        assert scan['ldp']==4
        n=plan['term_capacity']
        record.update(scan=dict(scan),scan_bounds=[l,r],groups=n//16,tail=n%16,rechecked=(16-n%16)%16,checks_removed=plan['fixed_width']*plan['rows'])
    return record
for k,v in status.items():
    if not v['changed']:continue
    path=Path(stem+'-proof',k)
    path.mkdir(parents=True,exist_ok=True)
    a=inspect(Path(prev+'-qualified',k,'original'),path,'A')
    b=inspect(Path(stem+'-probe-objects',k),path,'B')
    assert a['fold']==b['fold'] and a['sha']==old[k]['sha256']
    assert a['instructions']>b['instructions']
    out[k]=dict(before=a,after=b,body_pct=[100*t['body']/t['n'] for t in old[k]['samples'].values()],strict_c=c[k]['clang']['instructions'])
    print(k,a['instructions'],b['instructions'],b['groups'],b['rechecked'],b['scan'],a['leaf_bytes'],b['leaf_bytes'])
write(Path(stem+'-proof/results.json'),out)
