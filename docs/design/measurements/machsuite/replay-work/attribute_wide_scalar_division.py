"""Check the reached quotient loop and every timed helper link."""
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import read, write, digest

parent, stem = sys.argv[1:3]
timed = '--timed' in sys.argv
profiled = '--profile' in sys.argv
changes = read(Path(stem+'-probe-objects/results.json'))
cases = {'backprop/'+size for size in ('small','stock','large')}
assert len(changes)==30 and {k for k,v in changes.items() if v['changed']}==cases
symbol='_mech_compact_divide_by_scalar'


def capture(path,saved):
    text = subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols='+symbol,path],text=True)
    saved.write_text(text)
    raw=re.findall(r'(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+',text)
    return int(raw[0][0],16),[w for _,w in raw],decode(text)


def group(code,pairs):
    [(lo,hi,ops)] = [(a,b,c) for a,b,c in loops(code) if c['fdiv.2d']==pairs]
    assert ops['ldp']==ops['stp']==pairs//2 and ops['add']==3 and ops['cmp']==ops['b.ne']==1
    assert sum(ops.values())==2*pairs+5 and hi-lo==4*(sum(ops.values())-1)
    stack=sum('[sp' in code[i][1] for i in range(lo,hi+4,4))
    assert stack==0 and all(code[i][1].startswith('q') for i in range(lo,hi+4,4)
                            if code[i][0] in ('stp','ldp'))
    assert len({code[i][1].rsplit(', ',1)[1] for i in range(lo,hi+4,4) if code[i][0]=='fdiv.2d'})==1
    return dict(start=lo,backedge=hi,ops=dict(ops),instructions=sum(ops.values()),stack_operands=stack)


def inspect(case,location,role,evidence):
    obj=location/'entry.o'
    meta=read(location/'entry.metadata.json')
    data=read(Path('cases',case,'typed-inputs.json'))
    names=['first-weights','second-weights','output-weights','first-bias','second-bias','output-bias']
    assert len(meta['pointwise_division_reuse'])==len(meta['ordered_square_folds'])==len(names)
    counts=[m*n for name in names for m,n in [data[name]['shape']]]
    assert counts==[832,4096,192,64,64,3]
    base,words,ops=capture(obj,evidence/(role+'-object.asm'))
    assert all(not op.startswith(('frec','fmul','fmla','fmadd')) for op,_ in ops.values())
    short=group(ops,4)
    wide=group(ops,32) if role=='B' else None
    wide_groups=sum(n//64 for n in counts) if wide else 0
    residual=[n % 64 if wide else n for n in counts]
    short_groups=sum(n//8 for n in residual)
    assert wide_groups*32+short_groups*4+sum((n%8)//2 for n in residual)==sum(n//2 for n in counts)
    steps=data['examples']['shape'][0]
    proof=dict(object_sha256=digest(obj), root_bytes=meta['code_bytes'], root_frame=meta['stack_bytes'],
               helper_bytes=len(words)*4, short_group=short,wide_group=wide,steps=steps,
               short_groups=short_groups,wide_groups=wide_groups,
               complete_group_instructions=short_groups*short['instructions'] +
                                           (wide_groups*wide['instructions'] if wide else 0),match={})
    assert proof['object_sha256']==meta['object_sha256']
    if timed:
        _,size=case.split('/')
        primary=read(Path(stem+'-matched/plan.json'))
        control=read(Path(stem+'-placement-'+size,'plan.json'))
        actors=[(lane+'/primary',primary['actors'][lane][case][role]) for lane in ('entry','whole')]
        actors.extend((lane,plan[role]) for lane,plan in control['actors'].items())
        for title,record in actors:
            target=Path(record['path'],record['binary'])
            assert digest(target)==record['binary_sha256'] and digest(target.parent/'entry.o')==proof['object_sha256']
            addr,body,_=capture(target,evidence/(role+'-'+title.replace('/','-')+'.asm'))
            assert words==body[:len(words)]
            proof['match'][title]=dict(leaf=addr,entry=record['entry_address'])
    if profiled:
        target=Path(stem+'-profile',case.split('/')[1],role)
        addr,body,_=capture(target/'mech-entry',evidence/(role+'-profile.asm'))
        assert words==body[:len(words)]
        assert addr==proof['match']['entry/primary']['leaf']
        profile=read(Path(stem+'-profile/results.json'))
        proof['samples']={}
        from check_sparse_placement import entry_address
        relative=addr-entry_address(target/'mech-entry')
        for period in (173,277):
            hit=Counter()
            for line in (target/f'samples-{period}.txt').read_text().splitlines():
                fields=line.split()
                if fields and fields[0]=='1':
                    hit[int(fields[2])]+=int(fields[1])
            total=sum(v for pc,v in hit.items() if relative<=pc<relative+len(words)*4)
            active=wide or short
            live=sum(hit[relative+pc] for pc in range(active['start'],active['backedge']+4,4))
            assert live>0 and total>0
            proof['samples'][period]=dict(division=total, reached_group=live, all_sampled=sum(hit.values()))
    return proof


results={}
for case in sorted(cases):
    target=Path(stem+'-proof',case)
    target.mkdir(parents=True,exist_ok=True)
    a=inspect(case,Path(parent+'-qualified',case,'original'),'A',target)
    b=inspect(case,Path(stem+'-probe-objects',case),'B',target)
    assert (a['root_bytes'],a['root_frame'])==(b['root_bytes'],b['root_frame'])
    assert a['match']==b['match']
    assert a['complete_group_instructions']>b['complete_group_instructions']
    results[case]=dict(before=a,after=b)
    print(case,'complete group loop instructions',a['complete_group_instructions'],b['complete_group_instructions'],
          'backedges',a['short_groups'],b['wide_groups'],'helper bytes',a['helper_bytes'],b['helper_bytes'],flush=True)
write(Path(stem+'-proof/results.json'),results)
