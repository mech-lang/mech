"""Compare code-verified Stencil 2D profile regions and instruction categories."""
from pathlib import Path
from attribute_window import decode
from recover_workers import read, write
import sys
previous, trial = sys.argv[1:3]
proof=read(Path(trial+"-proof/attribution.json"))
out={}
for case,pair in proof.items():
    out[case]={}
    for sig,stem in [('before',previous),('after',trial)]:
        phase=Path(stem+"-window-profile")
        results=read(phase/'results.json')[case]
        assert results["meta"]["sha"]==pair[sig]["object_sha256"]
        d=decode((phase/case/'Lfn6-profile.asm').read_text())
        begin,end=pair[sig]['main_range']
        low,high=pair[sig]['scan_range']
        entry=[]
        for group,record in results['results'].items():
            if not group.startswith('mech-'):continue
            n={int(pc):count for pc,count in record['leaf_samples'].items()}
            all_known=record['symbols']['window']
            assert sum(n.values())==all_known
            fractions={}
            for name in ('pack','numeric','loads','products','stores'):
                def includes(pc,op):
                    if name=='pack': return low<=pc<=high
                    if not begin<=pc<=end: return False
                    if name=='loads': return op.startswith(('ldp','ldr','ldur','ld1'))
                    if name=='products': return op.startswith(('smull','smlal'))
                    if name=='stores': return op.startswith(('stp','str','stur','st1'))
                    return True
                fractions[name]=sum(count for pc,count in n.items() if includes(pc,d[pc][0]))/all_known
            entry.append(dict(period=int(group.split('-')[-1]),leaf_samples=all_known,
                              leaf_share=all_known/sum(record["symbols"].values()),**fractions))
        out[case][sig]=entry
        print(case,sig,{kind:[round(r[kind]*100,1) for r in entry]
              for kind in ('pack','numeric','loads','products','stores')},flush=True)
write(Path(trial+"-profile-shares.json"), out)
