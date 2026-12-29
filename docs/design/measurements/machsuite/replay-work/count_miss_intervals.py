"""Locate clipped endpoints on the actual cache hit or miss edges."""
from pathlib import Path
import re,sys
from collections import Counter
from recover_workers import read,write,digest
from count_schedule_admission import inspect
from attribute_window import decode
from audit_shared_right_lane_products import disassemble
def target(a):
    q=re.search(r'\+0x([0-9a-f]+)>',a)
    return int(q[1],16) if q else None
def trace(code,case):
    origin,_=inspect(code,case)['origin_loop']
    # Cache miss stores the invalid (-1) sentinel. The preceding key-hit
    # branch skips the rebuild. The only six clipped selections materialize
    # the unsigned max and min of each pair of grid endpoints.
    stores=[k for k,(op,args) in code.items() if k>origin and op in ('str','stur') and '[sp' in args and
            code[k-4][0]=='mov' and '#-0x1 ' in code[k-4][1] and code[k-4][1].split(',')[0]==args.split(',')[0]]
    miss=min(stores)-4
    hits=[i for i in range(origin,miss,4) if code[i][0]=='cbz' and target(code[i][1])==miss]
    assert len(hits)==1,(case,hex(miss),hits)
    [test]=hits
    assert code[miss-4][0]=='b'
    ready=target(code[miss-4][1]); assert ready>miss
    picks={k:args.split(', ')[-1] for k,(op,args) in code.items() if origin<=k<ready and op=='csel'}
    assert Counter(picks.values())=={'lo':3,'hi':3},(case,picks)
    before=all(k<test for k in picks); on_miss=all(miss<k<ready for k in picks)
    assert before!=on_miss
    data=read(Path('cases',case,'typed-inputs.json'))
    counts=data['counts']['values']
    assert 0<min(counts)<=max(counts)<=len(data['xs']['values'])//len(counts)
    rows=len(counts); queries=sum(counts)
    return dict(miss=miss,ready=ready,hit_test=test,picks=list(picks),on_miss=on_miss,starts=queries,builds=rows,evaluations=rows if on_miss else queries)
if __name__=='__main__':
    s=sys.argv[1]
    out={}
    for n in ('small','stock','large'):
        k='md-grid/'+n
        f=Path(s+'-qualified',k,'original/entry.o')
        facts=trace(decode(disassemble(f)),k)
        assert not facts['on_miss']
        facts['object']=digest(f)
        facts['fixture']=digest(Path('cases',k,'typed-inputs.json'))
        out[k]=facts
        print(k,facts['starts'],facts['builds'],6*(facts['starts']-facts['builds']))
    write(Path(s+'-interval-costs.json'),out)
