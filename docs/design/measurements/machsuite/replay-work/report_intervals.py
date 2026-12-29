"""Report Mech/C and matched speedup uncertainty from the complete frozen schedules."""
from pathlib import Path
from statistics import geometric_mean
from report_matched_iteration import NAMES, speedup, verified
import sys
s=sys.argv[1]
selection=Path(s+'-selection.json')
datasets=[verified(Path(s+'-'+suffix),selection,frozen) for suffix,frozen in [('matched',False),('holdout-matched',True)]]
lines=['# MachSuite matched confidence intervals','',f"Previous compiler `{datasets[0]['baseline'][:10]}` and new compiler `{datasets[0]['candidate'][:10]}` against strict Clang 23.1.4 C on Apple M3.",'',
'Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.','',
'| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |',
'| --- | ---: | ---: | ---: | ---: | ---: | ---: |']
for group,where in [('Small',0),('Stock',0),('Large',0),('Optimization',0),('Holdout',1),('All 39',2)]:
    line=[group]
    for lane in ['whole','entry']:
        rows=[v for i,d in enumerate(datasets) if where==2 or i==where for k,v in d[lane]['cases'].items()
            if group not in ['Small','Stock','Large'] or k.endswith('/'+group.lower())]
        a,b,c=[geometric_mean(v[role]['ratio'] for v in rows) for role in ('baseline','candidate','speedup')]
        line.extend([f'{a:.3f}× → {b:.3f}×',speedup(c),f"{sum(1 for v in rows if v['candidate']['ci95'][1]<1)}/{len(rows)}"])
    lines.append('| '+' | '.join(line)+' |')
lines+=['','Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.']
for dataset,group in zip(datasets,['Optimization','Frozen holdout']):
    for lane,desc in [('whole','complete call'),('entry','compiled entry')]:
        lines+=['',f'## {group}, {desc}','','| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |',
                                    '| --- | ---: | ---: | ---: | ---: | ---: |']
        for name,v in sorted(dataset[lane]['cases'].items(),key=lambda a:-a[1]['candidate']['ratio']):
            kernel,*size=name.split('/')
            title=', '.join([NAMES[kernel],*size])
            lo,hi=v['candidate']['ci95']
            ok=' ✓' if hi<1 else ''
            low,high=map(speedup,v['speedup']['ci95'])
            lines.append(f"| {title} | {v['baseline']['ratio']:.3f}× | {v['candidate']['ratio']:.3f}×{ok} | {lo:.3f}× to {hi:.3f}× | {speedup(v['speedup']['ratio'])} | {low} to {high} |")
assert sum(row.startswith('| ') for row in lines)==94
(Path.cwd().parent/(s+'-intervals.md')).write_text('\n'.join(lines)+'\n')
print('\n'.join(lines[5:14]))
