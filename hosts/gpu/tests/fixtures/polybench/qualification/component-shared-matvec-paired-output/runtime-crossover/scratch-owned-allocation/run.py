"""Use the same optimized compiler Objects to compare the old and new compact runtimes."""
import argparse
import runpy
from types import SimpleNamespace
from common import *
from trials import signatures

here = HERE / "host-crossover"
new_path = SCRATCH / "shared-matvec-paired-output/assembled/plan.json"
old_path = SCRATCH / "phase-projection-two-ordered-rows/assembled/plan.json"

def prepare():
    here.mkdir()
    old,new=read(old_path),read(new_path)
    old_arm=read(valid(old['arms']['B']))
    rebound=read(HERE/'baseline-rebound/arm/arm.json')
    bind=runpy.run_path(str(valid(new['sources']['runner'])))['bind_mech']
    old_scores=read(old_path.parent/'optimization-whole/result.json')['programs']
    cases=sorted([name for name, data in old_scores.items() if data['new_ratio']<1.0] + ['bicg','mvt'])
    assert len(cases)==10
    stats=runpy.run_path(str(valid(new['sources']['statistics'])))
    actors = {lane:{} for lane in ('whole','entry')}
    for name in cases:
        both=(signatures(old_arm,name),signatures(rebound,name))
        assert all(both[0][f]['object']==both[1][f]['object'] for f in both[0])
        for lane,dest in actors.items():
            x,y=old['actors'][lane][name],new['actors'][lane][name]
            assert x['C']==y['C']
            assert x['B']['expected']==y['A']['expected']
            current=bind(name, "A", "original", rebound["boundary_workers"]["cases"][name]["original"],
                         {"arms":{"A":rebound["inventory"]}})[lane]
            assert current["expected"]==x["B"]["expected"]
            dest[name]={"A":x["B"],"B":current,"C":y["C"]}
    stages={}
    for rep in ('first','second'):
        for lane in actors:
            stage=rep+'-'+lane
            study='strict-compact-scratch-owned-output-rebind'
            stages[stage]={'scope':cases,'population':cases,'group':'optimization','lane':lane,
                           'seed':stats['seed'](study,stage), 'schedule':stats['schedule'](study,stage,cases)}
    write(here/'plan.json',{'old_suite':str(old_path),'new_suite':str(new_path),
         'benchmark_workers_bound_to_same_compiler_Objects':True,
         'sources':new['sources'],'actors':actors,'stages':stages,'cases':cases,'calls_before_plan':0})
    print(sha(here/'plan.json'))

def score(pin):
    plan=read(here/'plan.json')
    assert sha(here/'plan.json')==pin
    sources={key:valid(ref) for key,ref in plan['sources'].items()}
    runner=runpy.run_path(str(sources['runner']))
    for stage in plan['stages']:
        runner['measure_stage'](SimpleNamespace(out=here,stage=stage,action='run',
                                plan_sha256=pin,save_process_output=True),plan,sources)
    pooled={}
    for lane in ('whole','entry'):
        a,b = [read(here/(r+'-'+lane)/'result.json')['programs'] for r in ('first','second')]
        data={}
        for case in plan['cases']:
            prev=(a[case]['previous_ratio']*b[case]['previous_ratio'])**0.5
            curr=(a[case]['new_ratio']*b[case]['new_ratio'])**0.5
            data[case]={'previous_ratio':prev,'new_ratio':curr,'speedup_percent':100*(prev/curr-1),
              'batch_intervals': [item[case]['speedup_interval95'] for item in (a,b)]}
            print(lane,case,f"{prev:.3f}× to {curr:.3f}×",f"{100*(prev/curr-1):+.2f}%")
        pooled[lane]=data
    write(here/'summary.json',pooled)

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('operation',choices=('declare','run'))
    parser.add_argument('--pin')
    args=parser.parse_args()
    prepare() if args.operation=='declare' else score(args.pin)
