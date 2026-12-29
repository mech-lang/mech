from pathlib import Path
from report_matched_iteration import read, pair, speedup, geomean, LANES
from recover_workers import digest
from statistics import median
from collections import Counter,defaultdict
import json,tarfile
s='local-square-carry'
folder=Path(s+'-matched')
result=read(folder/'results.json')
assert result["plan_sha256"]==digest(folder/'plan.json') and result["observation_sha256"]==digest(folder/'observations.jsonl')
assert not Path(s+'-selection.json').exists()
v=Path(s+'-aligned-placement')
control=read(v/'results.json')
assert control['plan_sha256']==digest(v/'plan.json') and control['observations_sha256']==digest(v/'observations.jsonl')
temp=Path(s+'-selection.json')
p=Path(s+'-verify.py')
namespace={}
part=p.read_text().replace("[('matched',30),('holdout-matched',9)]","[('matched',30)]").replace("result=verified(folder,Path(stem+'-selection.json'),not opt)","result=read(folder/'results.json')")
exec(compile(part,str(p),'exec'),namespace)
plan=read(v/'plan.json')
groups=defaultdict(list)
schedule=[(block,*spec) for block,cases in enumerate(plan['schedule']) for spec in cases]
rows=[json.loads(line) for line in (v/'observations.jsonl').read_text().splitlines()]
assert len(rows)==len(schedule)==192
for (block,key,order),row in zip(schedule,rows,strict=True):
    assert (block,key,order)==(row['block'],row['key'],row['order'])
    assert order==''.join(row['time_ns'])
    groups[key].append(row)
for k,records in groups.items():
    assert set(Counter(row['order'] for row in records).values())=={8}
    a,b,c=(median(row['time_ns'][role] for row in records) for role in 'ABC')
    data=control['cases'][k]
    assert [a/c,b/c,a/b]==[data[key]['ratio'] for key in ['baseline','candidate','speedup']]
lines=[
    '# Backprop register accumulator diagnostic','',
    'The trial keeps the ordered row sum in a register and transfers its bits at row exit. '
    'This removed 2,048 stack accesses and 4,096 steady instructions per example. The qualification and 628 focused tests passed. '
    'The three changed programs matched every output in both forms and storage modes. All other optimization executables were identical.','',
    'The evidence did not support promoting this trial. All apparent gains have intervals including zero. The confirmed losses persisted at a changed link placement with the hot loop itself at the same address. '
    'The profile confirms where the work changed but cannot explain the slowdown from instruction counts alone. The previous pushed compiler remains the comparator. The holdouts were not timed for the trial.','',
    '| Case | Boundary | Previous | Trial | Speedup | Paired 95% interval |','| --- | --- | ---: | ---: | ---: | ---: |']
def line(k,lane,desc):
    a,b=desc['baseline']['ratio'],desc['candidate']['ratio']
    d=desc['speedup']
    g=tuple(map(speedup,d['ci95']))
    return f"| {k} | {lane} | {a:.3f}× | {b:.3f}× | {speedup(d['ratio'])} | {g[0]} to {g[1]} |"
for k in ('small','stock','large'):
    for lane,name in [('whole','Complete call'),('entry','Compiled entry')]:
        lines.append(line(k,name,result[lane]['cases']['backprop/'+k]))
lines+=['','## Code address diagnostic','','Both placements used 48 blocks with all six execution orders. The aligned loop used a private link copy with only the Mach-O section alignment field changed. Every generated instruction and all tested outputs matched.','',
        '| Case | Matching address | Previous | Trial | Speedup | Paired 95% interval |','| --- | --- | ---: | ---: | ---: | ---: |']
for k,d in sorted(control['cases'].items()):
    _,size,lane,match=k.split('/')
    lines.append(line(size+', '+lane,match,d))
file=Path.cwd().parent/(s+'-diagnostic.md')
file.write_text('\n'.join(lines)+'\n')
files=[file,Path('align_hot_loop.py'),Path('attribute_local_square_carry.py'),Path('archive_local_square_carry.py')]
files+=list(Path.cwd().glob(s+'-*.log'))
files.append(Path(s+'.patch'))
files+=[Path(s+'-'+k) for k in ['verify.py','work.json','static-work.json','focused-tests.py']]
for root in (folder,v,Path(s+'-qualified'),Path(s+'-compiler'),Path(s+'-direct'),Path(s+'-replay'),Path(s+'-profile'),Path(s+'-proof')):
    for path in root.rglob('*'):
        if 'compact_runtime' not in path.parts and path.is_file() and (path.name=='commit' or path.suffix in ('.json','.jsonl','.o','.asm','.stdout')):
            files.append(path)
root=Path.cwd()
out=file.with_name(s+'-diagnostic.tar.gz')
records={str(path.relative_to(root) if path.is_absolute() and path.is_relative_to(root) else path.name if path.is_absolute() else path):path for path in files}
with tarfile.open(out,'w:gz',compresslevel=4) as archive:
    for name,path in sorted(records.items()):
        archive.add(path,arcname=name)
with tarfile.open(out) as archive:
    assert len(archive.getmembers())==len(records)
    for record in archive.getmembers():assert archive.extractfile(record).read()==records[record.name].read_bytes()
print(out.name,len(records),digest(out))
