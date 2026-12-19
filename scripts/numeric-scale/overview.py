"""Suite means, fixed-suite uncertainty and attribution for each frozen comparison."""
from pathlib import Path
from statistics import median, geometric_mean
import argparse, gzip, json, random
from paired import campaign,check,LANES

TITLES={'cli-mini':'Public MINI','cli-small':'Public SMALL','worker-mini':'Worker MINI',
        'worker-small':'Worker SMALL','medium':'MEDIUM sample','large':'LARGE sample',
        'livermore':'Livermore ports','product-width':'Product widths'}
BOUNDARIES={'entry':'Entry','whole':'Complete'}
COUNTS=dict(zip(TITLES,[30,30,30,30,6,2,6,2],strict=True))


def read(path):
    return json.loads(gzip.decompress(path.read_bytes()))


def interval(values):
    values.sort()
    return values[124],values[4875]


def means(records,stats):
    # Use the identical draw of whole matched blocks for every case in a cohort.
    rng=random.Random(campaign['SEED']+1)
    draws=[rng.choices(range(24),k=24) for i in range(5000)]
    results={}
    for lane in LANES:
        by_arm={k:[] for k in ('before','after')}
        for name,lanes in records.items():
            obs=lanes[lane]['observations']
            ref=lanes[lane]['refs']
            check(len(obs)==24,name)
            def ratio(ii):
                times={k:median(t for i in ii for t in obs[i][k]) for k in obs[0]}
                return [times[ref[k]]/times['C'] for k in by_arm]
            check(ratio(range(24))==[stats['cases'][name][lane][k][0] for k in by_arm],name)
            samples=list(zip(*(ratio(ii) for ii in draws)))
            for arm,values in zip(by_arm,samples,strict=True):
                by_arm[arm].append(values)
        before,after=([geometric_mean(block) for block in zip(*group,strict=True)] for group in by_arm.values())
        gain=[100*(a/b-1) for a,b in zip(before,after,strict=True)]
        results[lane]=[interval(series) for series in [before,after,gain]]
    return results


def report(folder,public=False):
    rows=['# Frozen results by cohort','',
        'A lower Mech/Clang ratio is faster. These are the first frozen CLI comparisons. See [the public follow-up](PUBLIC-SUMMARY.md) for the corrected host. The worker, larger-size sample and application rows use separate matched campaigns. '
        'The final two rows isolate two- versus four-output schedules with the earlier narrow control.','',
        'Each mean weights programs equally. The intervals resample the same matched blocks for the whole cohort, keeping the program list fixed. They describe repeat measurements on this host. '
        'The final two columns count revised programs with an upper 95% limit below 1×, first individually and then with a joint band covering both boundaries of that cohort.','',
        '| Cohort | Boundary | Previous / C [95%] | Revised / C [95%] | Speedup [95%] | Individual | Joint |',
        '|---|---|---:|---:|---:|---:|---:|']
    detail=[]
    titles=TITLES
    if public:
        titles={'packet-mini':'Public MINI','packet-small':'Public SMALL'}
        rows[0]='# Public results after isolating the direct-result ABI'
        rows[2]='Both sizes compare the starting CLI against the packet host follow-up. Lower Mech/Clang runtime is faster. See the [original campaign](SUMMARY.md) for the previous host, unchanged numerical workers and external tests.'
    for name,heading in titles.items():
        d=read(folder/(name+'.json.gz'))
        cases=d['observations'][name]
        stats=d['statistics'][name]
        check(len(cases)==(30 if public else COUNTS[name]),name)
        ci=means(cases,stats)
        for lane in LANES:
            t=stats['summary'][lane]
            prev,now=t['before'],t['after']
            cols=[heading,BOUNDARIES[lane]]
            for item,(lo,hi) in zip((prev,now),ci[lane][:2],strict=True):
                cols.append(f"{item['ratio']:.3f}× [{lo:.3f}, {hi:.3f}]")
            gain=100*(prev['ratio']/now['ratio']-1)
            lo,hi=ci[lane][-1]
            cols.extend([f'{gain:+.1f}% [{lo:+.1f}, {hi:+.1f}]',f"{now['wins']}/{now['n']}",f"{t['simultaneous_wins']}/{now['n']}"])
            rows.append('| '+' | '.join(cols)+' |')
            for program,r in sorted(stats['cases'].items(),key=lambda kv:kv[1][lane]['gain_pct'][0]):
                q=r[lane]
                speed,lo,hi=q['gain_pct']
                if hi>=0: continue
                record=cases[program][lane]
                objs=record.get('objects')
                label='unclassified' if not objs else ('unchanged' if objs['before']==objs['after'] else 'changed')
                detail.append(f"| {heading} | {BOUNDARIES[lane]} | {program} | {label} | {q['before'][0]:.3f}× | {q['after'][0]:.3f}× | {speed:+.1f}% [{lo:+.1f}, {hi:+.1f}] |")
    rows+=['','## Regressions with an individual paired interval below zero','',
        'These are marginal comparisons across many programs. The group of regressions has no joint significance test. Every other estimate, including unresolved negative estimates, appears in the [complete results](RESULTS.md). An unchanged numerical object can still have a different executable host.','',
        '| Cohort | Boundary | Program | Numerical object | Previous / C | Revised / C | Speedup [95%] |',
        '|---|---|---|---|---:|---:|---:|',*detail]
    if not detail:
        rows[-2:]=['No marginal paired interval was strictly below zero.']
    text='\n'.join(rows)+'\n'
    return text.replace('(RESULTS.md)','(PUBLIC.md)') if public else text


if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('folder',type=Path)
    ap.add_argument('--out',type=Path,required=True)
    ap.add_argument('--public-followup',action='store_true')
    a=ap.parse_args()
    a.out.write_text(report(a.folder,a.public_followup))
