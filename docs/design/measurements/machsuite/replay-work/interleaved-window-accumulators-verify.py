"""Check matched entry placement, scheduled block order and all raw estimates."""
from pathlib import Path
from collections import Counter,defaultdict
from statistics import median
from recover_workers import read,digest
from time_recovered_matrix import KEYS,PAIRS
from report_matched_iteration import verified
import json

stem="interleaved-window-accumulators"
baseline="paired-neighbor-origins"
selected=Path(stem+'-selection.json')
campaigns=[('matched',30)]
if (Path(stem+'-holdout-matched')/'results.json').is_file():
    assert selected.is_file()
    campaigns.append(('holdout-matched',9))
for suffix,n in campaigns:
    folder=Path(stem+'-'+suffix)
    opt=n==30
    result=verified(folder,selected,not opt) if selected.is_file() else read(folder/'results.json')
    assert result['plan_sha256']==digest(folder/'plan.json')
    assert result['observation_sha256']==digest(folder/'observations.jsonl')
    plan=read(folder/'plan.json')
    schedule=[(block,*order) for block,items in enumerate(plan['schedule']) for order in items]
    blocks=[json.loads(s) for s in (folder/'observations.jsonl').read_text().splitlines()]
    assert len(schedule)==len(blocks)==48*2*n
    cases=defaultdict(list)
    for (i,lane,key,order),sample in zip(schedule,blocks,strict=True):
        assert (i,lane,key,order)==(sample['block'],sample.get('boundary',sample.get('lane')),sample['case'],sample['order'])
        row=sample.get('time_ns',sample.get('duration_ns'))
        assert set(row)==set('ABC') and list(row)==list(order)
        cases[lane,key].append(row)
    assert len(cases)==2*n
    relinked=[]
    for (lane,key),rows in cases.items():
        assert len(rows)==48
        counts=Counter(''.join(row) for row in rows)
        assert len(counts)==6 and set(counts.values())=={8}
        times={role:median(row[role] for row in rows) for role in 'ABC'}
        for field,(a,b) in zip(KEYS, PAIRS,strict=True):
            assert times[a]/times[b]==result[lane]['cases'][key][field]['ratio']
        actors=plan['actors'][lane][key] if opt else plan['actors'][key][lane]
        for actor in actors.values():
            assert digest(Path(actor['path'])/actor['binary'])==actor['binary_sha256']
        changed=actors['A']['binary_sha256']!=actors['B']['binary_sha256']
        if opt:
            assert changed==read(Path(stem+'-probe-objects/results.json'))[key]['changed']
        if changed:
            relinked.append([lane,key])
            assert actors['A']['entry_address']==actors['B']['entry_address']
            for role,compiler in [('A',baseline),('B',stem)]:
                proof=read(Path(compiler+('-qualified' if opt else '-holdout-qualified'))/'qualification.json')
                pair=proof[key] if opt else proof['cases'][key]['candidate']
                assert digest(Path(actors[role]['path'])/'entry.o')==pair['original']['object_sha256']==pair['decoded']['object_sha256']
    assert sorted(relinked)==sorted(plan['matched_entry_placements'])
    print(suffix,len(blocks),'verified triplets',len(cases),'pairs',len(relinked),'relinked',sorted(set(k for _,k in relinked)))
