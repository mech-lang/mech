"""Rebuild both sets of point estimates from all scheduled blocks and audit binary identities."""
from collections import defaultdict
from pathlib import Path
import json, statistics
from report_matched_iteration import verified
from time_recovered_matrix import PAIRS,KEYS
from recover_workers import read,digest

stem='fold-branches'
for suffix,n in [('matched',30),('holdout-matched',9)]:
    path=Path(stem+'-'+suffix)
    opt = n==30
    result=verified(path,Path(stem+'-selection.json'),not opt)
    plan=read(path/'plan.json')
    blocks=plan['schedule']
    expected=[(i,*item) for i,block in enumerate(blocks) for item in block]
    observations=[json.loads(s) for s in (path/'observations.jsonl').read_text().splitlines()]
    assert len(expected)==len(observations)==48*n*2
    by_case=defaultdict(list)
    for (block,lane,key,order),row in zip(expected,observations,strict=True):
        assert (row['block'],row.get('lane',row.get('boundary')),row['case'],row['order'])==(block,lane,key,order)
        sample=row.get('time_ns',row.get('duration_ns'))
        assert set(sample)==set('ABC') and list(sample)==list(order)
        by_case[lane,key].append(sample)
    assert len(by_case)==2*n
    for (lane,key),rows in by_case.items():
        from collections import Counter
        assert len(rows)==48
        order_counts = Counter(''.join(row) for row in rows)
        assert len(order_counts)==6 and set(order_counts.values())=={8}

        values={role:statistics.median(r[role] for r in rows) for role in 'ABC'}
        for ratio,(a,b) in zip(KEYS,PAIRS,strict=True):
            assert values[a]/values[b]==result[lane]['cases'][key][ratio]['ratio']
        actors=plan['actors'][lane][key] if opt else plan['actors'][key][lane]
        for actor in actors.values():
            assert digest(Path(actor['path'])/actor['binary'])==actor['binary_sha256']
        changed=actors['A']['binary_sha256']!=actors['B']['binary_sha256']
        assert changed==(opt and key.startswith('md-grid/'))
        if changed:
            assert actors['A']['entry_address']==actors['B']['entry_address']
            census=read(Path(stem+'-census/results.json'))[key.split('/')[-1]]
            for role,label in [('A','before'),('B','after')]:
                assert digest(Path(actors[role]['path'])/'entry.o')==census[label]['sha256']
    print(suffix, len(observations), 'matched triplets in scheduled order;',len(by_case),'verified pairs and all point estimates')
