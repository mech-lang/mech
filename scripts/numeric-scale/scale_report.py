"""Archive the append-only launch journal and replay the frozen scale evaluation."""
import argparse
from collections import defaultdict
import gzip
import json
import math
from pathlib import Path
from statistics import geometric_mean, median

from paired import archive, campaign
from scale_run import (ACTORS, BLOCKS, CACHE, DATASETS, HERE, LANES, REVISION, SEED,
                       TIMEOUT, check, mini, read, schedule, sha)


def snapshot(directory):
    # A reader may arrive between a write and its trailing newline.
    text = (directory/'events.jsonl').read_bytes().split(b'\n')[:-1]
    data = dict(plan=read(directory/'plan.json'), events=[json.loads(line) for line in text])
    if (directory/'scope.json').exists():
        data['scope'] = read(directory/'scope.json')
    if (directory/'screen.json').exists():
        data['screen'] = read(directory/'screen.json')
    return data


def replay(data):
    """Reject missing, repeated or substituted samples, allowing a prefix in progress."""
    plan = data['plan']
    check((plan['revision'],plan['seed'],plan['blocks'],plan['draws'],plan['timeout'],plan['cache']) ==
          (REVISION, SEED, BLOCKS, 5000, TIMEOUT, CACHE), 'protocol changed')
    check(len(plan['scripts'])==4 and all(sha(HERE/k)==v for k,v in plan['scripts'].items()),
          'different runner')
    check([(r['size'],r['name']) for r in plan['build']['cases']] ==
          [(s,n) for s in DATASETS for n in mini], 'incomplete build manifest')
    failures = {}
    for r in plan['build']['cases']:
        if 'failure' in r:
            for lane in LANES:
                failures[r['size'],r['name'],lane] = r['failure']
    samples = defaultdict(list)
    verified = {}
    pending = None
    queue = iter(schedule(plan))
    screen = data.get('screen')
    if screen:
        check(screen['controller']==sha(HERE/'scale_screen.py') and screen['lane']=='entry' and
              screen['timeout'] is None and 0<=screen['prior_events']<=len(data['events']),
              'invalid entry survey')
    for index,event in enumerate(data['events']):
        if screen and index==screen['prior_events']:
            from scale_screen import jobs
            check(pending is None, 'unfinished pair at survey boundary')
            if screen['deferred']:
                prior = data['events'][index-1]
                check(prior['status']=='interrupted' and prior['id'].split('/')[2:4]==screen['deferred'],
                      'different deferred program')
            completed = set(samples) | set(failures)
            queue = iter(job for job in jobs(plan,screen)
                         if (job[2]['size'],job[2]['name'],job[3]) not in completed)
        if event['status']=='start':
            check(pending is None, 'overlapping observations')
            while True:
                block, rotation, r, lane, order = next(queue)
                size, name = r['size'], r['name']
                key = size, name, lane
                if key not in failures:
                    break
            pending = f'{block}/{rotation}/{size}/{name}/{lane}'
            check(event['id']==pending, ('launch order',event['id'],pending))
            continue
        check(event['id']==pending, ('missing start', event['id']))
        pending = None
        if event['status']=='interrupted':
            import itertools
            queue = itertools.chain([(block,rotation,r,lane,order)], queue)
            continue
        check((event['block'],event['rotation'],event['size'],event['name'],event['lane'],event['order']) ==
              (block,rotation,size,name,lane,order), 'unbalanced observation')
        if event['status']=='failed':
            failures[key] = event['error']
            continue
        check(event['status']=='ok' and set(event['seconds'])==set(ACTORS)==set(event['outputs']),
              'incomplete pair')
        check(all(0 < x < math.inf for x in event['seconds'].values()), 'invalid duration')
        identity = event['input'], event['outputs'], event['validation']
        check(verified.setdefault((size,name),identity)==identity, 'changed verification')
        check(event['validation']['cells']==r['cells']==sum(math.prod(x) for x in r['shapes']),
              'wrong live-out size')
        samples[key].append(event)
    return samples, failures, verified


def point(rows):
    return median(e['seconds']['Mech'] for e in rows) / median(e['seconds']['C'] for e in rows)


def summary(data):
    samples, failures, verified = replay(data)
    builds = {(r['size'],r['name']):r for r in data['plan']['build']['cases']}
    result = {}
    for size in DATASETS:
        lanes = {(n,l):samples[size,n,l] for n in mini for l in LANES}
        complete = all(len(v)==2*BLOCKS or (size,n,l) in failures for (n,l),v in lanes.items())
        cases = {}
        for (n,l), rows in lanes.items():
            if (size,n,l) in failures:
                cases.setdefault(n,{})[l] = dict(error=failures[size,n,l])
            elif rows:
                cases.setdefault(n,{})[l] = dict(ratio=point(rows), pairs=len(rows))
        tally = {}
        for l in LANES:
            ratios = [v[l]['ratio'] for v in cases.values() if 'ratio' in v.get(l,{})]
            if ratios:
                tally[l] = dict(ratio=geometric_mean(ratios), n=len(ratios), below=sum(x<1 for x in ratios))
        # The matched-block implementation needs complete rows at both boundaries.
        joint = {}
        if complete:
            for n in mini:
                if any((size,n,l) in failures for l in LANES):
                    continue
                joint[n] = {}
                for l in LANES:
                    rows = lanes[n,l]
                    rec = builds[size,n]
                    blocks = [rows[i:i+2] for i in range(0,2*BLOCKS,2)]
                    joint[n][l] = dict(hashes={'C':rec[l],'Mech':rec['app']}, refs={'after':'Mech'},
                        observations=[{a:[x['seconds'][a] for x in b] for a in ACTORS} for b in blocks],
                        orders=[[x['order'] for x in b] for b in blocks])
        stats = campaign['analyze']({size:joint})[size] if joint else None
        if stats:
            for n, rec in stats['cases'].items():
                for l in LANES:
                    check(rec[l]['after'][0]==cases[n][l]['ratio'], 'statistic mismatch')
        result[size] = dict(complete=complete,cases=cases,tally=tally,statistics=stats,
                            verified=sum((size,n) in verified for n in mini))
    return result


def interval(bounds):
    return f'[{bounds[0]:.3f}, {bounds[1]:.3f}]' if bounds else 'unavailable'


def failure_label(error):
    if error.strip()=='exit -15':
        return 'Stopped'
    return 'Timed out' if 'timed out' in error else 'Failed'


def render_coverage(data):
    if 'scope' in data:
        check(data['scope']==dict(mode='coverage', pairs_per_boundary=1, follow_up_blocks=0,
                                  controller=sha(HERE/'scale_once.py')), 'different coverage controller')
    check(all(e['id'].startswith('0/0/') for e in data['events']), 'repeated measurement')
    summary_by_size = summary(data)
    lines = ['# PolyBench scale survey', '',
        f"Frozen Mech [`{REVISION[:10]}`](https://github.com/mech-lang/mech/commit/{REVISION}) "
        f"against {data['plan']['build']['clang']} on Apple M3. "
        'Each ratio is one timed public Mech call divided by one timed C call after warm-up. '
        'Below 1× means Mech was faster on that pair. Use the results to prioritize profiling. '
        'No repeated trials or confidence estimates are included.', '',
        'Each mean weights measured programs equally. Coverage excludes failed or pending calls. '
        'Compare sizes on the same programs when coverage differs. '
        'See the [measurement plan](PROTOCOL.md) and [reproduction instructions](README.md).', '',
        '| Size | Entry / C | Below 1× | Complete / C | Below 1× |',
        '|---|---:|---:|---:|---:|']
    if 'screen' in data:
        lines[3:3] = ['', 'The remaining cases use compiled entry only, with no time limit. '
                       'Prior complete-call samples are retained separately. A dash means the second '
                       'boundary is deferred until optimization. EXTRALARGE complete-call coverage '
                       'is partial and covers fewer programs than the entry mean.']
    detail = []
    for size, cohort in summary_by_size.items():
        parts = [size.upper()]
        for l in LANES:
            t = cohort['tally'].get(l)
            parts.extend([f"{t['ratio']:.3f}×", f"{t['below']}/{t['n']}"] if t else ['Pending','—'])
        lines.append('| '+' | '.join(parts)+' |')
        if not cohort['cases']:
            continue
        detail += ['', f"## {size.upper()}", '',
            '| Benchmark | Compiled entry / C | Complete call / C |','|---|---:|---:|']
        def display(v):
            if 'error' in v:
                return failure_label(v['error'])
            return f"{v['ratio']:.3f}×" if v else ('—' if 'screen' in data else 'Pending')
        for name, row in sorted(cohort['cases'].items(),
                    key=lambda x:-x[1].get('entry',{}).get('ratio',0)):
            detail.append('| '+' | '.join([name]+[display(row.get(l,{})) for l in LANES])+' |')
        for name, row in cohort['cases'].items():
            for l, value in row.items():
                if 'error' in value:
                    message = ' '.join(value['error'].splitlines())
                    if failure_label(message)=='Stopped':
                        message = 'The process received SIGTERM. The incomplete pair contributes no ratio.'
                    detail += ['',f"**{name} {l}** "+message]
    return '\n'.join(lines+detail)+'\n'


def render(data):
    if 'scope' in data or 'screen' in data:
        return render_coverage(data)
    result = summary(data)
    plan = data['plan']
    lines = ['# PolyBench public compiler measurements across larger inputs', '',
        f"Frozen Mech [`{REVISION[:10]}`](https://github.com/mech-lang/mech/commit/{REVISION}) "
        f"versus {plan['build']['clang']} on {plan['machine']} macOS {plan['system']}. "
        'Each value is Mech runtime divided by strict C runtime. Lower is faster. '
        'Means weight each measured program equally. See the [protocol](PROTOCOL.md) '
        'and [reproduction instructions](README.md).', '',
        'Incomplete rows are **provisional**. Counts below 1× describe point estimates only. '
        'A 95% win requires an upper confidence limit strictly below 1×. The simultaneous '
        'assessment includes both boundaries of the same dataset. A failed lane has no ratio.', '',
        '| Size | Boundary | Coverage | Mech / C | Below 1× | 95% wins | Simultaneous wins |',
        '|---|---|---:|---:|---:|---:|---:|']
    detail = []
    for size, d in result.items():
        stats = d['statistics']
        for lane, title in zip(LANES, ('Entry','Complete')):
            v = d['tally'].get(lane)
            if not v:
                lines.append(f'| {size.upper()} | {title} | 0/30 | Pending | — | — | — |')
                continue
            win = joint = 'Pending'
            if stats:
                ss = stats['summary'][lane]
                win = f"{ss['after']['wins']}/{ss['after']['n']}"
                joint = f"{ss['simultaneous_wins']}/{ss['after']['n']}"
            lines.append(f"| {size.upper()} | {title} | {v['n']}/30 | {v['ratio']:.3f}× | "
                         f"{v['below']}/{v['n']} | {win} | {joint} |")
        if not d['cases']:
            continue
        detail += ['', f"## {size.upper()}", '']
        if not d['complete']:
            detail += ['Provisional ratios use every completed pair for each lane. '
                       'The pair counts show entry and complete call, respectively.', '']
        detail += ['| Program | Compiled entry | Complete call | Pairs |','|---|---:|---:|---:|']
        for n, r in sorted(d['cases'].items(),key=lambda item:-item[1].get('whole',{}).get('ratio',0)):
            def show(l):
                if l not in r:
                    return 'Pending'
                if 'error' in r[l]:
                    return 'Failed'
                return f"{r[l]['ratio']:.3f}×"
            counts = ' / '.join(str(r.get(l,{}).get('pairs',0)) for l in LANES)
            detail.append(f"| {n} | {show('entry')} | {show('whole')} | {counts} |")
        for n, r in d['cases'].items():
            for lane, v in r.items():
                if 'error' in v:
                    detail += ['', f"**{n} {lane}** " + ' '.join(v['error'].splitlines())]
        if stats:
            detail += ['', '### Individual and simultaneous 95% intervals', '',
                       'Only programs with two complete lanes enter the paired confidence analysis.', '',
                       '| Program | Entry | Entry joint | Complete | Complete joint |','|---|---:|---:|---:|---:|']
            for n, v in sorted(stats['cases'].items(),key=lambda p:-p[1]['whole']['after'][0]):
                fields = [interval(x) for l in LANES for x in (v[l]['after'][1:],v[l]['simultaneous'])]
                detail.append('| ' + ' | '.join([n]+fields) + ' |')
    return '\n'.join(lines+detail)+'\n'


if __name__=='__main__':
    ap = argparse.ArgumentParser()
    group = ap.add_mutually_exclusive_group(required=True)
    group.add_argument('--campaign',type=Path)
    group.add_argument('--verify',type=Path)
    ap.add_argument('--out',type=Path,required=True)
    args = ap.parse_args()
    if args.campaign:
        args.out.mkdir(exist_ok=True, parents=True)
        data = snapshot(args.campaign)
        text = render(data)
        archive(args.out/'observations.json.gz',data)
        (args.out/'RESULTS.md').write_text(text)
    else:
        data = json.loads(gzip.decompress(args.verify.read_bytes()))
        check(render(data)==(args.out/'RESULTS.md').read_text(), 'table differs')
        print('Verified schedule, validation receipts, observations and reported statistics.')
