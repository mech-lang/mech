from pathlib import Path
import sys
from statistics import geometric_mean
from recover_workers import read
from report_matched_iteration import pair, speedup

stem=sys.argv[1]
r=read(Path(stem+'-matched/results.json'))
keys=sorted(k for k in r['whole']['cases'] if k.startswith('stencil2d/'))
for lane in ('whole','entry'):
    rows=r[lane]['cases']
    for key in keys:
        row=rows[key]
        est=row['speedup']
        print(lane,key,pair(row),speedup(est['ratio']),*[speedup(x) for x in est['ci95']])
    for role in ('baseline','candidate'):
        print(lane,role,f'{geometric_mean(row[role]["ratio"] for row in rows.values()):.3f}×',
              sum(row[role]["ci95"][1]<1 for row in rows.values()))
for role in ('baseline','candidate'):
    print('both',role,sum(all(r[l]['cases'][k][role]['ci95'][1]<1 for l in ('whole','entry')) for k in r['whole']['cases']))
for folder in sorted(Path.cwd().glob(stem+'-placement-*')):
    file=folder/'results.json'
    if file.is_file():
        data=read(file)
        for lane in ('whole','entry'):
            for addr,row in data[lane]['placement'].items():
                est=row['speedup']
                print(folder.name,lane,addr,pair(row),speedup(est['ratio']),*[speedup(x) for x in est['ci95']])
