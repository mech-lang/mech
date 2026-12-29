"""Count reached complete four-cell span work and verify the executable used."""
from pathlib import Path
from collections import Counter
import json,sys
from recover_workers import read,digest,write
from audit_shared_right_lane_products import machine_words,disassemble
from attribute_window import decode,loops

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
    assert n%8==0 and cycle["maximum_width"]>=2
    assert digest(source/"entry.o")==digest(proof/size/"entry.o")
    code=decode(disassemble(source/"entry.o"))
    [pair_loop]=[r for r in loops(code) if r[2]["csel"]==4 and r[2]["ldr"]+r[2]["ldur"]==4 and r[2]["str"]==2]
    [single_loop]=[r for r in loops(code) if r[2]["csel"]==2 and r[2]["ldr"]==r[2]["ldur"]==r[2]["str"]==r[2]["cbnz"]==1]
    assert sum(pair_loop[2].values())==16 and sum(single_loop[2].values())==9
    shares={}
    for key,r in entry.items():
        if not key.startswith("mech"):continue
        samples=Counter()
        for line in (proof/size/(key+".samples")).read_text().splitlines():
            stage,hits,pc,_,symbol=line.split(' ',4)
            if stage=="1" and int(pc) in code:samples[int(pc)] += int(hits)
        assert sum(samples.values())==r["symbols"]["entry"]
        shares[key]={label:sum(hits for pc,hits in samples.items() if lo<=pc<=hi)/sum(samples.values())
                    for label,(lo,hi,_) in [('paired',pair_loop),('single',single_loop)]}
    # Source widths double over complete runs. At width two both banks
    # are private. The paired loop takes the two endpoint words from
    # each group for every output, even on the last equal-address choice.
    out[case]=dict(n=n,groups=n//4,loaded_scratch_words=2*n,compares=n,projected_compares=n*3//4,
                  worker=digest(source/"entry.o"),shares=shares,allocation=read(source.parent/"qualification.json")["original"]["qualified"]["whole"]["storage"])
    print(case,out[case],flush=True)
write(proof/"four-cell-census.json",out)
