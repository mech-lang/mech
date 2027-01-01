"""Measure diagnostic setup, native-call, and cleanup boundaries on exact Objects."""
from pathlib import Path
from statistics import median
import hashlib
import json
import random
import shutil
import subprocess
import sys

from common import HERE, GROUPS, read, write
here=HERE/"complete-call-slices"/sys.argv[1]
here.mkdir(parents=True,exist_ok=False)

def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream,'sha256').hexdigest()

def compile_actor(label, manifest):
    worker=Path(manifest['argv'][0])
    assert digest(worker)==manifest['sha256']
    original=worker.parent
    out=here/label
    out.mkdir(exist_ok=False)
    for file in ('main.rs','packets.rs','entry.o','automatic.rs'):
        shutil.copyfile(original/file,out/file)
    shutil.copytree(original/'compact_runtime',out/'compact_runtime')
    code=(out/'automatic.rs').read_text()
    anchor='    let status = allocations.track(|| unsafe {\n        mech_compact_closed_v2('
    assert code.count(anchor)==1
    code=code.replace(anchor,'    let native_start = timed.then(Instant::now);\n'+anchor)
    anchor='    let compute = seconds(start);\n    inspect_status(label, status);'
    assert code.count(anchor)==1
    code=code.replace(anchor,'''    let native = seconds(native_start);
    let compute = seconds(start);
    inspect_status(label, status);''')
    anchor='        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());'
    assert code.count(anchor)==1
    code=code.replace(anchor,'''        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());
        println!("phases {} {} {}", compute.saturating_sub(native).as_nanos(),
            native.as_nanos(), cleanup.as_nanos());''')
    (out/'automatic.rs').write_text(code)
    subprocess.run(['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort',
                    '--cfg','automatic_storage','-C','link-arg=entry.o','main.rs','-o','worker'],
                   cwd=out,check=True,stdout=subprocess.DEVNULL)
    return {'path':out/'worker','diagnostic_sha256':digest(out/'worker'),
            'published_sha256':manifest['sha256'],'Object_sha256':digest(out/'entry.o')}

group=sys.argv[1]
name=GROUPS[group][0]
plan=read(HERE/"studies"/group/"plan.json")
actors={label:compile_actor(label,plan["actors"]["whole"][name][label]) for label in "AB"}
write(here/"actors.json",json.loads(json.dumps(actors,default=str)))
jsonl=here/'observations.jsonl'
canonical=None
rows=[]
rng=random.Random('row-tiles-complete-diagnostic/'+name)
order=['AB','BA']*24
rng.shuffle(order)
with jsonl.open('x') as stream:
    for i,ordering in enumerate(order):
        cell={}
        for label in ordering:
            worker=actors[label]['path']
            assert digest(worker)==actors[label]['diagnostic_sha256']
            output=subprocess.check_output([worker,'whole'], text=True)
            lines=output.splitlines()
            assert 'call actual 0 0' in lines
            sample=next(row for row in lines if row.startswith('phases '))
            result=[row for row in lines if not row.startswith(('phases ','sample '))]
            if canonical is None: canonical=result
            assert canonical==result
            phases=list(map(int,sample.split()[1:]))
            phases.append(sum(phases))
            cell[label]=phases
        rows.append(cell)
        print(json.dumps({'block':i,'order':ordering,'phases_ns':cell}),file=stream,flush=True)
def summarize(cells):
    return {side:[median(row[side][i] for row in cells) for i in range(4)] for side in 'AB'}
point=summarize(rows)
draws=[]
for _ in range(12000):
    picked=[rng.choice(rows) for _ in rows]
    res=summarize(picked)
    draws.append([100*(a/b-1) for a,b in zip(res['A'],res['B'])])
summary={}
for i,name in enumerate(('binding','native','cleanup','complete')):
    scores=sorted(sample[i] for sample in draws)
    summary[name]={'A_over_B':point['A'][i]/point['B'][i],
                   'paired_interval95_percent':[scores[299],scores[11699]]}
(here/'summary.json').write_text(json.dumps({'diagnostic_complete_call_slices':summary,
  'actors':actors,'raw_sha256':digest(jsonl)},default=str,indent=2)+'\n')
print(GROUPS[group][0],json.dumps(summary),flush=True)
