"""Count reached complete range groups and sampled instructions in the current paired loop."""
from collections import Counter
from pathlib import Path
from recover_workers import digest,read,write
from audit_shared_right_lane_products import disassemble
from attribute_window import decode,loops
import sys
[stem]=sys.argv[1:]
proof=Path(stem+"-merge-profile")
verified=read(proof/"timed-word-audit.json")
results=read(proof/"results.json")
out={}
for size,entry in results.items():
    case="merge/"+size
    source=Path(stem+"-qualified",case,"original")
    metadata=read(source/"entry.metadata.json")
    [cycle]=metadata["adjacent_span_cycles"]
    n=cycle["last"]
    assert n>=32 and n&(n-1)==0 and cycle["maximum_width"]>=n//2
    assert digest(source/"entry.o")==digest(proof/size/"entry.o")
    code=decode(disassemble(source/"entry.o"))
    [pair]=[r for r in loops(code) if r[2]["csel"]==4 and r[2]["ldr"]+r[2]["ldur"]==4 and r[2]["str"]==2]
    [single]=[r for r in loops(code) if r[2]["csel"]==2 and r[2]["ldr"]==r[2]["ldur"]==r[2]["str"]==r[2]["cbnz"]==1]
    assert sum(pair[2].values())==16 and sum(single[2].values())==9
    shares={}
    for key,r in entry.items():
        if not key.startswith("mech"):continue
        samples=Counter()
        for line in (proof/size/(key+".samples")).read_text().splitlines():
            stage,hits,pc,_,symbol=line.split(' ',4)
            if stage=="1" and int(pc) in code:samples[int(pc)] += int(hits)
        assert sum(samples.values())==r["symbols"]["entry"]
        shares[key]={label:sum(hits for pc,hits in samples.items() if lo<=pc<=hi)/sum(samples.values())
                    for label,(lo,hi,_) in [('paired',pair),('single',single)]}
    # The first two widths already select from registers. Every wider
    # full span performs 2w choices. Four disjoint spans share one branch.
    width=4
    ranges=[]
    while width<n:
        groups=n//(2*width)
        assert groups*2*width==n
        ranges.append(dict(width=width,groups=groups,four=groups//4,pairs=groups%4//2,single=groups%2))
        width*=2
    cells=sum(r['four']*8*r['width'] for r in ranges)
    assert cells==n*(len(ranges)-2)
    out[case]=dict(n=n,worker=digest(source/"entry.o"),shares=shares,details=ranges,cells=cells,
                   old_backedges=cells//2,new_backedges=cells//4,
                   words_loaded=2*cells,words_stored=cells)
    print(case,cells,shares,flush=True)
write(proof/"four-range-census.json",out)
