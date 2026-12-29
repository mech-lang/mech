"""Check the exact four-range worker and count visits to each pair of copy loops."""
from pathlib import Path
from collections import Counter
from attribute_window import decode,loops
from recover_workers import digest,read,write
from audit_shared_right_lane_products import disassemble
import sys
stem=sys.argv[1];proof=Path(stem+'-merge-profile')
verified=read(proof/'timed-word-audit.json')
results=read(proof/'results.json')
out={}
for size,entry in results.items():
    k='merge/'+size
    source=Path(stem+'-qualified',k,'original')
    [cycle]=read(source/'entry.metadata.json')['adjacent_span_cycles']
    n=cycle['last']
    prior=read(Path('four-complete-ranges-proof/emitted.json'))[k]
    assert n==prior['traffic']['n'] and digest(source/'entry.o')==prior['objects']['B']
    code=decode(disassemble(source/'entry.o'))
    found=[(a,b,h) for a,b,h in loops(code) if h['mov']==2 and h['b.lo']==1 and h['b']==1 and h['str']==1 and h['sub']>=1 and h['ldr']+h['ldur']==1]
    assert len(found)==8,found
    found.sort()
    assert [h['ext.16b'] for a,b,h in found]==[0,1]*4
    assert [sum(h.values()) for a,b,h in found]==[10,11]*4
    slots=[dict(ranges=0,turns=0) for i in range(4)]
    for item in prior['traffic']['details']:
        w=item['width'];assert w%2==0
        groups=[item['four']+item['pairs']+item['single'],item['four']+item['pairs'],item['four'],item['four']]
        for slot,groups_here in zip(slots,groups):
            slot['ranges']+=groups_here
            slot['turns']+=groups_here*w//2
    turns=sum(s['turns'] for s in slots); groups=sum(s['ranges'] for s in slots)
    assert turns*4==n*len(prior['traffic']['details'])
    # Each last conditional exit skips two moves and the backedge in each half.
    instructions=turns*21-groups*6
    pcs={i for a,b,_ in found for i in range(a,b+4,4)}
    selection={i for a,b in prior['B']['regions'][:3] for i in range(a,b+4,4)}
    shares={}
    for name,r in entry.items():
        if not name.startswith('mech'):continue
        samples=Counter()
        for line in (proof/size/(name+'.samples')).read_text().splitlines():
            stage,hits,pc,_,symbol=line.split(' ',4)
            if stage=='1' and int(pc) in code:samples[int(pc)] += int(hits)
        total=sum(samples.values())
        assert total==r['symbols']['entry']
        assert not set(verified[size]['mech']['relocation_offsets'])&pcs
        shares[name]=dict(copy=sum(samples[i] for i in pcs)/total,select=sum(samples[i] for i in selection)/total,entry=total)
    out[k]=dict(objects=prior['objects']['B'],n=n,sites=slots,ranges=groups,turns=turns,instructions=instructions,
                body=[[a,b] for a,b,_ in found],shares=shares)
    print(k,'loop instructions',instructions,'cells',turns*4,'shares',shares)
write(proof/'copy-schedule.json',out)
