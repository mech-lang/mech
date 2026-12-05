"""Retest the two historical parity crossings with the same loaded machine code."""
from collections import defaultdict
from itertools import permutations
from pathlib import Path
from random import Random
from runpy import run_path
from statistics import median
import hashlib
import json
import os
import subprocess

here=Path(__file__).resolve().parent
suite=here.parent
scratch=suite.parent
REPO=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')


def read(path):
    return json.loads(Path(path).read_bytes())


def sha(path):
    with Path(path).open('rb') as stream:
        return hashlib.file_digest(stream,'sha256').hexdigest()


def write(path,data):
    path.write_text(json.dumps(data,indent=2,allow_nan=False)+'\n')


published=scratch/'inline-projection-output-group-suite/assembled/plan.json'
current=suite/'assembled/plan.json'
a,b=(read(path) for path in (published,current))
proof=read(scratch/'terminal-pair-finalization-capability/published-baseline-relinks.json')
value=run_path(b['sources']['validation']['path'])['validation']
reduce=run_path(b['sources']['runner']['path'])['output']
assert sha(b['sources']['validation']['path'])==b['sources']['validation']['sha256']
assert sha(b['sources']['runner']['path'])==b['sources']['runner']['sha256']
actors={}
for case in ('3mm','doitgen'):
    old,new=(plan['actors']['whole'][case] for plan in (a,b))
    assert old['B']['expected']==new['A']['expected']==new['B']['expected']==new['C']['expected']
    assert old['C']['sha256']==new['C']['sha256'] and new['A']['sha256']==new['B']['sha256']
    relink=proof[case]['original']['whole']
    assert relink['previous']['file']==old['B']['sha256'] and relink['current']['file']==new['B']['sha256']
    assert relink['only_rust_panic_source_locations']
    assert relink['previous']['loaded_sections']['__TEXT/__text']==relink['current']['loaded_sections']['__TEXT/__text']
    actors[case]={'A':old['B'],'B':new['B'],'C':new['C']}
    for actor in actors[case].values():assert sha(actor['argv'][0])==actor['sha256']
rng=Random('terminal-pair-unchanged-complete-crossover')
pairs=list(permutations('ABC'))
schedule=[]
for epoch in range(8):
    first,second=(rng.sample(pairs,len(pairs)) for _ in range(2))
    first_case=rng.choice(tuple(actors))
    names=(first_case,next(name for name in actors if name!=first_case))
    for i in range(6):
        k,j=names if i%2==0 else tuple(reversed(names))
        orders={names[0]:first[i],names[1]:second[i]}
        schedule.extend((k,orders[k]) for k in (k,j))
write(here/'plan.json',{'purpose':'repeat two historical parity programs against freshly timed strict C with the previously published and relinked workers',
                       'official_plan':sha(current),'published_plan':sha(published),'actors':actors,'schedule':schedule})
env={k:v for k,v in os.environ.items() if not k.startswith(('MECH_','DYLD_','LD_'))}
rows=defaultdict(list)
raw=here/'raw';raw.mkdir()
with (here/'observations.jsonl').open('x') as capture:
    for block,(name,order) in enumerate(schedule):
        intervals={}
        for role in order:
            actor=actors[name][role]
            proc=subprocess.run(actor['argv'],cwd=REPO,env=env,capture_output=True,check=True,timeout=120)
            assert not proc.stderr
            trace=raw/f'{block:03}-{name}-{role}.stdout';trace.write_bytes(proc.stdout)
            calls=value(proc.stdout.decode(),actor["expected"]["cells"],True)
            assert all(reduce(call)==actor['expected'] for call in calls.values())
            ratio=calls['actual']['seconds'];intervals[role]=ratio
            print(json.dumps({'block':block,'case':name,'role':role,'seconds':ratio,'actor':actor['sha256'],
                              'receipt':trace.name,'sha256':sha(trace)}),file=capture,flush=True)
        rows[name].append(intervals)


def points(records):
    a,b,c=(median(row[role] for row in records) for role in 'ABC')
    return {'published_ratio':a/c,'relinked_ratio':b/c,'paired_speedup':100*(a/b-1)}


result={}
for name,records in rows.items():
    assert len(records)==48
    point=points(records)
    draws=[points([records[start+rng.randrange(6)] for start in range(0,48,6) for _ in range(6)])
           for _ in range(20000)]
    result[name]={key:{'point':entry,'interval95':[sorted(row[key] for row in draws)[i] for i in (499,19499)]}
                  for key,entry in point.items()}
write(here/'result.json',result)
print(json.dumps(result,indent=2))
