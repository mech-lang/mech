"""Check whether the anomalous 2mm/GEMM entry timings follow the same executable bytes."""
from itertools import permutations
from random import Random
from statistics import median
import math
import os
import runpy
from common import *

ROOT=HERE/'entry-crossover'
PLAN=ROOT/'plan.json'
NAMES=('2mm','gemm')
CONDITIONS={'forward':'AB','reverse':'BA','old-only':'AA','new-only':'BB'}


def plan():
    study=HERE/'studies/scalar-lane-fmul/plan.json'
    origin=read(study)
    ROOT.mkdir()
    actors={}
    orders=[''.join(order) for order in permutations('ABC')]
    rng=Random('unchanged-2mm-gemm-entry-crossover')
    schedule=[]
    for name in NAMES:
        actors[name]={}
        for label,ids in CONDITIONS.items():
            ordered={}
            for role, identity in zip('AB',ids):
                actor=origin['actors']['entry'][name][identity]
                worker=ROOT / 'workers' / name / label.ljust(8,'_') / role / 'worker'
                worker.parent.mkdir(parents=True)
                assert sha(actor['argv'][0])==actor['sha256']
                subprocess.run(['cp','-c',actor['argv'][0],worker],check=True)
                assert sha(worker)==actor['sha256']
                ordered[role]={**actor,'argv':[str(worker),*actor['argv'][1:]],'identity':identity}
            ordered['C']={**origin['actors']['entry'][name]['C'],'identity':'C'}
            actors[name][label]=ordered
    for epoch in range(4):
        by_group={(name,label):rng.sample(orders,6) for name in NAMES for label in CONDITIONS}
        for i in range(6):
            runs=[{'case':name,'condition':label,'order':seq[i]} for (name,label),seq in by_group.items()]
            rng.shuffle(runs)
            schedule.append(runs)
    write(PLAN,{'plan_sha256':sha(study),'source_sha256':sha(__file__),'sources':origin['sources'],
                'actors':actors,'schedule':schedule,'samples_before_plan':0})
    print(sha(PLAN))


def execute(pin):
    assert sha(PLAN)==pin
    trial=read(PLAN)
    assert sha(__file__)==trial['source_sha256']
    valid_call=runpy.run_path(str(valid(trial['sources']['validation'])))['validation']
    live_out=runpy.run_path(str(valid(trial['sources']['runner'])))['output']
    actors=trial['actors']
    expected={c['name']:c['expected'] for c in read(valid(trial['sources']['cases']))['cases']}
    env={k:v for k,v in os.environ.items() if not k.startswith(('MECH_','DYLD_','LD_'))}
    for row in actors.values():
        for arm in row.values():
            assert all(sha(a['argv'][0])==a['sha256'] for a in arm.values())
    scores={name:{label:{r:[] for r in 'ABC'} for label in CONDITIONS} for name in NAMES}
    with (ROOT/'raw.jsonl').open('x') as log:
        for idx, jobs in enumerate(trial['schedule']):
            for job in jobs:
                case,label=job['case'],job['condition']
                for role in job['order']:
                    actor=actors[case][label][role]
                    call=subprocess.run(actor['argv'],cwd=REPO,env=env,capture_output=True,check=True,timeout=120)
                    assert not call.stderr
                    if role=='C':
                        control=json.loads(call.stdout.splitlines()[-1])
                        values=expected[case]
                        assert len(control['values'])==len(values)
                        assert all(math.isclose(a,b,abs_tol=1e-9,rel_tol=1e-10)
                                   for a,b in zip(control['values'],values))
                        seconds,=control['samples_seconds']
                    else:
                        outputs=valid_call(call.stdout.decode(),actor['expected']['cells'],True)
                        assert all(live_out(row)==actor['expected'] for row in outputs.values())
                        seconds=outputs['actual']['seconds']
                    assert math.isfinite(seconds) and seconds>0
                    scores[case][label][role].append(seconds)
                    row={**job,'role':role,'sample':idx,'binary_sha256':actor['sha256'],'seconds':seconds,
                         'output_sha256':hashlib.sha256(call.stdout).hexdigest()}
                    print(json.dumps(row),file=log)
    result={}
    for name, rows in scores.items():
        result[name]={}
        for label, arms in rows.items():
            values={role:median(samples) for role,samples in arms.items()}
            assert all(len(samples)==24 for samples in arms.values())
            before, after=[values[role]/values['C'] for role in 'AB']
            row={'A_over_C':before,'B_over_C':after,'speedup_percent':100*(before/after-1)}
            result[name][label]=row
            print(name,label,f'{before:.3f}× to {after:.3f}× {row["speedup_percent"]:+.2f}%')
    write(ROOT/'result.json',result)

if len(sys.argv)==1:
    plan()
else:
    execute(sys.argv[1])
