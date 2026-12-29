"""Correctness only. Prove whether any measured benchmark changed."""
from pathlib import Path
from recover_workers import read,digest,write
from qualify_selected_holdout import qualify
import sys,json
p,s='scaled-axes','group-guards'
a,b=[(Path(label+'-compiler')/'commit').read_text().strip() for label in [p,s]]
ctx=dict(baseline=a,candidate=b,purpose='correctness-only binary equivalence',new_performance_measurement=False)
def verify(suffix,count):
    roots=[Path(label+'-'+suffix) for label in [p,s]]
    before,after=[read(path/'qualification.json') for path in roots]
    if count==9:
        before,after=[{k:v['candidate'] for k,v in q['cases'].items()} for q in (before,after)]
    assert len(before)==len(after)==count and before.keys()==after.keys()
    rows={}
    for k in before:
        for mode in ('original','decoded'):
            old,new=before[k][mode],after[k][mode]
            src,dst=[x/k/mode/'entry.o' for x in roots]
            assert digest(src)==old['object_sha256']==new['object_sha256']==digest(dst),(k,mode)
            assert src.read_bytes()==dst.read_bytes()
            for lane in ['entry','whole']:
                x,y=[m['qualified'][lane] for m in [old,new]]
                paths=[Path(t['path'])/t['binary'] for t in [x,y]]
                assert x['output_sha256']==y['output_sha256']
                assert digest(paths[0])==x['binary_sha256']==y['binary_sha256']==digest(paths[1]),(k,lane)
                assert paths[0].read_bytes()==paths[1].read_bytes()
                rows[k+'/'+mode+'/'+lane]=[old['object_sha256'],x['binary_sha256'],x['output_sha256']]
    print(suffix,count,'cases',len(rows),'identical workers and verified outputs',flush=True)
    return rows
rows=verify('qualified',30)
record=Path(s+'-optimization-equivalence.json')
sel=Path(s+'-selection.json')
if not record.exists():
    write(record,dict(**ctx,workers=rows))
assert read(record)==dict(**ctx,workers=rows)
if not sel.exists():
    assert not Path(s+'-holdout-qualified').exists()
    write(sel,dict(**ctx,frozen_before_holdout=True,optimization_result_sha256=digest(record),
        reason='Keep the proof restriction. All 30 optimization objects and linked workers reproduced exactly. No performance claim or retiming.'))
if not Path(s+'-holdout-qualified').exists():
    qualify(*(Path(t).resolve() for t in (p+'-holdout-qualified',sel,record,s+'-compiler',s+'-holdout-qualified')))
extra=verify('holdout-qualified',9)
assert len(rows)+len(extra)==156
write(Path(s+'-identity.json'),dict(**ctx,optimization=rows,holdout=extra,measured_revision=a))
