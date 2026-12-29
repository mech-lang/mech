"""Compare the two exact executed window leaves, their Clang controls and diagnostic samples."""
from attribute_window import decode,loops
from recover_workers import read,write,digest
from pathlib import Path
from collections import Counter
import re,subprocess
from profile_radix_hot_paths import OBJDUMP
prev='packed-magnitude'
curr='integer-mla'
plan=read(Path(curr+'-matched/plan.json'))
proof=read(Path(curr+'-census/results.json'))
out={}
for case,traces in proof.items():
    out[case]={}
    cinstructions=None
    for variant,role,label in ((prev,'A','before'),(curr,'B','after')):
        root=Path(variant+'-window-profile')
        diagnostics=read(root/'results.json')[case]
        source=diagnostics['meta']['symbol'][1:]
        profile=decode((root/case/(source+'-profile.asm')).read_text())
        c=(root/case/'frozen-c.asm').read_text()
        cbody=re.findall(r'(?m)^[ \t]*[0-9a-f]+:[ \t]+([0-9a-f]{8})[ \t]+',c)
        assert cbody and (cinstructions is None or cinstructions==cbody)
        cinstructions=cbody
        rows=[r for k,r in diagnostics['results'].items() if 'mech' in k]
        pcs=Counter()
        for r in rows:pcs.update({int(i):n for i,n in r['leaf_samples'].items()})
        portion=traces[label]
        total=sum(sum(r['symbols'].values()) for r in rows)
        start,end=portion['start'],portion['end']
        visits=sum(pcs[i] for i in range(start,end+1,4))
        vector_loops=[(lo,hi,counts) for lo,hi,counts in loops(profile) if counts['mul.4s'] or counts['mla.4s']]
        vector=None
        if vector_loops:
            low,high,counts=vector_loops[0]
            assert (start,end)==(low,high) and counts==portion['ops']
            vector=dict(first=low,last=high,counts=counts,samples=sum(pcs[i] for i in range(low,high+1,4)))
        addresses={}
        for lane in ('entry','whole'):
            actor=plan['actors'][lane][case][role]
            f=Path(actor['path'])/actor['binary']
            assert digest(f)==actor['binary_sha256']
            assert digest(f.parent/'entry.o')==diagnostics['meta']['sha']
            asm=subprocess.check_output([OBJDUMP,'-d','--disassemble-symbols=_.'+source,f],text=True)
            dest=Path(curr+'-census',case,label+'-'+lane+'.asm')
            dest.write_text(asm)
            body=lambda blob:re.findall(r'(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+',blob)
            timed=body(asm)
            diag=body((root/case/(source+'-profile.asm')).read_text())
            last=max(i for i,(op,args) in profile.items() if op.startswith('ret'))//4+1
            assert [j for i,j in timed[:last]]==[j for i,j in diag[:last]]
            addresses[lane]=timed[0][0]
        out[case][label]=dict(arithmetic_loop_samples=visits,leaf_samples=sum(pcs.values()),all_entry_samples=total,
            arithmetic_loop_fraction=visits/sum(pcs.values()),arithmetic=vector,timed_leaf_addresses=addresses,object_sha=diagnostics['meta']['sha'])
    pair=out[case]
    print(case,' '.join(f"{v['arithmetic_loop_fraction']:.1%}" for v in pair.values()),[pair['before']['timed_leaf_addresses'][key]==pair['after']['timed_leaf_addresses'][key] for key in ('entry','whole')])
write(Path(curr+'-window-evidence.json'),out)
