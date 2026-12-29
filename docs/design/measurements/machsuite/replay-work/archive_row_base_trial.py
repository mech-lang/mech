"""Keep the primary comparison, all diagnostic placements and the measured source change."""
import sys,json,tarfile,subprocess
from pathlib import Path
from statistics import geometric_mean, median
from recover_workers import read,digest
from report_matched_iteration import NAMES,speedup,pair
s=sys.argv[1]
a=Path(s+'-matched')
data=read(a/'results.json')
why=sys.argv[2]
assert not Path(s+'-holdout-qualified').exists()
receipt=dict(baseline=data['baseline'],candidate=data['candidate'],optimization_result_sha256=digest(a/'results.json'),selected=False,reason=why)
pick=Path(s+'-trial.json')
if not pick.exists():pick.write_text(json.dumps(receipt,indent=2)+'\n')
assert receipt==read(pick)
verify=Path(s+'-verify.py').read_text().replace("'-selection.json'","'-trial.json'").replace("('matched',30),('holdout-matched',9)","('matched',30)")
exec(verify,{'__name__':'__main__'})
rows=['# MachSuite optimization experiment '+data['candidate'][:10],'',why,'',f"Compared {data['baseline'][:10]} and {data['candidate'][:10]} against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.",'']
def name(k):
 n,t=k.split('/')
 return NAMES[n]+', '+t
for lane,title in [('whole','Complete call'),('entry','Compiled entry')]:
 cells=data[lane]['cases']
 info=[geometric_mean(d[v]['ratio'] for d in cells.values()) for v in ['baseline','candidate','speedup']]
 rows+=['## '+title,'',f"Optimization geometric mean {info[0]:.3f}× → {info[1]:.3f}× ({speedup(info[2])}). A check requires an upper bound below 1×.",'', '| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |','| --- | ---: | ---: | ---: | ---: |']
 for k,d in sorted(cells.items(),key=lambda x:-x[1]['candidate']['ratio']):
    l,h=d['speedup']['ci95']
    c0,c1=d['candidate']['ci95']
    rows.append(f"| {name(k)} | {pair(d)} | {speedup(d['speedup']['ratio'])} | {speedup(l)} to {speedup(h)} | {c0:.3f}× to {c1:.3f}× |")
 rows+=['']
diagnostics=sorted(p for p in Path('.').glob(s+'-placement-*') if p.is_dir())
if diagnostics:
 rows+=['## Code placement sensitivity','','The comparisons below relink the exact same measured objects at two fixed entry offsets. They do not replace the primary result.','', '| Case | Boundary | Offset | Mech/C | Speedup | Speedup 95% interval |','| --- | --- | --- | ---: | ---: | ---: |']
 for path in diagnostics:
    q=read(path/'results.json')
    plan=read(path/'plan.json')
    assert q['observations_sha256']==digest(path/'observations.jsonl') and q['plan_sha256']==digest(path/'plan.json')
    assert plan['diagnostic_of_sha256']==digest(a/'results.json')
    obs=[json.loads(line) for line in (path/'observations.jsonl').read_text().splitlines()]
    assert len(obs)==192
    for k,actors in plan['actors'].items():
        lane,offset=k.split('/')
        assert actors['A']['entry_address']==actors['B']['entry_address']
        for item in actors.values():assert digest(Path(item['path'])/item['binary'])==item['binary_sha256']
        matched=[row['time_ns'] for row in obs if row['boundary']==lane and row['placement']==int(offset,16)]
        assert len(matched)==48
        x=q[lane]['placement'][offset]
        assert x['speedup']['ratio']==median(t['A'] for t in matched)/median(t['B'] for t in matched)
        l,h=x['speedup']['ci95']
        title='Complete' if lane=='whole' else 'Entry'
        rows.append(f"| {name(plan['case'])} | {title} | {offset} | {pair(x)} | {speedup(x['speedup']['ratio'])} | {speedup(l)} to {speedup(h)} |")
report=Path('..')/(s+'-trial.md')
report.write_text('\n'.join(rows)+'\n')
pack=Path(s+'-bundle.py').read_text().split('intervals=report.with_name')[0]
pack=pack.replace("'-timings.md'","'-trial.md'").replace("('matched','holdout-matched')","('matched',)").replace("['qualified','holdout-qualified']","['qualified']").replace(",'"+s+"-summary.json'","").replace(s+'-selection.json',s+'-trial.json')
exec(pack,globals())
records['archive_row_base_trial.py']=Path('archive_row_base_trial.py')
records[s+'-commit.patch']=Path(s+'-commit.patch')
for p in diagnostics:
 for f in p.rglob('*'):
    if f.is_file() and (f.name in ['entry.o','link.json','placement.s','order.txt','plan.json','results.json','observations.jsonl']): records[str(f)]=f
with tarfile.open(output,'w:gz',compresslevel=1) as tar:
 for k,p in sorted(records.items()):
    assert not k.startswith('/') and '..' not in Path(k).parts
    tar.add(p,arcname=k,recursive=False)
with tarfile.open(output) as tar:
 assert len(tar.getmembers())==len(records)
 for member in tar.getmembers(): assert tar.extractfile(member).read()==records[member.name].read_bytes()
print(s,len(records),'verified files',digest(output))
