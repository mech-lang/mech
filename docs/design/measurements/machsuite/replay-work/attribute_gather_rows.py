from pathlib import Path
from collections import Counter
from attribute_window import decode,loops
from recover_workers import read,write,digest
from profile_radix_hot_paths import OBJDUMP
import re,subprocess,sys
prev,stem=sys.argv[1:]
status=read(Path(stem+'-probe-objects/results.json'))
assert all(k.startswith('ellpack/')==v['changed'] for k,v in status.items()) and len(status)==30
old=read(Path('pack-lanes-profile/results.json'))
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
    [(lo,hi,h)]=[(lo,hi,ops) for lo,hi,ops in loops(a) if ops['fmul']+2*ops['fmul.2d']==ops['fadd']+2*ops['fadd.2d']==plan['fixed_width']*(1 if role=='A' else 2) and not ops['umax.4s']]
    assert not any('[sp' in a[pc][1] for pc in range(lo,hi+4,4))
    assert not h['fmadd'] and not h['fmla'] and not h['fmla.2d']
    record=dict(sha=digest(p/'entry.o'),fold=plan,hot=dict(h),bounds=[lo,hi],leaf_bytes=4*len(a),instructions=sum(h.values()))
    assert record['sha']==meta['object_sha256']
    rows=1 if role=='A' else 2
    assert h['b.hs']==3*rows and h['ccmp']==7*rows
    assert h['fmul.2d']==plan['fixed_width']//2*rows
    assert h['ldp']==7*rows and h['ldr']==11*rows
    assert h['str']==1 and h['zip1.2d']==5*rows
    if rows==2:
        assert h['uzp1.2d']==h['uzp2.2d']==5 and h['fadd.2d']==10 and not h['fadd']
    else:
        assert h['fadd']==10 and not h['fadd.2d']
    allops=Counter(item[0] for item in a.values())
    assert allops['fadd']==(plan['rows']%2 if rows==2 else 1)*plan['fixed_width']
    assert not any(op.startswith(('fmadd','fmla','fmsub','fmls')) for op,_ in a.values())
    record.update(rows_per_body=rows,full_bodies=plan['rows']//rows,tail_rows=plan['rows']%rows,backedge_instructions_per_pair=sum(h.values())*(2//rows),spills=0)
    return record
for k,v in status.items():
    if not k.startswith('ellpack/'):continue
    path=Path(stem+'-proof',k)
    path.mkdir(parents=True,exist_ok=True)
    a=inspect(Path(prev+'-qualified',k,'original'),path,'A')
    b=inspect(Path(stem+'-probe-objects',k),path,'B')
    assert a['fold']==b['fold'] and a['sha']==old[k]['sha256']
    assert b['backedge_instructions_per_pair']<a['backedge_instructions_per_pair']
    out[k]=dict(before=a,after=b,body_pct=[100*t['body']/t['n'] for t in old[k]['samples'].values()],strict_c=c[k]['clang']['instructions'])
    print(k,'pairs',b['full_bodies'],'tail',b['tail_rows'],'pair instructions',a['backedge_instructions_per_pair'],b['backedge_instructions_per_pair'],'leaf bytes',a['leaf_bytes'],b['leaf_bytes'],'old hot %',out[k]['body_pct'])
write(Path(stem+'-proof/results.json'),out)
