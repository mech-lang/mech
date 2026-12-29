"""Count the reached loop work and verify bytes against qualification and timing."""
from pathlib import Path
from collections import Counter
import re
import subprocess
import sys

from recover_workers import read, write, digest
from profile_radix_hot_paths import OBJDUMP
from attribute_window import decode, loops

parent, stem, profile = sys.argv[1:4]
timed = '--timed' in sys.argv
probe = Path(stem+'-probe-objects')
status = read(probe/'results.json')
assert len(status)==30 and all(k.startswith('md/')==v['changed'] for k,v in status.items())
scope=Path(stem+'-proof')
plans=read(Path(stem+'-matched/plan.json'))['actors'] if timed else None

def work(text, role):
    asm=decode(text)
    candidates=[(a,b,hist) for a,b,hist in loops(asm) if hist['fdiv.2d']==2 and hist['fmul.2d']==22]
    if role=='A':
        [choice]=[t for t in candidates if t[2]['dup.2d']==3 and sum(t[2].values())<100]
    else:
        choice=min((c for c in candidates if c[2]['uzp1.2d']==0 and c[2]['fadd']==0),key=lambda c:c[1]-c[0])
    lo,hi,all_ops=choice
    outer=min((c for c in candidates if c[0]<lo and hi<c[1]),key=lambda c:c[1]-c[0])
    words=re.findall(r'(?m)^[ \t]*[a-f0-9]+:[ \t]+([a-f0-9]{8})[ \t]+',text)
    assert len(words)==len(asm)
    cold=[]
    for pc in range(lo,hi,4):
        if asm[pc][0]=='b.lo':
            dest=int(re.search(r'\+0x([a-f0-9]+)>',asm[pc][1])[1],16)
            if pc<dest<=hi:
                assert asm[dest-4][0]=='b'
                assert int(re.search(r'\+0x([a-f0-9]+)>',asm[dest-4][1])[1],16)>hi
                cold+=list(range(pc+4,dest,4))
    live=[pc for pc in range(lo,hi+4,4) if pc not in cold]
    assert len(cold)==6 and live
    ops=Counter(asm[pc][0] for pc in live)
    stores=Counter(asm[pc][1][0] for pc in range(hi+4,outer[1],4)
                   if asm[pc][0]=='str' and '[sp' not in asm[pc][1])
    count=3 if role=='A' else 6
    assert sum(stores[reg]*n for reg,n in [('q',2),('d',1)])==count, (role,stores)
    return dict(bounds=[lo,hi],live=live,cold=cold,outer=[outer[0],outer[1]],ops=ops,
                instructions=len(live),stack=sum('[sp' in asm[i][1] for i in live),stores=stores,
                inner_bytes=words[lo//4:hi//4+1],outer_bytes=words[outer[0]//4:outer[1]//4+1])

def compare(folder, case, role, source):
    obj=folder/'entry.o'
    meta=read(folder/'entry.metadata.json')
    k=case.split('/')[1]
    output=scope/k
    output.mkdir(parents=True,exist_ok=True)
    def dump(binary,label):
        string=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_mech_compact_closed_v2',binary],text=True)
        (output/(role+'-'+label+'.asm')).write_text(string)
        return string
    info=work(dump(obj,'object'),role)
    assert digest(obj)==meta['object_sha256']
    if role=='B':
        assert digest(obj)==status[case]['sha256']
    if timed:
        for lane in ('whole','entry'):
            record=plans[lane][case][role]
            binary=Path(record['path'])/record['binary']
            assert digest(binary)==record['binary_sha256']
            linked=work(dump(binary,lane),role)
            assert digest(binary.parent/'entry.o')==meta['object_sha256']
            assert linked['inner_bytes']==info['inner_bytes']
            assert linked['outer_bytes']==info['outer_bytes']
    if source and (source/'results.json').exists():
        assert read(source/'results.json')[k]['object_sha256']==meta['object_sha256']
        body=work((source/k/'mech-entry.asm').read_text(),role)
        assert body['inner_bytes']==info['inner_bytes'] and body['outer_bytes']==info['outer_bytes']
        prof={}
        valid=set(info['live'])
        for period in (173,277):
            counts=Counter()
            for line in (source/k/f'samples-{period}.txt').read_text().splitlines():
                if line.startswith('1 '):
                    _,n,pc,_,_=line.split(' ',4)
                    counts[int(pc)]+=int(n)
            hot=sum(counts[pc] for pc in valid)
            assert hot>0
            prof[period]=dict(total=sum(counts.values()),inner=hot)
        info['samples']=prof
    info.update(object_sha256=meta['object_sha256'],code_bytes=meta['code_bytes'],stack_bytes=meta['stack_bytes'])
    return info

records={}
for size in ('small','stock','large'):
    case='md/'+size
    a=compare(Path(parent+'-qualified',case,'original'),case,'A',Path(profile))
    b=compare(probe/case,case,'B',Path(stem+'-knn-profile'))
    c_text=(Path(profile,size,'frozen-c.asm')).read_text()
    c=min((r for r in loops(decode(c_text)) if r[2]['fdiv']==1),key=lambda r:r[1]-r[0])
    assert sum(c[2].values())==28
    assert (a['instructions'],b['instructions'],a['stack'],b['stack'])==(86,76,3,3)
    assert a['ops']['uzp1.2d']==a['ops']['uzp2.2d']==2
    assert b['ops']['uzp1.2d']==b['ops']['uzp2.2d']==0
    assert a['ops']['fadd']==4 and b['ops']['fadd']==0
    assert a['ops']['fadd']+a['ops']['fadd.2d']*2==b['ops']['fadd.2d']*2==20
    for op in ('fmul.2d','fdiv.2d','fsub.2d','zip1.2d','ldp','ccmp'):
        assert a['ops'][op]==b['ops'][op],(case,op)
    assert not any('fmadd' in op or 'fmla' in op or 'fmsub' in op or 'fmls' in op for op in b['ops'])
    if timed:
        assert all(plans[l][case]['A']['entry_address']==plans[l][case]['B']['entry_address'] for l in ('entry','whole'))
    records[size]=dict(before=a,after=b,c_per_neighbor=dict(c[2]))
    print(size,a['instructions'],b['instructions'],a['stores'],b['stores'],a['samples'],b.get('samples'))
write(scope/'results.json',records)
