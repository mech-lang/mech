from pathlib import Path
from statistics import geometric_mean
from audit_shared_right_lane_products import observations,verify_ratios
from report_matched_iteration import NAMES,speedup
from recover_workers import digest,read
import json,sys
lanes=['entry','whole']
def load_rows(stem,hold=False):
    p=Path(stem+('-holdout' if hold else '')+'-matched')
    d=read(p/'results.json');plan=read(p/'plan.json')
    assert d['plan_sha256']==digest(p/'plan.json') and d['observation_sha256']==digest(p/'observations.jsonl')
    raw=observations(p,plan,holdout=hold)
    assert len(raw)==(18 if hold else 60)
    changed=set()
    for (lane,k),data in raw.items():
        verify_ratios(data,d[lane]['cases'][k])
        if not hold:
            x=plan['actors'][lane][k]
            if x['A']['binary_sha256']!=x['B']['binary_sha256']:changed.add(k)
    print(d['baseline'][:10],d['candidate'][:10],len(raw)*48,'triplets',sorted(changed))
    return d
def items(d,keys):
    return {l:{role:geometric_mean(d[l]['cases'][k][role]['ratio']for k in keys) for role in ['baseline','candidate','speedup']} for l in lanes}
def dump(d):
    keys=list(d['entry']['cases'])
    def marks(k,l,role):
        return d[l]['cases'][k][role]['ci95'][1]<1
    def pair(z):
        return f"{z['baseline']:.3f}× → {z['candidate']:.3f}× | {speedup(z['speedup'])}"
    for size in ['all','small','stock','large']:
        kk=[k for k in keys if k.endswith('/'+size) or size=='all']
        print(size, *[pair(v) for v in items(d,kk).values()], 'parity (entry,whole,both)',[[sum(marks(k,l,role)for k in kk) for l in lanes]+[sum(all(marks(k,l,role)for l in lanes)for k in kk)] for role in ['baseline','candidate']])
        if size=='all':continue
        for k in sorted(kk,key=lambda k:-d['entry']['cases'][k]['candidate']['ratio']):
            line=[NAMES[k.split('/')[0]]]
            for l in lanes:
                v=d[l]['cases'][k]
                line+=[f"{v['baseline']['ratio']:.3f}×",f"{v['candidate']['ratio']:.3f}×"+(' ✓' if marks(k,l,'candidate')else ''),speedup(v['speedup']['ratio'])]
            print('| '+' | '.join(line)+' |')
    for l in lanes:
        for k in keys:
            v=d[l]['cases'][k]
            if k.startswith('md-grid') or marks(k,l,'candidate')!=marks(k,l,'baseline'):print(k,l,'new CI',*[round(x,4) for x in v['candidate']['ci95']],'speedup interval',*[speedup(x) for x in v['speedup']['ci95']])
if __name__=='__main__':dump(load_rows('common-index'))
