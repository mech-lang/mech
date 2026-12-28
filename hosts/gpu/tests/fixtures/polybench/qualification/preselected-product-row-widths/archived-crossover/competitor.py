"""Time the archived entry-fast rolling schedule with fresh candidate and C calls."""
from collections import defaultdict
from math import prod
from random import Random
from statistics import median
from types import SimpleNamespace
from runpy import run_path
from common import *

out=HERE/'archived-crossover'


def pin(path):
    return {'path':str(path),'sha256':sha(path)}


def prepare():
    out.mkdir()
    formal=HERE/'studies'/HERE.name/'plan.json'
    prior=SCRATCH/'product-entry-competitors/verified-actors.json'
    plan=read(formal)
    prior_row=read(prior)['cases']['2mm']
    for ref in (prior_row['historical_plan'], prior_row['arithmetic']['old']['object']):
        valid(ref)
    scopes={}
    actors={}
    proto=run_path(str(valid(plan['sources']['statistics'])))
    for lane in ('whole','entry','direct'):
        if lane=='direct':
            runner=run_path(str(valid(plan['sources']['runner'])))
            actors[lane]={'2mm':{'C': plan['actors']['entry']['2mm']['C']}}
            for role, path in (('A',BASE),('B',HERE/'candidate/arm/arm.json')):
                arm=read(path)
                lane_data=runner['bind_mech']('2mm',role,'original',arm['boundary_workers']['cases']['2mm']['original'],
                                              {'arms':{role:arm['inventory']}})['direct']
                actors[lane]['2mm'][role]=lane_data
        else:
            prior_actor=prior_row['subjects']['old'][lane]['actor']
            actors[lane]={'2mm':{**plan['actors'][lane]['2mm'],'A':prior_actor}}
            assert actors[lane]['2mm']['C']==prior_row['strict_C'][lane]
        assert actors[lane]['2mm']['A']['expected']['liveout_sha256']==actors[lane]['2mm']['B']['expected']['liveout_sha256']
        for n in (1, 2):
            label=f'{lane}-{n}'
            study=HERE.name+'/archived-and-direct'
            scopes[label]={'scope':['2mm'],'population':['2mm'],'group':'optimization','lane':lane,
                           'seed':proto['seed'](study,label),'schedule':proto['schedule'](study,label,['2mm'])}
    result={'sources':plan['sources'],'actors':actors,'stages':scopes,'baseline_qualification':pin(prior),
            'ordinary_comparison':pin(formal),'direct_baseline':'current compiler','timed_before_plan':0}
    write(out/'plan.json', result)
    write(out/'freeze.json',{'plan':pin(out/'plan.json'),'runner':pin(Path(__file__))})


def compare(verify):
    check=read(out/'freeze.json')
    valid(check['runner'])
    path=valid(check['plan'])
    plan=read(path)
    valid(plan['baseline_qualification'])
    sources={name:valid(ref) for name,ref in plan['sources'].items()}
    runner=run_path(str(sources['runner']))['measure_stage']
    samples=defaultdict(list)
    for stage, cfg in plan['stages'].items():
        args=SimpleNamespace(out=out,stage=stage,action='verify' if verify else 'run',plan_sha256=check['plan']['sha256'],save_process_output=True)
        runner(args,plan,sources)
        raw=out/stage/'observations.jsonl'
        rows=[{} for _ in range(24)]
        for line in raw.read_text().splitlines():
            event=json.loads(line)
            role=event['actor']
            assert event['binary_sha256']==plan['actors'][cfg['lane']]['2mm'][role]['sha256']
            rows[event['block']][role]=event['seconds']
        assert all(set(row)==set('ABC') for row in rows)
        samples[cfg['lane']].append(rows)
    result={}
    for lane,campaigns in samples.items():
        def medians(rows):
            return {role:median(event[role] for event in rows) for role in 'ABC'}
        point=[medians(rows) for rows in campaigns]
        def pooled(values):
            return prod(values)**(1/len(campaigns))
        a,b=(pooled(row[role]/row['C'] for row in point) for role in 'AB')
        rng=Random(f'width-local-competitor-{lane}')
        draws=[]
        for _ in range(20000):
            pick=[medians([rows[start+rng.randrange(6)] for start in range(0,24,6) for _ in range(6)]) for rows in campaigns]
            draws.append(100*(pooled(row['A']/row['B'] for row in pick)-1))
        draws.sort()
        result[lane]={'previous_ratio':a,'new_ratio':b,'speedup_percent':100*(a/b-1),'interval95_percent':[draws[499],draws[19499]]}
        print(lane,f'{a:.3f} to {b:.3f}',f'{result[lane]["speedup_percent"]:+.2f}%',result[lane]['interval95_percent'],flush=True)
    if verify:
        assert read(out/'pooled.json')==result
    else:
        write(out/'pooled.json',result)


if sys.argv[1]=='prepare':
    prepare()
else:
    compare(sys.argv[1]=='verify')
